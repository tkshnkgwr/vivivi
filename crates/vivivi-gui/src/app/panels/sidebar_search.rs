//! サイドバーの Search（Grep 検索）タブ描画モジュール。

use eframe::egui;
use egui::{Color32, Vec2};

use super::super::ViviviGuiApp;
use crate::theme::GuiPalette;

/// 検索結果プレビュー文字列を構築し、`col` / `match_len`（1-indexed / 文字単位）に基づき一致箇所を強調します。
///
/// `trim()` により先頭の空白が落ちる分のオフセットを補正し、
/// 一致箇所が 80 文字より後ろにある場合はその手前から切り出してプレビューに収めます。
pub(crate) fn build_highlighted_grep_preview(
    line_text: &str,
    col: usize,
    match_len: usize,
    pal: &GuiPalette,
) -> egui::text::LayoutJob {
    const MAX_PREVIEW_CHARS: usize = 120;
    const SCROLL_TRIGGER_COL: usize = 80;
    const SCROLL_LEAD_CHARS: usize = 20;

    let leading_ws = line_text.chars().take_while(|c| c.is_whitespace()).count();
    let trimmed = line_text.trim();
    let chars: Vec<char> = trimmed.chars().collect();
    let total = chars.len();

    let orig_start = col.saturating_sub(1);
    let orig_end = orig_start.saturating_add(match_len);
    let hl_start = orig_start.saturating_sub(leading_ws).min(total);
    let hl_end = orig_end.saturating_sub(leading_ws).min(total);

    let (win_start, add_ellipsis) = if hl_start > SCROLL_TRIGGER_COL {
        (hl_start.saturating_sub(SCROLL_LEAD_CHARS), true)
    } else {
        (0, false)
    };
    let win_end = win_start.saturating_add(MAX_PREVIEW_CHARS).min(total);

    let mut job = egui::text::LayoutJob::default();
    let font_id = egui::FontId::proportional(11.0);
    let normal_fmt = egui::TextFormat {
        font_id: font_id.clone(),
        color: pal.fg_text,
        ..Default::default()
    };
    let highlight_bg = GuiPalette::blend(
        pal.bg_panel,
        pal.accent_yellow,
        if pal.is_dark { 0.28 } else { 0.35 },
    );
    let highlight_fmt = egui::TextFormat {
        font_id,
        color: pal.accent_yellow,
        background: highlight_bg,
        ..Default::default()
    };

    if add_ellipsis {
        job.append("…", 0.0, normal_fmt.clone());
    }

    let local_hl_start = hl_start.saturating_sub(win_start).min(win_end - win_start);
    let local_hl_end = hl_end.saturating_sub(win_start).min(win_end - win_start);
    let window = &chars[win_start..win_end];

    if local_hl_start < local_hl_end {
        if local_hl_start > 0 {
            let prefix: String = window[..local_hl_start].iter().collect();
            job.append(&prefix, 0.0, normal_fmt.clone());
        }
        let matched: String = window[local_hl_start..local_hl_end].iter().collect();
        job.append(&matched, 0.0, highlight_fmt);
        if local_hl_end < window.len() {
            let suffix: String = window[local_hl_end..].iter().collect();
            job.append(&suffix, 0.0, normal_fmt);
        }
    } else {
        let all: String = window.iter().collect();
        job.append(&all, 0.0, normal_fmt);
    }

    job
}

impl ViviviGuiApp {
    /// サイドバーの Search（Grep 検索）タブを描画します。
    pub(super) fn render_search_tab(&mut self, ui: &mut egui::Ui, pal: &crate::theme::GuiPalette) {
        let is_ja = self.is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        ui.label(
            egui::RichText::new("GREP SEARCH")
                .color(pal.fg_dimmed)
                .size(11.0),
        );
        ui.add_space(4.0);

        let mut trigger_search = false;
        let mut trigger_cancel = false;
        let query_resp = ui.add(
            egui::TextEdit::singleline(&mut self.grep_query)
                .desired_width(f32::INFINITY)
                .hint_text(tr("検索文字列 / 正規表現...", "Search text / regex...")),
        );
        if self.grep_focus_input {
            query_resp.request_focus();
            self.grep_focus_input = false;
        }
        if query_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            trigger_search = true;
        }

        ui.add_space(4.0);
        let dir_hint = if is_ja {
            format!("対象フォルダ (既定: {})", self.current_dir.display())
        } else {
            format!("Target folder (default: {})", self.current_dir.display())
        };
        let dir_resp = ui.add(
            egui::TextEdit::singleline(&mut self.grep_dir)
                .desired_width(f32::INFINITY)
                .hint_text(dir_hint),
        );
        if dir_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            trigger_search = true;
        }

        ui.add_space(4.0);
        let ext_resp = ui.add(
            egui::TextEdit::singleline(&mut self.grep_ext_filter)
                .desired_width(f32::INFINITY)
                .hint_text(tr(
                    "拡張子フィルタ (例: md,txt)",
                    "Extensions (e.g. md,txt)",
                )),
        );
        if ext_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            trigger_search = true;
        }

        ui.add_space(4.0);
        let exclude_resp = ui.add(
            egui::TextEdit::singleline(&mut self.grep_exclude_filter)
                .desired_width(f32::INFINITY)
                .hint_text(tr(
                    "除外フォルダ/パターン (例: target,node_modules,*.min.js)",
                    "Exclude folders/globs (e.g. target,node_modules,*.min.js)",
                )),
        );
        if exclude_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            trigger_search = true;
        }

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.checkbox(
                &mut self.grep_ignore_case,
                tr("Aa 大小無視", "Aa Ignore case"),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.grep_in_progress {
                    if super::ui_icons::ui_icon_button(
                        ui,
                        super::ui_icons::UiIcon::Close,
                        tr("中止", "Stop"),
                    )
                    .clicked()
                    {
                        trigger_cancel = true;
                    }
                    ui.add(egui::Spinner::new().size(14.0));
                } else if super::ui_icons::ui_icon_button(
                    ui,
                    super::ui_icons::UiIcon::Search,
                    tr("検索", "Search"),
                )
                .clicked()
                {
                    trigger_search = true;
                }
            });
        });

        if trigger_cancel {
            self.cancel_grep_search();
        } else if trigger_search {
            self.run_grep_search();
        }

        ui.separator();
        self.render_search_results(ui, pal);
    }

    /// Grep 検索の状態表示と結果一覧（仮想スクロール）を描画します。
    fn render_search_results(&mut self, ui: &mut egui::Ui, pal: &crate::theme::GuiPalette) {
        let is_ja = self.is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        if let Some(ref err) = self.grep_error {
            ui.label(egui::RichText::new(err).color(pal.accent_red).size(11.5));
            return;
        }

        if self.grep_in_progress {
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(12.0));
                ui.label(
                    egui::RichText::new(tr("検索中...", "Searching..."))
                        .color(pal.accent_blue)
                        .size(11.0),
                );
            });
            return;
        }

        if self.grep_has_searched {
            let count_text = if self.grep_truncated {
                if is_ja {
                    format!("{} 件の一致（上限のため打ち切り）", self.grep_results.len())
                } else {
                    format!("{} matches (truncated)", self.grep_results.len())
                }
            } else if is_ja {
                format!("{} 件の一致", self.grep_results.len())
            } else {
                format!("{} matches", self.grep_results.len())
            };
            let count_color = if self.grep_truncated {
                pal.accent_yellow
            } else {
                pal.fg_dimmed
            };
            ui.label(
                egui::RichText::new(count_text)
                    .color(count_color)
                    .size(11.0),
            );
            ui.add_space(2.0);
        }

        let mut clicked_match: Option<vivivi_modes::GrepMatch> = None;
        let base_dir = self.grep_active_dir.clone();
        let total_rows = self.grep_results.len();
        let row_height = 42.0;

        egui::ScrollArea::vertical()
            .id_salt("grep_results_scroll")
            .auto_shrink([false, false])
            .show_rows(ui, row_height, total_rows, |ui, row_range| {
                for idx in row_range {
                    let Some(m) = self.grep_results.get(idx) else {
                        continue;
                    };
                    let rel_path = m
                        .file_path
                        .strip_prefix(&base_dir)
                        .unwrap_or(&m.file_path)
                        .to_string_lossy();
                    let header = format!("{}:{}", rel_path, m.lineno);
                    let preview_hover: String = m.line_text.trim().chars().take(120).collect();
                    let preview_job =
                        build_highlighted_grep_preview(&m.line_text, m.col, m.match_len, pal);

                    let resp = ui
                        .push_id(("grep_match", idx), |ui| {
                            ui.allocate_ui_with_layout(
                                Vec2::new(ui.available_width(), row_height),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    let btn = egui::Button::new(
                                        egui::RichText::new(&header)
                                            .color(pal.accent_blue)
                                            .size(11.5),
                                    )
                                    .fill(Color32::TRANSPARENT)
                                    .stroke(egui::Stroke::NONE)
                                    .truncate()
                                    .min_size(Vec2::new(ui.available_width(), 0.0));
                                    let r = ui.add(btn);
                                    ui.add(egui::Label::new(preview_job).truncate());
                                    ui.separator();
                                    r
                                },
                            )
                            .inner
                        })
                        .inner
                        .on_hover_text(format!(
                            "{}:{}\n{}",
                            m.file_path.display(),
                            m.lineno,
                            preview_hover
                        ));

                    if resp.clicked() {
                        clicked_match = Some(m.clone());
                    }
                }
            });

        if let Some(matched) = clicked_match {
            self.open_grep_match(&matched);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_palette() -> GuiPalette {
        GuiPalette::from_theme(&vivivi_app::theme::Theme::load_by_name("tokyo-night"))
    }

    #[test]
    fn test_highlighted_grep_preview_handles_indent_offset_and_multibyte() {
        let pal = test_palette();
        // 先頭4スペース + "日本語テスト target 完了"
        // "target" は 1-indexed 文字位置: 4 + 6 + 1 + 1 = 12, 長さ 6
        let line = "    日本語テスト target 完了";
        let job = build_highlighted_grep_preview(line, 12, 6, &pal);
        assert_eq!(job.text, "日本語テスト target 完了");
        assert_eq!(job.sections.len(), 3);
        let mid = &job.sections[1];
        assert_eq!(
            &job.text[mid.byte_range.start.0..mid.byte_range.end.0],
            "target"
        );
        assert_eq!(mid.format.color, pal.accent_yellow);
    }

    #[test]
    fn test_highlighted_grep_preview_windows_long_line_and_clamps() {
        let pal = test_palette();
        let line = format!("{}NEEDLE_tail", "x".repeat(100));
        let job = build_highlighted_grep_preview(&line, 101, 6, &pal);
        assert!(job.text.starts_with('…'));
        assert!(job.text.contains("NEEDLE"));
        let has_hl = job.sections.iter().any(|s| {
            &job.text[s.byte_range.start.0..s.byte_range.end.0] == "NEEDLE"
                && s.format.color == pal.accent_yellow
        });
        assert!(has_hl);

        // 範囲外 col / match_len でもパニックせず安全にクランプ
        let safe = build_highlighted_grep_preview("short", 999, 50, &pal);
        assert_eq!(safe.text, "short");

        // 先頭空白を含むマッチではトリムされた空白分だけハイライト長が縮むこと
        let ws_match = build_highlighted_grep_preview("    abc", 3, 4, &pal);
        assert_eq!(ws_match.text, "abc");
        assert_eq!(ws_match.sections.len(), 2);
        let hl = &ws_match.sections[0];
        assert_eq!(
            &ws_match.text[hl.byte_range.start.0..hl.byte_range.end.0],
            "ab"
        );
        assert_eq!(hl.format.color, pal.accent_yellow);
    }
}
