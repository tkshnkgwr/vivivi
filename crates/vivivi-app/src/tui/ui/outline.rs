//! アウトライン（シンボル階層ツリー）サイドペイン描画モジュール。

use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::tui::app::App;
use vivivi_modes::OutlineKind;

/// 画面左側に表示されるアウトライン（関数・見出し・構造体階層一覧）サイドペインを描画します。
///
/// フォーカス状態に応じて枠線の色を強調表示し、選択中の項目をハイライトします。
///
/// # 引数
/// - `frame`: Ratatui の描画フレーム
/// - `app`: アプリケーション状態への参照
/// - `area`: 描画領域の矩形
pub fn render_outline(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Outline (F2/F8 | Tab/Enter) ")
        .border_style(if app.outline_focus {
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::DarkGray)
        });

    let mut lines = Vec::new();
    for (i, item) in app.outline_items.iter().enumerate() {
        let is_selected = i == app.selected_outline_idx;
        let indent = "  ".repeat(item.level.min(4));
        let prefix = match item.kind {
            OutlineKind::Heading(lvl) => format!("H{lvl} "),
            OutlineKind::Function => "fn ".to_string(),
            OutlineKind::Struct => "st ".to_string(),
            OutlineKind::Enum => "en ".to_string(),
            OutlineKind::Class => "cl ".to_string(),
            OutlineKind::Impl => "im ".to_string(),
            OutlineKind::Trait => "tr ".to_string(),
            OutlineKind::Module => "md ".to_string(),
            OutlineKind::Section => "# ".to_string(),
        };

        let style = if is_selected {
            Style::default()
                .bg(Color::Rgb(45, 65, 105))
                .fg(Color::White)
                .add_modifier(Modifier::BOLD)
        } else {
            match item.kind {
                OutlineKind::Heading(_) => Style::default().fg(Color::Cyan),
                OutlineKind::Function => Style::default().fg(Color::Green),
                OutlineKind::Struct | OutlineKind::Class => Style::default().fg(Color::Yellow),
                _ => Style::default().fg(Color::Gray),
            }
        };

        let sanitized_title = sanitize_tui_outline_title(&item.title);
        let content = format!("{}{}{}", indent, prefix, sanitized_title);
        lines.push(Line::from(Span::styled(content, style)));
    }

    if lines.is_empty() {
        lines.push(Line::from(Span::styled(
            app.tr(" (シンボルなし)", " (No symbols)"),
            Style::default().fg(Color::DarkGray),
        )));
    }

    let inner_height = area.height.saturating_sub(2) as usize;
    let scroll_y = if inner_height > 0 && app.selected_outline_idx >= inner_height {
        u16::try_from(
            app.selected_outline_idx
                .saturating_sub(inner_height)
                .saturating_add(1),
        )
        .unwrap_or(u16::MAX)
    } else {
        0
    };

    let paragraph = Paragraph::new(lines).block(block).scroll((scroll_y, 0));
    frame.render_widget(paragraph, area);
}

/// TUI 描画時に `unicode-width` とターミナル実表示幅のズレを引き起こす
/// 異体字セレクタ（`U+FE0F` / `U+FE0E`）を除去します。
fn sanitize_tui_outline_title(title: &str) -> String {
    title
        .chars()
        .filter(|&c| !matches!(c, '\u{FE0F}' | '\u{FE0E}'))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::sanitize_tui_outline_title;

    #[test]
    fn test_sanitize_tui_outline_title_strips_variation_selectors() {
        // 🏗️ (U+1F3D7 + U+FE0F) から U+FE0F が除去されること
        let raw = "\u{1F3D7}\u{FE0F} クレート構成";
        let sanitized = sanitize_tui_outline_title(raw);
        assert!(!sanitized.contains('\u{FE0F}'));
        assert_eq!(sanitized, "\u{1F3D7} クレート構成");
    }
}
