//! サイドバーの Search（Grep 検索）タブ描画モジュール。

use eframe::egui;
use egui::{Color32, Vec2};

use super::super::ViviviGuiApp;

impl ViviviGuiApp {
    /// サイドバーの Search（Grep 検索）タブを描画します。
    pub(super) fn render_search_tab(&mut self, ui: &mut egui::Ui, pal: &crate::theme::GuiPalette) {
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
                .hint_text("検索文字列 / 正規表現..."),
        );
        if self.grep_focus_input {
            query_resp.request_focus();
            self.grep_focus_input = false;
        }
        if query_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            trigger_search = true;
        }

        ui.add_space(4.0);
        let dir_hint = format!("対象フォルダ (既定: {})", self.current_dir.display());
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
                .hint_text("拡張子フィルタ (例: md,txt)"),
        );
        if ext_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            trigger_search = true;
        }

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.grep_ignore_case, "Aa 大小無視");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.grep_in_progress {
                    if super::ui_icons::ui_icon_button(ui, super::ui_icons::UiIcon::Close, "中止")
                        .clicked()
                    {
                        trigger_cancel = true;
                    }
                    ui.add(egui::Spinner::new().size(14.0));
                } else if super::ui_icons::ui_icon_button(
                    ui,
                    super::ui_icons::UiIcon::Search,
                    "検索",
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
        if let Some(ref err) = self.grep_error {
            ui.label(egui::RichText::new(err).color(pal.accent_red).size(11.5));
            return;
        }

        if self.grep_in_progress {
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(12.0));
                ui.label(
                    egui::RichText::new("検索中...")
                        .color(pal.accent_blue)
                        .size(11.0),
                );
            });
            return;
        }

        if self.grep_has_searched {
            let count_text = if self.grep_truncated {
                format!("{} 件の一致（上限のため打ち切り）", self.grep_results.len())
            } else {
                format!("{} 件の一致", self.grep_results.len())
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
                    let preview: String = m.line_text.trim().chars().take(120).collect();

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
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(&preview)
                                                .color(pal.fg_text)
                                                .size(11.0),
                                        )
                                        .truncate(),
                                    );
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
                            preview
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
