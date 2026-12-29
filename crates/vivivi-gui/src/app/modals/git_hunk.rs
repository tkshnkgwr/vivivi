//! Git Hunk Diff プレビュー＆操作（Revert / Stage / ナビゲーション）モーダル描画モジュール。

use eframe::egui;
use egui::{Color32, CornerRadius, Frame, Margin, Stroke};

use super::super::ViviviGuiApp;
use crate::theme::GuiPalette;

impl ViviviGuiApp {
    /// Git Hunk Diff プレビューモーダル（`:gitdiff` / `:hunk` / ガタークリック）を描画します。
    pub(super) fn render_git_hunk_modal(&mut self, ctx: &egui::Context, pal: &GuiPalette) {
        if !self.core.show_git_hunk_popup {
            return;
        }

        // Esc キーで閉じる
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.core.show_git_hunk_popup = false;
            return;
        }

        self.core.sync_git_diff_if_dirty();
        let total_hunks = self.core.git_hunks.len();
        let Some((hunk_idx, hunk)) = self.core.current_git_hunk().map(|(i, h)| (i, h.clone()))
        else {
            self.core.show_git_hunk_popup = false;
            return;
        };

        let mut open = self.core.show_git_hunk_popup;
        let mut go_prev = false;
        let mut go_next = false;
        let mut do_revert = false;
        let mut do_stage = false;

        let title = format!(
            "Git Hunk Diff ({}/{}) — L{}",
            hunk_idx + 1,
            total_hunks,
            hunk.start_line + 1
        );

        let is_ja = self.is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        egui::Window::new(title)
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(640.0)
            .default_height(380.0)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .frame(
                Frame::window(&ctx.global_style())
                    .fill(pal.bg_panel)
                    .stroke(Stroke::new(1.0, pal.border))
                    .corner_radius(CornerRadius::same(4))
                    .inner_margin(Margin::same(10)),
            )
            .show(ctx, |ui| {
                // 操作バー
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .button(tr("◀ 前のHunk ([c)", "◀ Prev Hunk ([c)"))
                        .clicked()
                    {
                        go_prev = true;
                    }
                    if ui
                        .button(tr("次のHunk (]c) ▶", "Next Hunk (]c) ▶"))
                        .clicked()
                    {
                        go_next = true;
                    }
                    ui.separator();
                    if ui
                        .button(
                            egui::RichText::new(tr("↩ Hunk 取消 (Revert)", "↩ Revert Hunk"))
                                .color(pal.accent_red),
                        )
                        .on_hover_text(tr(
                            "この Hunk の変更を HEAD の状態に戻します (:gitrevert)",
                            "Revert this hunk to HEAD (:gitrevert)",
                        ))
                        .clicked()
                    {
                        do_revert = true;
                    }
                    if crate::app::panels::ui_icons::ui_icon_button_colored(
                        ui,
                        crate::app::panels::ui_icons::UiIcon::Plus,
                        tr("ファイルをステージ (git add)", "Stage File (git add)"),
                        None,
                        Some(pal.accent_green),
                    )
                    .on_hover_text(tr(
                        "現在のファイルを git add でステージングします (:gitadd)",
                        "Stage the current file with git add (:gitadd)",
                    ))
                    .clicked()
                    {
                        do_stage = true;
                    }
                });

                ui.add_space(6.0);
                ui.separator();
                ui.add_space(4.0);

                // Diff 本文（赤背景: 削除行 / 緑背景: 追加行）
                let del_bg = Color32::from_rgba_unmultiplied(
                    pal.accent_red.r(),
                    pal.accent_red.g(),
                    pal.accent_red.b(),
                    38,
                );
                let add_bg = Color32::from_rgba_unmultiplied(
                    pal.accent_green.r(),
                    pal.accent_green.g(),
                    pal.accent_green.b(),
                    38,
                );

                egui::ScrollArea::both()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        for line in &hunk.old_lines {
                            Frame::NONE
                                .fill(del_bg)
                                .inner_margin(Margin::symmetric(6, 1))
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.label(
                                        egui::RichText::new(format!("- {line}"))
                                            .color(pal.accent_red)
                                            .family(egui::FontFamily::Monospace),
                                    );
                                });
                        }
                        for line in &hunk.new_lines {
                            Frame::NONE
                                .fill(add_bg)
                                .inner_margin(Margin::symmetric(6, 1))
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.label(
                                        egui::RichText::new(format!("+ {line}"))
                                            .color(pal.accent_green)
                                            .family(egui::FontFamily::Monospace),
                                    );
                                });
                        }
                    });
            });

        self.core.show_git_hunk_popup = open;

        if go_prev {
            self.core.jump_prev_git_hunk();
        } else if go_next {
            self.core.jump_next_git_hunk();
        } else if do_revert {
            if let Err(e) = self.core.revert_git_hunk(Some(hunk_idx)) {
                self.core.status_message = Some(e);
            }
        } else if do_stage && let Err(e) = self.core.stage_current_file() {
            self.core.status_message = Some(e);
        }
    }
}
