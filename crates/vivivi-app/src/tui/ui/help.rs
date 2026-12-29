//! ヘルプビューアの描画モジュール。
//!
//! Markdown形式のヘルプドキュメント（`doc/help/*.md`）を読み取り専用で
//! プレビュー表示（見出し装飾・太字・インラインコード・Unicode 罫線テーブル）と
//! 生 Markdown 表示を `m` キーで切り替えながらモーダル表示します。

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use super::clear_modal_area;
use super::markdown::{MdBlock, MdInline, inlines_display_width, parse_markdown};
use crate::tui::app::App;

/// Markdown 形式のヘルプドキュメント画面をモーダルビューとして描画します。
///
/// `app.help_markdown_preview` が `true` の場合は Markdown プレビュー形式で、
/// `false` の場合は生 Markdown テキスト（簡易色付け）で表示します。
///
/// # 引数
/// - `frame`: Ratatui の描画フレーム
/// - `app`: アプリケーション状態への参照
/// - `area`: 親画面全体の描画領域
pub fn render_help_view(frame: &mut Frame, app: &App, area: Rect) {
    let popup_area = centered_rect(85, 85, area);

    // 背景を安全にクリア（全角文字の境界重なり防止）
    clear_modal_area(frame, popup_area);

    let inner_height = (popup_area.height as usize).saturating_sub(2); // 上下枠線分
    let inner_width = (popup_area.width as usize).saturating_sub(2).max(16);

    let rendered_lines: Vec<Line<'static>> = if app.help_markdown_preview {
        render_markdown_preview_lines(&app.help_lines, inner_width)
    } else {
        app.help_lines
            .iter()
            .map(|line| format_raw_markdown_line(line))
            .collect()
    };

    let total_lines = rendered_lines.len().max(1);
    let scroll_offset = app.help_scroll.min(total_lines.saturating_sub(1));

    let visible_lines: Vec<Line<'static>> = rendered_lines
        .into_iter()
        .skip(scroll_offset)
        .take(inner_height)
        .collect();

    let scroll_pct = ((scroll_offset + 1) * 100)
        .checked_div(total_lines)
        .unwrap_or(100);
    let mode_badge = if app.help_markdown_preview {
        "Preview"
    } else {
        "Raw MD"
    };

    let title = if app.is_ja() {
        format!(
            " {} [{mode_badge}] ({}% - {}/{}行) [m:表示切替, j/k:スクロール, q/Esc:閉じる] ",
            app.help_title,
            scroll_pct,
            scroll_offset + 1,
            total_lines
        )
    } else {
        format!(
            " {} [{mode_badge}] ({}% - {}/{}L) [m:toggle, j/k:scroll, q/Esc:close] ",
            app.help_title,
            scroll_pct,
            scroll_offset + 1,
            total_lines
        )
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .border_style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        );

    let paragraph = Paragraph::new(visible_lines).block(block);
    frame.render_widget(paragraph, popup_area);
}

/// Markdown 行配列を TUI 向けの整形済みプレビュー行（見出し・罫線テーブル・コード枠等）へ変換します。
pub fn render_markdown_preview_lines(lines: &[String], max_width: usize) -> Vec<Line<'static>> {
    let blocks = parse_markdown(lines);
    let mut out = Vec::new();
    let rule_w = max_width.clamp(16, 76);

    for block in blocks {
        match block {
            MdBlock::Heading { level, spans } => {
                let (prefix, base_style) = match level {
                    1 => (
                        "",
                        Style::default()
                            .fg(Color::Cyan)
                            .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
                    ),
                    2 => (
                        "▸ ",
                        Style::default()
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD),
                    ),
                    3 => (
                        "  ▪ ",
                        Style::default()
                            .fg(Color::Green)
                            .add_modifier(Modifier::BOLD),
                    ),
                    _ => (
                        "    · ",
                        Style::default()
                            .fg(Color::LightBlue)
                            .add_modifier(Modifier::BOLD),
                    ),
                };
                let mut line_spans = Vec::new();
                if !prefix.is_empty() {
                    line_spans.push(Span::styled(prefix.to_string(), base_style));
                }
                append_styled_inlines(&spans, base_style, &mut line_spans);
                out.push(Line::from(line_spans));
            }
            MdBlock::Rule => {
                out.push(Line::from(Span::styled(
                    "─".repeat(rule_w),
                    Style::default().fg(Color::DarkGray),
                )));
            }
            MdBlock::CodeBlock { lang, lines } => {
                let border_style = Style::default().fg(Color::DarkGray);
                let header = if lang.is_empty() {
                    "┌─ code ─".to_string()
                } else {
                    format!("┌─ {lang} ─")
                };
                out.push(Line::from(Span::styled(header, border_style)));
                for code_line in lines {
                    out.push(Line::from(vec![
                        Span::styled("│ ", border_style),
                        Span::styled(code_line, Style::default().fg(Color::LightCyan)),
                    ]));
                }
                out.push(Line::from(Span::styled("└────────", border_style)));
            }
            MdBlock::Table { headers, rows } => {
                render_tui_table(&headers, &rows, &mut out);
            }
            MdBlock::ListItem {
                indent,
                marker,
                spans,
            } => {
                let mut line_spans = vec![
                    Span::raw("  ".repeat(indent + 1)),
                    Span::styled(
                        format!("{marker} "),
                        Style::default()
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD),
                    ),
                ];
                append_styled_inlines(&spans, Style::default().fg(Color::White), &mut line_spans);
                out.push(Line::from(line_spans));
            }
            MdBlock::Quote { spans } => {
                let mut line_spans = vec![Span::styled("┃ ", Style::default().fg(Color::Cyan))];
                append_styled_inlines(
                    &spans,
                    Style::default()
                        .fg(Color::Gray)
                        .add_modifier(Modifier::ITALIC),
                    &mut line_spans,
                );
                out.push(Line::from(line_spans));
            }
            MdBlock::Paragraph { spans } => {
                let mut line_spans = Vec::new();
                append_styled_inlines(&spans, Style::default().fg(Color::Gray), &mut line_spans);
                out.push(Line::from(line_spans));
            }
            MdBlock::Blank => {
                out.push(Line::raw(""));
            }
        }
    }

    out
}

fn append_styled_inlines(spans: &[MdInline], base_style: Style, out: &mut Vec<Span<'static>>) {
    for inline in spans {
        match inline {
            MdInline::Text(t) => out.push(Span::styled(t.clone(), base_style)),
            MdInline::Bold(b) => out.push(Span::styled(
                b.clone(),
                base_style.fg(Color::White).add_modifier(Modifier::BOLD),
            )),
            MdInline::Code(c) => out.push(Span::styled(
                c.clone(),
                Style::default()
                    .fg(Color::LightCyan)
                    .bg(Color::Rgb(40, 46, 66)),
            )),
            MdInline::Link { label, .. } => out.push(Span::styled(
                label.clone(),
                Style::default()
                    .fg(Color::LightBlue)
                    .add_modifier(Modifier::UNDERLINED),
            )),
        }
    }
}

fn render_tui_table(
    headers: &[Vec<MdInline>],
    rows: &[Vec<Vec<MdInline>>],
    out: &mut Vec<Line<'static>>,
) {
    let col_count = headers.len();
    if col_count == 0 {
        return;
    }

    let mut col_widths = vec![1usize; col_count];
    for (ci, cell) in headers.iter().enumerate() {
        col_widths[ci] = col_widths[ci].max(inlines_display_width(cell));
    }
    for row in rows {
        for (ci, cell) in row.iter().enumerate().take(col_count) {
            col_widths[ci] = col_widths[ci].max(inlines_display_width(cell));
        }
    }

    let border_style = Style::default().fg(Color::DarkGray);
    let build_border = |left: &str, mid: &str, right: &str| -> Line<'static> {
        let mut s = String::from(left);
        for (ci, &w) in col_widths.iter().enumerate() {
            if ci > 0 {
                s.push_str(mid);
            }
            s.push_str(&"─".repeat(w + 2));
        }
        s.push_str(right);
        Line::from(Span::styled(s, border_style))
    };

    let build_row = |cells: &[Vec<MdInline>], base_style: Style| -> Line<'static> {
        let mut spans = Vec::new();
        spans.push(Span::styled("│", border_style));
        for (ci, &w) in col_widths.iter().enumerate() {
            spans.push(Span::raw(" "));
            if let Some(cell) = cells.get(ci) {
                let cell_w = inlines_display_width(cell);
                append_styled_inlines(cell, base_style, &mut spans);
                if w > cell_w {
                    spans.push(Span::raw(" ".repeat(w - cell_w)));
                }
            } else {
                spans.push(Span::raw(" ".repeat(w)));
            }
            spans.push(Span::raw(" "));
            spans.push(Span::styled("│", border_style));
        }
        Line::from(spans)
    };

    out.push(build_border("┌", "┬", "┐"));
    out.push(build_row(
        headers,
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD),
    ));
    out.push(build_border("├", "┼", "┤"));
    for row in rows {
        out.push(build_row(row, Style::default().fg(Color::White)));
    }
    out.push(build_border("└", "┴", "┘"));
}

/// 生 Markdown 行を簡易的に色付けして Ratatui の Line に変換します。
fn format_raw_markdown_line(line: &str) -> Line<'static> {
    if line.starts_with("# ") {
        Line::from(Span::styled(
            line.to_string(),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
        ))
    } else if line.starts_with("## ") {
        Line::from(Span::styled(
            line.to_string(),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ))
    } else if line.starts_with("### ") {
        Line::from(Span::styled(
            line.to_string(),
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        ))
    } else if line.starts_with("```") {
        Line::from(Span::styled(
            line.to_string(),
            Style::default().fg(Color::DarkGray),
        ))
    } else if line.starts_with('|') {
        Line::from(Span::styled(
            line.to_string(),
            Style::default().fg(Color::LightBlue),
        ))
    } else if line.trim_start().starts_with('-') || line.trim_start().starts_with('*') {
        Line::from(Span::styled(
            line.to_string(),
            Style::default().fg(Color::White),
        ))
    } else {
        Line::from(Span::styled(
            line.to_string(),
            Style::default().fg(Color::Gray),
        ))
    }
}

/// 指定パーセント幅・高さの中央矩形領域を計算します。
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::vertical([
        Constraint::Percentage((100 - percent_y) / 2),
        Constraint::Percentage(percent_y),
        Constraint::Percentage((100 - percent_y) / 2),
    ])
    .split(r);

    Layout::horizontal([
        Constraint::Percentage((100 - percent_x) / 2),
        Constraint::Percentage(percent_x),
        Constraint::Percentage((100 - percent_x) / 2),
    ])
    .split(popup_layout[1])[1]
}
