//! TUI 画面描画モジュール。
//!
//! 各領域（エディタ、アウトライン、ステータスバー）のレイアウト計算と描画ディスパッチを担当します。

pub mod clipboard_hist;
pub mod cmd_exec;
pub mod editor;
pub mod filer;
pub mod help;
pub mod hex_view;
pub mod lsp_view;
pub mod markdown;
pub mod outline;
pub mod preview;
pub mod recent;
pub mod settings;
pub mod status;
pub mod tab_bar;

use unicode_width::UnicodeWidthStr;

/// ポップアップモーダルを描画する領域を背景から安全にクリアします。
///
/// 単純に `Clear` を適用するだけでは、モーダルの左境界（`area.x - 1`）に全角文字
/// （表示幅2の日本語文字等）が存在する場合、その文字の右半分がモーダルの枠線に
/// はみ出して重なり、文字化けや表示乱れを起こします（Windows Terminal / ConPTYの仕様）。
/// 本関数は、モーダル領域のクリアに加えて境界線と衝突する全角文字を安全にブランク化します。
pub fn clear_modal_area(frame: &mut Frame, area: Rect) {
    // 1. 通常の領域クリア
    frame.render_widget(ratatui::widgets::Clear, area);

    // 2. 左境界に跨がる全角文字の除去
    let buf = frame.buffer_mut();
    if area.x > 0 {
        let left_x = area.x - 1;
        for y in area.top()..area.bottom() {
            if left_x < buf.area.width && y < buf.area.height {
                let cell = &buf[(left_x, y)];
                if cell.symbol().width() > 1 {
                    buf[(left_x, y)].set_symbol(" ");
                }
            }
        }
    }

    // 3. 右境界に跨がる全角文字の除去（右枠線の直後セルが全角後続の場合等）
    let right_x = area.x + area.width;
    if right_x < buf.area.width {
        for y in area.top()..area.bottom() {
            if y < buf.area.height {
                let cell = &buf[(right_x, y)];
                if cell.symbol().width() > 1 {
                    buf[(right_x, y)].set_symbol(" ");
                }
            }
        }
    }
}

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Position, Rect},
    widgets::{Block, Borders},
};

use super::app::App;
use vivivi_vi::ViMode;

/// ターミナル画面全体の描画を実行するメインディスパッチ関数。
///
/// 画面全体をエディタ領域、アウトラインサイドペイン、ステータスライン/コマンドラインに分割し、
/// 複数ウィンドウ分割（水平・垂直）や各種モーダルダイアログ（クリップボード履歴、最近使ったファイル、ヘルプ、印刷プレビュー）を重ねてレンダリングします。
/// また、アクティブウィンドウ内のカーソル座標に基づいてターミナルの物理カーソル位置を設定します。
///
/// # 引数
/// - `frame`: Ratatui の描画フレーム
/// - `app`: アプリケーション状態への可変参照
///
/// # Examples
/// ```rust,ignore
/// // Ratatui の terminal.draw 内から呼び出されます
/// terminal.draw(|frame| {
///     vivivi_app::tui::ui::render(frame, &mut app);
/// })?;
/// ```
pub fn render(frame: &mut Frame, app: &mut App) {
    // 描画前に最新のバッファ状態に基づきガター変更マーカー（Diffキャッシュ）を更新
    app.update_change_markers();

    let size = frame.area();

    // 画面をエディタ領域（上部）とステータスバー／コマンドライン（最下部）に分割
    let chunks = Layout::vertical([
        Constraint::Min(1),    // エディタ領域
        Constraint::Length(1), // ステータスライン / コマンドライン
    ])
    .split(size);

    // 複数タブが開かれている場合は最上部にタブバーを配置
    let (tab_bar_area, main_area) = if app.tabs.len() > 1 {
        let v = Layout::vertical([
            Constraint::Length(1), // タブバー
            Constraint::Min(1),    // エディタ領域
        ])
        .split(chunks[0]);
        (Some(v[0]), v[1])
    } else {
        (None, chunks[0])
    };

    let status_area = chunks[1];

    if let Some(tb_area) = tab_bar_area {
        tab_bar::render_tab_bar(frame, app, tb_area);
    }

    // 読み込み専用モード時はエディタ直上に目立つ READ-ONLY バナーを表示
    let (ro_banner_area, main_area) = if app.is_read_only && main_area.height > 2 {
        let v = Layout::vertical([Constraint::Length(1), Constraint::Min(1)]).split(main_area);
        (Some(v[0]), v[1])
    } else {
        (None, main_area)
    };
    if let Some(banner_rect) = ro_banner_area {
        let banner = ratatui::widgets::Paragraph::new(app.tr(
            " 🔒 READ-ONLY（読み込み専用モード）— 編集は保護されています（解除: :set noro / 強制保存: :w!）",
            " READ-ONLY mode — edits are locked (:set noro to unlock / :w! to force save)",
        ))
        .style(
            ratatui::style::Style::default()
                .fg(ratatui::style::Color::White)
                .bg(ratatui::style::Color::Rgb(150, 40, 45))
                .add_modifier(ratatui::style::Modifier::BOLD),
        );
        frame.render_widget(banner, banner_rect);
    }

    // アウトライン表示が有効な場合は画面左側にサイドペインを配置
    let (outline_area, editor_container) = if app.show_outline {
        let h_chunks = Layout::horizontal([
            Constraint::Length(30), // アウトラインサイドペイン
            Constraint::Min(1),     // エディタメイン領域
        ])
        .split(main_area);
        (Some(h_chunks[0]), h_chunks[1])
    } else {
        (None, main_area)
    };

    // 画面分割 (Split / Vsplit) の階層的レイアウト計算 (Window Layout Tree)
    let window_count = app.windows.len();
    let window_rects = if window_count <= 1 {
        vec![(0, editor_container)]
    } else {
        app.window_tree.compute_rects(editor_container)
    };
    app.window_rects = window_rects
        .iter()
        .map(|&(idx, r)| (idx, crate::types::LogicalRect::from(r)))
        .collect();

    let active_idx = app.active_window;
    let active_editor_area = window_rects
        .iter()
        .find(|(i, _)| *i == active_idx)
        .map(|(_, r)| *r)
        .unwrap_or(editor_container);

    let inner_active_editor_area = if window_count > 1 {
        let block = Block::default().borders(Borders::ALL);
        block.inner(active_editor_area)
    } else {
        active_editor_area
    };

    // アクティブウィンドウに合わせてスクロール調整
    let prefix_width = editor_prefix_width(app);
    let ruler_rows =
        usize::from((app.show_ruler || app.is_csv_active) && inner_active_editor_area.height > 1);
    let text_view_width = (inner_active_editor_area.width as usize).saturating_sub(prefix_width);
    let text_view_height = (inner_active_editor_area.height as usize)
        .saturating_sub(ruler_rows)
        .max(1);
    app.adjust_scroll(text_view_height, text_view_width);

    // 1. 各エディタウィンドウの描画 (バイナリモード時は HexView を描画)
    if app.is_hex_mode {
        hex_view::render_hex_view(frame, app, editor_container);
    } else {
        for &(win_idx, area) in &window_rects {
            let is_active = win_idx == active_idx;
            editor::render_window(frame, app, area, win_idx, is_active);
        }
    }

    // 2. アウトラインペインの描画
    if let Some(o_area) = outline_area {
        outline::render_outline(frame, app, o_area);
    }

    // 3. 最下行（ステータスバーまたはコマンドライン）の描画
    status::render_status_bar(frame, app, status_area);

    // 4. クリップボード履歴ポップアップの描画（表示中のみ最前面に重ねて描画）
    if app.show_clipboard_hist {
        clipboard_hist::render_clipboard_history(frame, app, size);
    }

    // 5. ヘルプビューアの描画（表示中のみ最前面に重ねて描画）
    if app.show_help {
        help::render_help_view(frame, app, size);
    }

    // 6. 印刷プレビューの描画（表示中のみ最前面に重ねて描画）
    if app.show_preview {
        preview::render_preview_view(frame, app, size);
    }

    // 7. 最近使ったファイル & お気に入りモーダルの描画（表示中のみ最前面に重ねて描画）
    if app.show_recent_modal {
        recent::render_recent_modal(frame, app, size);
    }

    // 8. 2ペインファイラーの描画（表示中のみ最前面に重ねて描画）
    if app.show_filer {
        filer::render_filer(frame, app, size);
    }

    // 8.5 TUI 設定ダイアログの描画（表示中のみ最前面に重ねて描画）
    if app.show_preferences_dialog {
        settings::render_settings_modal(frame, app, size);
    }

    // 8.6 外部コマンド実行ダイアログの描画
    if app.show_cmd_exec_dialog {
        cmd_exec::render_cmd_exec_modal(frame, app, size);
    }

    // 8.7 LSP ホバーポップアップの描画
    if app.lsp_show_hover {
        lsp_view::render_lsp_hover(frame, app, size);
    }

    // 8.8 LSP 診断情報パネルの描画
    if app.lsp_show_diagnostics_panel {
        lsp_view::render_lsp_diagnostics(frame, app, size);
    }

    // 8.9 Git Hunk Diff ポップアップの描画
    if app.show_git_hunk_popup {
        render_git_hunk_popup(frame, app, size);
    }

    // 9. カーソルの画面配置

    set_terminal_cursor(
        frame,
        app,
        inner_active_editor_area,
        status_area,
        prefix_width,
    );
}

/// Git Hunk Diff プレビューポップアップを描画します（`:gitdiff` / `:hunk`）。
fn render_git_hunk_popup(frame: &mut Frame, app: &App, area: Rect) {
    let Some((idx, hunk)) = app.current_git_hunk() else {
        return;
    };
    let width = (area.width * 8 / 10).clamp(40, area.width.saturating_sub(2).max(1));
    let height = (area.height * 6 / 10).clamp(8, area.height.saturating_sub(2).max(1));
    let popup = Rect::new(
        area.x + area.width.saturating_sub(width) / 2,
        area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    );
    clear_modal_area(frame, popup);

    let mut lines: Vec<ratatui::text::Line> = Vec::new();
    for old in &hunk.old_lines {
        lines.push(ratatui::text::Line::from(ratatui::text::Span::styled(
            format!("- {old}"),
            ratatui::style::Style::default().fg(ratatui::style::Color::Red),
        )));
    }
    for new in &hunk.new_lines {
        lines.push(ratatui::text::Line::from(ratatui::text::Span::styled(
            format!("+ {new}"),
            ratatui::style::Style::default().fg(ratatui::style::Color::Green),
        )));
    }

    let title = if app.is_ja() {
        format!(
            " Git Hunk ({}/{}) L{} — [n/p] 移動  [r] Revert  [a] Stage  [q/Esc] 閉じる ",
            idx + 1,
            app.git_hunks.len(),
            hunk.start_line + 1
        )
    } else {
        format!(
            " Git Hunk ({}/{}) L{} — [n/p] Move  [r] Revert  [a] Stage  [q/Esc] Close ",
            idx + 1,
            app.git_hunks.len(),
            hunk.start_line + 1
        )
    };
    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .style(ratatui::style::Style::default().bg(ratatui::style::Color::Black));
    let para = ratatui::widgets::Paragraph::new(lines).block(block);
    frame.render_widget(para, popup);
}

/// エディタ本文描画の左プレフィックス（行番号＋ガター＋余白）幅を計算
pub fn editor_prefix_width(app: &App) -> usize {
    if app.show_line_numbers {
        7 // " 123 ▌ " (行番号5 + ガター1 + 空白1)
    } else {
        2 // "▌ " (ガター1 + 空白1)
    }
}

/// ターミナルカーソルの座標設定
fn set_terminal_cursor(
    frame: &mut Frame,
    app: &App,
    editor_area: Rect,
    status_area: Rect,
    prefix_width: usize,
) {
    if app.is_migemo_search {
        // Migemo 検索入力プロンプト (g/<query>) 全角文字幅を考慮して計算
        let query_w = unicode_width::UnicodeWidthStr::width(app.migemo_query.as_str());
        let prompt_len = 2 + query_w; // "g/" + query幅
        if status_area.width == 0 {
            return;
        }
        let max_x = (status_area.x as usize + status_area.width as usize).saturating_sub(1);
        let cursor_x = (status_area.x as usize + prompt_len).min(max_x);
        frame.set_cursor_position(Position::new(cursor_x as u16, status_area.y));
        return;
    }

    if app.mode() == ViMode::CommandLine {
        // コマンドラインのカーソル位置（全角文字幅考慮）
        let cmd_buf = app
            .vi
            .parser()
            .command_line_buffer()
            .map(|(_, s)| s)
            .unwrap_or("");
        let mut cmd_width = 1; // ':' の1マス
        for ch in cmd_buf.chars() {
            cmd_width += unicode_width::UnicodeWidthChar::width(ch).unwrap_or(1);
        }
        if status_area.width == 0 {
            return;
        }
        let max_x = (status_area.x as usize + status_area.width as usize).saturating_sub(1);
        let cursor_x = (status_area.x as usize + cmd_width).min(max_x);
        frame.set_cursor_position(Position::new(cursor_x as u16, status_area.y));
        return;
    }

    let cur = app.cursor_pos();
    let ruler_rows = usize::from((app.show_ruler || app.is_csv_active) && editor_area.height > 1);
    let content_width = (editor_area.width as usize)
        .saturating_sub(prefix_width)
        .max(1);
    let tab_w = app.tab_width.max(1);

    let line_display_text = |line_i: usize| -> String {
        let raw = app.buffer.get_line(line_i).unwrap_or_default();
        let disp = if app.is_csv_active {
            app.csv_mode.format_line(&raw, line_i == cur.line)
        } else {
            raw
        };
        if let Some(ph) = app.vi.fold_manager.get_fold_placeholder(line_i + 1, &disp) {
            ph
        } else if app.list_chars_config.enabled && !app.is_csv_active {
            vivivi_modes::format_line_invisibles(&disp, tab_w, &app.list_chars_config)
                .into_iter()
                .map(|c| c.ch)
                .collect()
        } else {
            disp
        }
    };

    let count_wrapped_rows = |text: &str| -> usize {
        if !app.wrap {
            return 1;
        }
        let mut rows = 1usize;
        let mut local_col = 0usize;
        let mut visual_x = 0usize;
        for ch in text.chars() {
            let ch_w = if ch == '\t' {
                tab_w - (visual_x % tab_w)
            } else {
                unicode_width::UnicodeWidthChar::width(ch).unwrap_or(1)
            };
            if local_col > 0 && local_col + ch_w > content_width {
                rows += 1;
                local_col = 0;
            }
            local_col += ch_w;
            visual_x += ch_w;
        }
        rows
    };

    let mut screen_row = ruler_rows;
    for l in app.scroll.0..cur.line {
        if app.vi.fold_manager.is_line_hidden(l + 1) {
            continue;
        }
        if app.wrap {
            let text = line_display_text(l);
            screen_row += count_wrapped_rows(&text);
        } else {
            screen_row += 1;
        }
    }

    if app.wrap {
        let cur_raw = app.buffer.get_line(cur.line).unwrap_or_default();
        let cur_disp = if app.is_csv_active {
            app.csv_mode.format_line(&cur_raw, true)
        } else {
            cur_raw
        };
        let (rendered, target_idx) = if app.list_chars_config.enabled && !app.is_csv_active {
            let map = vivivi_modes::map_original_to_invisible_ranges(
                &cur_disp,
                tab_w,
                &app.list_chars_config,
            );
            let inv_str: String =
                vivivi_modes::format_line_invisibles(&cur_disp, tab_w, &app.list_chars_config)
                    .into_iter()
                    .map(|c| c.ch)
                    .collect();
            let mapped = map
                .get(cur.col)
                .map(|r| r.0)
                .unwrap_or_else(|| inv_str.chars().count());
            (inv_str, mapped)
        } else {
            (cur_disp, cur.col)
        };

        let mut wrapped_row = 0usize;
        let mut local_col = 0usize;
        let mut visual_x = 0usize;
        let rendered_chars: Vec<char> = rendered.chars().collect();
        for (idx, &ch) in rendered_chars.iter().enumerate() {
            let ch_w = if ch == '\t' {
                tab_w - (visual_x % tab_w)
            } else {
                unicode_width::UnicodeWidthChar::width(ch).unwrap_or(1)
            };
            if local_col > 0 && local_col + ch_w > content_width {
                wrapped_row += 1;
                local_col = 0;
            }
            if idx == target_idx {
                break;
            }
            local_col += ch_w;
            visual_x += ch_w;
        }
        let target_screen_row = screen_row + wrapped_row;

        if target_screen_row < editor_area.height as usize {
            let cursor_x = editor_area.x as usize + prefix_width + local_col;
            let cursor_y = editor_area.y as usize + target_screen_row;

            if cursor_x < (editor_area.x + editor_area.width) as usize {
                frame.set_cursor_position(Position::new(cursor_x as u16, cursor_y as u16));
            }
        }
    } else {
        // カレント行のカーソル表示カラム位置（全角2, 半角1, タブ幅）を計算
        let cur_visual_col = app.visual_col_at(cur.line, cur.col);
        let scroll_x = app.scroll.1;
        if screen_row < editor_area.height as usize && cur_visual_col >= scroll_x {
            let relative_col = cur_visual_col - scroll_x;
            let cursor_x = editor_area.x as usize + prefix_width + relative_col;
            let cursor_y = editor_area.y as usize + screen_row;

            if cursor_x < (editor_area.x + editor_area.width) as usize {
                frame.set_cursor_position(Position::new(cursor_x as u16, cursor_y as u16));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    #[test]
    fn test_clear_modal_area_wide_char_boundary() {
        let backend = TestBackend::new(40, 20);
        let mut terminal = Terminal::new(backend).unwrap();

        terminal
            .draw(|f| {
                // (5, 5) に全角文字 "編" を配置（5と6を占有）
                f.buffer_mut()
                    .set_string(5, 5, "編", ratatui::style::Style::default());
                assert_eq!(f.buffer_mut()[(5, 5)].symbol(), "編");

                // x=6 を左端とするモーダル領域をクリア
                let popup = Rect::new(6, 2, 20, 10);
                clear_modal_area(f, popup);

                // 左境界 (5, 5) の全角文字が " " にクリアされ、枠線との重なりが防止されていること
                assert_eq!(f.buffer_mut()[(5, 5)].symbol(), " ");
                // モーダル内部 (6, 5) も空白になっていること
                assert_eq!(f.buffer_mut()[(6, 5)].symbol(), " ");
            })
            .unwrap();
    }

    #[test]
    fn test_tui_wrap_indent_and_rec_badge_rendering() {
        let long_line = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789abcdefghijklmnopqrstuvwxyz0123456789";
        let mut app = App::new(
            &format!("{long_line}\nsecond line"),
            None,
            Default::default(),
            Default::default(),
        );
        app.wrap = true;
        app.show_line_numbers = true;
        app.show_ruler = false;
        app.is_recording_macro = true;

        // prefix_width = 7, width = 60 -> content_width = 53 -> 1行目は 2サブ行に折り返される
        let backend = TestBackend::new(60, 8);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|f| {
                render(f, &mut app);
            })
            .unwrap();

        let buf = terminal.backend().buffer();
        // 折り返し2行目 (y=1) の左端行番号領域 (x=0..7) が空白で維持されていること
        for x in 0..7 {
            assert_eq!(buf[(x, 1)].symbol(), " ");
        }
        // 最下部ステータスバー (y=7) に [REC] バッジが出ていること
        let status_row: String = (0..60).map(|x| buf[(x, 7)].symbol()).collect();
        assert!(status_row.contains("[REC]"), "status={status_row}");
    }
}
