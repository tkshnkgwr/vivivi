//! ターミナル UI（TUI）フロントエンド ＆ メインイベントループモジュール。

pub mod app;
pub mod clipboard;
pub mod event;
pub mod tab;
pub mod ui;
pub mod window;

pub use app::App;

use std::io::stdout;
use std::time::Duration;

use crossterm::{
    event::{self as ct_event, DisableBracketedPaste, EnableBracketedPaste, Event as CtEvent},
    execute,
    terminal::{
        BeginSynchronizedUpdate, EndSynchronizedUpdate, EnterAlternateScreen, LeaveAlternateScreen,
        disable_raw_mode, enable_raw_mode,
    },
};
use ratatui::{Terminal, backend::CrosstermBackend};

/// 編集モードに対応する端末カーソル形状を返します。
fn cursor_style_for_mode(mode: vivivi_vi::ViMode) -> crossterm::cursor::SetCursorStyle {
    match mode {
        vivivi_vi::ViMode::Insert | vivivi_vi::ViMode::CommandLine => {
            crossterm::cursor::SetCursorStyle::SteadyBar
        }
        vivivi_vi::ViMode::Replace => crossterm::cursor::SetCursorStyle::SteadyUnderScore,
        _ => crossterm::cursor::SetCursorStyle::SteadyBlock,
    }
}

/// TUI 端末からのブラケットペーストイベント（`Event::Paste`）を現在モードに応じて処理します。
fn handle_tui_paste(app: &mut App, text: &str) {
    let is_windows_preset = app.config.keymap.preset.eq_ignore_ascii_case("windows");
    match app.mode() {
        vivivi_vi::ViMode::Insert => {
            app.insert_text_at_cursor(text);
            app.status_message = Some(format!("{} 文字を貼り付けました", text.chars().count()));
        }
        vivivi_vi::ViMode::CommandLine => {
            for ch in text.chars() {
                if ch != '\r' && ch != '\n' {
                    app.handle_key(crate::AppKeyEvent::char(ch));
                }
            }
        }
        _ if is_windows_preset => {
            app.insert_text_at_cursor(text);
            app.status_message = Some(format!("{} 文字を貼り付けました", text.chars().count()));
        }
        _ => {
            // Windows Terminal 等の既定設定では Ctrl+V が端末の貼り付けに奪われるため、
            // ノーマル／ビジュアルモードでの誤暴発を防ぎ、代替の矩形選択キー Ctrl+Q を案内する。
            app.status_message = Some(
                "端末の貼り付けを受信しました（矩形選択は Ctrl+Q、または端末の Ctrl+V 貼付設定を解除）"
                    .to_string(),
            );
        }
    }
}

/// ターミナル UI（TUI）アプリケーションを実行するメインエントリポイント。
///
/// ターミナルを Raw モードおよび代替スクリーンバッファへ切り替え、
/// 50ms の周期でイベントポーリングと画面再描画（Ratatui）を行うメインループを開始します。
/// アプリケーション終了時、または万一のパニック発生時でも、確実にターミナル設定
/// （カーソル形状、Raw モード無効化、スクリーン復帰）を元の状態にリストアします。
///
/// # 引数
/// - `app`: 初期化された [`App`] インスタンス
///
/// # Errors
/// ターミナルの Raw モード有効化、代替スクリーン切り替え、描画バックエンドの初期化、
/// またはイベントポーリング中に I/O エラー等が発生した場合に [`anyhow::Error`] を返します。
///
/// # Examples
/// ```rust,no_run
/// use vivivi_app::tui::{run, App};
///
/// let app = App::new("Hello, world!", None, Default::default(), Default::default());
/// // run(app).unwrap(); // ターミナル対話セッションを開始
/// ```
pub fn run(mut app: App) -> anyhow::Result<()> {
    // 1. パニック時でもターミナルを復元した上でパニックログを自動保存する共通フックを設定
    crate::panic_log::install_panic_hook_with_cleanup("TUI", || {
        let _ = disable_raw_mode();
        let _ = execute!(
            stdout(),
            DisableBracketedPaste,
            EndSynchronizedUpdate,
            LeaveAlternateScreen,
            crossterm::cursor::SetCursorStyle::DefaultUserShape
        );
    });

    // 2. ターミナルの初期化（RAII ガードによりエラー早期リターン時も確実に端末を復元する）
    struct TerminalGuard;
    impl Drop for TerminalGuard {
        fn drop(&mut self) {
            let _ = disable_raw_mode();
            let _ = execute!(
                stdout(),
                DisableBracketedPaste,
                EndSynchronizedUpdate,
                LeaveAlternateScreen,
                crossterm::cursor::SetCursorStyle::DefaultUserShape,
                crossterm::cursor::Show
            );
            crate::panic_log::clear_crash_dump_snapshot();
            crate::panic_log::clear_panic_cleanup();
        }
    }

    enable_raw_mode()?;
    let mut stdout = stdout();
    execute!(stdout, EnterAlternateScreen, EnableBracketedPaste)?;
    let _terminal_guard = TerminalGuard;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // 3. メインイベントループ
    let tick_rate = Duration::from_millis(50);
    let mut last_cursor_mode = None;
    let mut needs_cursor_style_sync = true;
    let mut needs_redraw = true;

    while !app.should_quit {
        let current_mode = app.mode();
        if last_cursor_mode != Some(current_mode) {
            last_cursor_mode = Some(current_mode);
            needs_cursor_style_sync = true;
            needs_redraw = true;
        }

        // LSP イベントの定期ポーリング（状態変化時のみ再描画を要求）
        let prev_status = app.status_message.clone();
        let prev_hover = app.lsp_hover_text.clone();
        let prev_preview = app.show_preview;
        let prev_pos = app.cursor.pos;
        let prev_path = app.file_path.clone();
        app.poll_lsp();
        if app.status_message != prev_status
            || app.lsp_hover_text != prev_hover
            || app.show_preview != prev_preview
            || app.cursor.pos != prev_pos
            || app.file_path != prev_path
        {
            needs_redraw = true;
        }

        if app.poll_update_status() {
            needs_redraw = true;
        }
        if app.poll_git() {
            needs_redraw = true;
        }

        // バッファ変更時の AST 構文木・アウトライン・CSV列幅・Git Diff・クラッシュダンプスナップショット自動同期
        app.sync_treesitter_if_dirty();
        app.sync_csv_widths_if_dirty();
        app.sync_git_diff_if_dirty();
        app.update_csv_widths_for_visible_range(app.scroll.0, 60);
        app.sync_crash_dump_snapshot();
        if app.show_outline {
            app.sync_outline_if_dirty();
        }

        // 画面描画（同期出力でフレーム途中のチラつきを防止し、アイドル時は再描画をスキップ）
        if needs_redraw {
            execute!(terminal.backend_mut(), BeginSynchronizedUpdate)?;
            let draw_res = terminal
                .draw(|frame| {
                    ui::render(frame, &mut app);
                })
                .map(|_| ());
            let end_res = execute!(terminal.backend_mut(), EndSynchronizedUpdate);
            draw_res?;
            end_res?;
            needs_redraw = false;
        }

        // モード連動のカーソル形状変更は初回描画・Show 完了後に送信して ConPTY/Windows Terminal での取りこぼしを防止
        if needs_cursor_style_sync {
            execute!(terminal.backend_mut(), cursor_style_for_mode(current_mode))?;
            needs_cursor_style_sync = false;
        }

        // イベント待機 (50ms タイムアウトでポーリングし、連続キー入力は最大 8 件までまとめて消化)
        if ct_event::poll(tick_rate)? {
            let mut processed = 0usize;
            loop {
                match ct_event::read()? {
                    CtEvent::Key(key) if key.kind != ct_event::KeyEventKind::Release => {
                        event::handle_key_event(&mut app, key);
                        needs_redraw = true;
                    }
                    CtEvent::Paste(text) => {
                        handle_tui_paste(&mut app, &text);
                        needs_redraw = true;
                    }
                    CtEvent::Resize(_, _) | CtEvent::FocusGained => {
                        needs_cursor_style_sync = true;
                        needs_redraw = true;
                    }
                    _ => {}
                }
                processed += 1;
                if app.should_quit || processed >= 8 || !ct_event::poll(Duration::ZERO)? {
                    break;
                }
            }
        }
    }

    // 4. ターミナルの復元は `_terminal_guard` の Drop に加えて明示的にも実行する
    let _ = terminal.show_cursor();
    drop(_terminal_guard);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::cursor::SetCursorStyle;
    use vivivi_core::{CharEncoding, NewlineType};
    use vivivi_vi::ViMode;

    #[test]
    fn test_cursor_style_for_mode() {
        assert!(matches!(
            cursor_style_for_mode(ViMode::Normal),
            SetCursorStyle::SteadyBlock
        ));
        assert!(matches!(
            cursor_style_for_mode(ViMode::VisualBlock),
            SetCursorStyle::SteadyBlock
        ));
        assert!(matches!(
            cursor_style_for_mode(ViMode::Insert),
            SetCursorStyle::SteadyBar
        ));
        assert!(matches!(
            cursor_style_for_mode(ViMode::CommandLine),
            SetCursorStyle::SteadyBar
        ));
        assert!(matches!(
            cursor_style_for_mode(ViMode::Replace),
            SetCursorStyle::SteadyUnderScore
        ));
    }

    #[test]
    fn test_handle_tui_paste_protects_normal_mode_and_pastes_in_insert() {
        let mut app = App::new("hello", None, CharEncoding::Utf8, NewlineType::Lf);
        // Normal モード（vi プリセット）では貼り付けによる Vi コマンド誤暴発を防止する
        handle_tui_paste(&mut app, "dd");
        assert_eq!(app.buffer.to_string(), "hello");
        assert!(
            app.status_message
                .as_deref()
                .is_some_and(|m| m.contains("Ctrl+Q"))
        );

        // Insert モードでは安全にテキストを挿入する
        app.vi.set_mode(ViMode::Insert);
        handle_tui_paste(&mut app, "XYZ");
        assert_eq!(app.buffer.to_string(), "XYZhello");
    }
}
