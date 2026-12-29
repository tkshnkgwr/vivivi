//! OnePointTips（操作ヒント）モーダルダイアログ描画モジュール。

use eframe::egui;
use egui::{CornerRadius, Frame, Margin, Stroke};

use super::super::ViviviGuiApp;
use crate::theme::GuiPalette;

impl ViviviGuiApp {
    /// OnePointTips（操作ヒント）モーダルを描画します。
    pub(super) fn render_tips_modal(&mut self, ctx: &egui::Context, pal: &GuiPalette) {
        if !self.core.show_tips_dialog {
            return;
        }

        let total = vivivi_app::tips::tip_count();
        let current_idx = self.core.tips_index % total.max(1);
        let tip = vivivi_app::tips::get_tip(current_idx);

        let mut open = self.core.show_tips_dialog;
        let mut go_prev = false;
        let mut go_next = false;
        let mut close_clicked = false;

        let is_ja = self.is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        egui::Window::new(format!("OnePointTips ({} / {})", current_idx + 1, total))
            .id(egui::Id::unique("vivivi_one_point_tips_modal"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .fixed_size(egui::vec2(600.0, 360.0))
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .frame(
                Frame::window(&ctx.global_style())
                    .fill(pal.bg_panel)
                    .stroke(Stroke::new(1.0_f32, pal.border))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::same(16)),
            )
            .show(ctx, |ui| {
                // カテゴリバッジ & ショートカット
                ui.horizontal(|ui| {
                    Frame::NONE
                        .fill(pal.bg_selection)
                        .corner_radius(CornerRadius::same(4))
                        .inner_margin(Margin::symmetric(8, 2))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(tip.category_for(is_ja))
                                    .color(pal.accent_blue)
                                    .size(11.5)
                                    .strong(),
                            );
                        });
                    if !tip.shortcut.is_empty() {
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            super::super::panels::ui_icons::ui_icon(
                                ui,
                                super::super::panels::ui_icons::UiIcon::Keyboard,
                                13.0,
                                pal.fg_dimmed,
                            );
                            ui.label(
                                egui::RichText::new(tip.shortcut)
                                    .color(pal.fg_dimmed)
                                    .monospace()
                                    .size(11.5),
                            );
                        });
                    }
                });

                ui.add_space(10.0);

                // タイトル
                ui.label(
                    egui::RichText::new(tip.title_for(is_ja))
                        .size(16.0)
                        .strong(),
                );

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(8.0);

                // 本文（スクロール対応でフォント拡大時や長文時もフッターと重ならない）
                egui::ScrollArea::vertical()
                    .id_salt("vivivi_tips_body_scroll")
                    .max_height(205.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add(
                            egui::Label::new(egui::RichText::new(tip.body_for(is_ja)).size(13.0))
                                .wrap_mode(egui::TextWrapMode::Wrap),
                        );
                    });

                // 下部フッター（起動時表示チェックボックス ＆ ナビゲーションボタン）
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.horizontal(|ui| {
                        let mut show_on_startup =
                            self.core.config.appearance.gui.show_tips_on_startup;
                        if ui
                            .checkbox(
                                &mut show_on_startup,
                                tr("起動時に表示する", "Show on startup"),
                            )
                            .changed()
                        {
                            self.core.config.appearance.gui.show_tips_on_startup = show_on_startup;
                            let path = vivivi_app::config::AppConfig::default_config_path();
                            let _ = self.core.config.save_to(&path);
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button(tr("閉じる", "Close")).clicked() {
                                close_clicked = true;
                            }
                            if ui.button(tr("次へ ▶", "Next ▶")).clicked() {
                                go_next = true;
                            }
                            if ui.button(tr("◀ 前へ", "◀ Prev")).clicked() {
                                go_prev = true;
                            }
                        });
                    });
                    ui.separator();
                });
            });

        if go_prev {
            self.core.prev_tip();
        } else if go_next {
            self.core.next_tip();
        }

        if !open || close_clicked {
            self.core.close_tips_dialog();
        }
    }
}
