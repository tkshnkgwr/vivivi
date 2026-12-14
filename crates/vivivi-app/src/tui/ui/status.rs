//! ステータスバーおよびコマンドライン描画モジュール。

use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

use crate::tui::app::App;
use vivivi_vi::ViMode;

/// 画面最下行（ステータスライン、コマンドライン入力行、またはMigemo検索行）を描画します。
///
/// コマンドラインモード時は `:` プロンプトと入力中コマンド、Migemo検索時は `g/` プロンプトを表示します。
/// 通常時は現在のViモード名（色分け表示）、マクロ記録中アイコン、ファイル名、エンコーディング、改行コード、
/// シンタックス言語、カーソル座標、および進行率（%）を表示します。
///
/// # 引数
/// - `frame`: Ratatui の描画フレーム
/// - `app`: アプリケーション状態への参照
/// - `area`: 描画領域の矩形（高さ1行）
pub fn render_status_bar(frame: &mut Frame, app: &App, area: Rect) {
    if app.is_migemo_search {
        // Migemo ローマ字検索入力中の表示 (`g/nihon` 等)
        let cmd_line = Line::from(vec![
            Span::styled(
                "g/",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(&app.migemo_query, Style::default().fg(Color::White)),
        ]);
        let paragraph = Paragraph::new(cmd_line);
        frame.render_widget(paragraph, area);
        return;
    }

    if app.mode() == ViMode::CommandLine {
        // コマンドライン入力中の表示 (`:w` 等)
        let cmd_str = app
            .vi
            .parser()
            .command_line_buffer()
            .map(|(prefix, buf)| format!("{prefix}{buf}"))
            .unwrap_or_else(|| ":".to_string());
        let cmd_line = Line::from(Span::styled(
            cmd_str,
            Style::default().fg(Color::White).bg(Color::Reset),
        ));
        let paragraph = Paragraph::new(cmd_line);
        frame.render_widget(paragraph, area);
        return;
    }

    // ステータスバー表示
    let mode_str = match app.mode() {
        ViMode::Normal => "-- NORMAL --",
        ViMode::Insert => "-- INSERT --",
        ViMode::Replace => "-- REPLACE --",
        ViMode::Visual => "-- VISUAL --",
        ViMode::VisualLine => "-- VISUAL LINE --",
        ViMode::VisualBlock => "-- VISUAL BLOCK --",
        ViMode::CommandLine => "",
    };

    let keisen_badge = if app.keisen_mode.is_active {
        " [KEISEN]"
    } else {
        ""
    };

    let csv_badge = if app.is_csv_active { " [CSV]" } else { "" };

    let modified_badge = if app.buffer.is_modified() { " [+]" } else { "" };

    let file_name = app
        .file_path
        .as_ref()
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .unwrap_or("[No Name]");

    let cur = app.cursor_pos();
    let total_lines = app.buffer.line_count();
    let percent = ((cur.line + 1) * 100)
        .checked_div(total_lines)
        .unwrap_or(100);

    let lang_str = match app.syntax_lang {
        vivivi_modes::SyntaxLang::PlainText => "Text",
        vivivi_modes::SyntaxLang::Rust => "Rust",
        vivivi_modes::SyntaxLang::Cpp => "C/C++",
        vivivi_modes::SyntaxLang::Python => "Python",
        vivivi_modes::SyntaxLang::JavaScript => "JS/TS",
        vivivi_modes::SyntaxLang::Json => "JSON",
        vivivi_modes::SyntaxLang::Markdown => "Markdown",
        vivivi_modes::SyntaxLang::Sql => "SQL",
        vivivi_modes::SyntaxLang::PlSql => "PL/SQL",
        vivivi_modes::SyntaxLang::Java => "Java",
        vivivi_modes::SyntaxLang::Html => "HTML",
        vivivi_modes::SyntaxLang::Bash => "Bash",
        vivivi_modes::SyntaxLang::Go => "Go",
        vivivi_modes::SyntaxLang::Ruby => "Ruby",
        vivivi_modes::SyntaxLang::Toml => "TOML",
        vivivi_modes::SyntaxLang::PowerShell => "PowerShell",
        vivivi_modes::SyntaxLang::Yaml => "YAML",
        vivivi_modes::SyntaxLang::Xml => "XML",
        vivivi_modes::SyntaxLang::Batch => "Batch",
        vivivi_modes::SyntaxLang::Hosts => "Hosts",
        vivivi_modes::SyntaxLang::Cron => "Cron",
    };

    let enc_info = format!(
        "[{}/{}/{}]",
        app.encoding.name(),
        app.newline.name(),
        lang_str
    );

    let update_badge = match app.update_status() {
        moult_update::UpdateStatus::Checking => " [🔄 更新確認中...]".to_string(),
        moult_update::UpdateStatus::UpdateAvailable(ref rel) => {
            format!(" [⬆ v{}利用可能 (:update)]", rel.version)
        }
        moult_update::UpdateStatus::Downloading { downloaded, total } => {
            if let Some(tot) = total {
                let pct = (downloaded * 100).checked_div(tot).unwrap_or(0);
                format!(" [🔄 {pct}% (:update)]")
            } else {
                " [🔄 DL中...]".to_string()
            }
        }
        moult_update::UpdateStatus::ReadyToApply { ref release, .. } => {
            format!(" [✨ v{}準備完了 (:restart)]", release.version)
        }
        moult_update::UpdateStatus::Failed(_) => " [⚠ 更新エラー]".to_string(),
        _ => String::new(),
    };

    let hex_badge = if app.is_hex_mode {
        if let Some(doc) = &app.hex_doc {
            let b = doc.get_byte(app.hex_cursor.offset).unwrap_or(0);
            let ch_repr = if (0x20..=0x7E).contains(&b) {
                (b as char).to_string()
            } else {
                ".".to_string()
            };
            format!(
                " [HEX: 0x{:08x}/0x{:08x} 0x{:02x} '{}']",
                app.hex_cursor.offset,
                doc.len(),
                b,
                ch_repr
            )
        } else {
            " [HEX]".to_string()
        }
    } else {
        String::new()
    };

    let lsp_badge = if let Some(mgr) = &app.lsp_manager {
        if mgr.is_running() {
            let sname = mgr.server_name().unwrap_or("LSP");
            let diags_count = if let Some(ref path) = app.file_path {
                let uri = crate::tui::app::path_to_file_uri(path);
                mgr.get_diagnostics(&uri).map(|d| d.len()).unwrap_or(0)
            } else {
                0
            };
            if diags_count > 0 {
                format!(" [{sname}: {diags_count}件警告/エラー]")
            } else {
                format!(" [{sname}]")
            }
        } else {
            String::new()
        }
    } else {
        String::new()
    };

    let ro_badge = if app.is_read_only { " 🔒[RO]" } else { "" };

    let large_badge = if app.is_large_file_mode {
        " [LargeFile]"
    } else {
        ""
    };

    let rec_badge = if app.is_recording_macro { " [REC]" } else { "" };

    let git_badge = if let Some(ref snap) = app.git_snapshot {
        let sum = app.git_diff_summary;
        if sum.added > 0 || sum.deleted > 0 {
            format!(" [🔀 {} +{} -{}]", snap.branch, sum.added, sum.deleted)
        } else {
            format!(" [🔀 {}]", snap.branch)
        }
    } else {
        String::new()
    };

    let left_info = format!(
        "{mode_str}{ro_badge}{keisen_badge}{csv_badge}{large_badge}{rec_badge}{hex_badge}{lsp_badge}{git_badge} {file_name}{modified_badge}"
    );
    let right_info = format!(
        "{update_badge}{enc_info} {}:{} | {percent}% ",
        cur.line + 1,
        cur.col + 1
    );

    // 一時通知メッセージがある場合は上書き表示（エラー時は赤背景で警告強調）
    let (display_left, is_error) = if let Some(msg) = &app.status_message {
        let is_err = msg.contains("未保存")
            || msg.contains("エラー")
            || msg.contains("見つかりません")
            || msg.starts_with('E');
        (msg.clone(), is_err)
    } else {
        (left_info, false)
    };

    let width = area.width as usize;
    let right_w = unicode_width::UnicodeWidthStr::width(right_info.as_str());

    // 狭幅端末や分割画面でステータスラインが複数行に折り返されないよう左側テキストを自動クリップ
    let max_left_w = width.saturating_sub(right_w + 1);
    let display_left_clipped =
        if unicode_width::UnicodeWidthStr::width(display_left.as_str()) > max_left_w {
            let mut s = String::new();
            let mut w = 0;
            for ch in display_left.chars() {
                let ch_w = unicode_width::UnicodeWidthChar::width(ch).unwrap_or(1);
                if w + ch_w + 3 > max_left_w {
                    s.push_str("...");
                    break;
                }
                s.push(ch);
                w += ch_w;
            }
            s
        } else {
            display_left
        };

    let left_w = unicode_width::UnicodeWidthStr::width(display_left_clipped.as_str());
    let spaces_needed = width.saturating_sub(left_w).saturating_sub(right_w);
    let status_line_content = format!(
        "{}{}{}",
        display_left_clipped,
        " ".repeat(spaces_needed),
        right_info
    );

    let status_style = if is_error {
        Style::default()
            .bg(Color::Rgb(180, 40, 40))
            .fg(Color::White)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default()
            .bg(app.active_theme.ui.bg_statusline.to_ratatui())
            .fg(app.active_theme.ui.fg_text.to_ratatui())
            .add_modifier(Modifier::BOLD)
    };

    let paragraph = Paragraph::new(Line::from(Span::styled(status_line_content, status_style)));
    frame.render_widget(paragraph, area);
}
