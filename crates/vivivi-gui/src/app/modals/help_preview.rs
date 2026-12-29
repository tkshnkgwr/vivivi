//! ヘルプモーダル (:help / F1) および印刷・出力プレビューモーダル (:preview / :todo / :diff 等) 描画モジュール。

use eframe::egui;

use super::super::ViviviGuiApp;
use crate::theme::GuiPalette;

impl ViviviGuiApp {
    /// 5.1 ヘルプビューア (:help / F1) モーダルを描画します。
    pub(super) fn render_help_modal(&mut self, ctx: &egui::Context, pal: &GuiPalette) {
        if self.core.show_help {
            let mut open = self.core.show_help;
            let title = if self.core.help_title.is_empty() {
                "vivivi Help".to_string()
            } else {
                self.core.help_title.clone()
            };
            let screen_rect = ctx.content_rect();
            let help_width = (screen_rect.width() - 32.0).clamp(620.0, 1240.0);
            let help_height = (screen_rect.height() - 64.0).clamp(360.0, 960.0);
            let help_pos = egui::Pos2::new(
                (screen_rect.left() + (screen_rect.width() - help_width) * 0.5).max(8.0),
                (screen_rect.top() + (screen_rect.height() - help_height) * 0.5).max(24.0),
            );
            egui::Window::new(title)
                .id(egui::Id::unique("vivivi_help_modal_v3"))
                .open(&mut open)
                .default_pos(help_pos)
                .default_size([help_width, help_height])
                .show(ctx, |ui| {
                    let is_ja = self.is_ja();
                    let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
                    ui.horizontal(|ui| {
                        if crate::app::panels::ui_icons::ui_icon_selectable(
                            ui,
                            self.core.help_markdown_preview,
                            crate::app::panels::ui_icons::UiIcon::Eye,
                            tr("プレビュー", "Preview"),
                        )
                        .clicked()
                        {
                            self.core.help_markdown_preview = true;
                            self.core.help_scroll = 0;
                            self.core.help_max_scroll = None;
                        }
                        if crate::app::panels::ui_icons::ui_icon_selectable(
                            ui,
                            !self.core.help_markdown_preview,
                            crate::app::panels::ui_icons::UiIcon::FileText,
                            tr("生Markdown", "Raw Markdown"),
                        )
                        .clicked()
                        {
                            self.core.help_markdown_preview = false;
                            self.core.help_scroll = 0;
                            self.core.help_max_scroll = None;
                        }
                        ui.separator();
                        if crate::app::panels::ui_icons::ui_icon_button(
                            ui,
                            crate::app::panels::ui_icons::UiIcon::FileText,
                            tr("目次", "Index"),
                        )
                        .on_hover_text(tr(
                            "ヘルプ目次 (index.md) を表示",
                            "Show help index (index.md)",
                        ))
                        .clicked()
                        {
                            self.core.open_help(None);
                            self.last_help_scroll = None;
                        }
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(tr(
                                "（m キーでも表示切替）",
                                "(Press m to toggle view)",
                            ))
                            .small()
                            .color(pal.fg_dimmed),
                        );
                    });
                    ui.separator();

                    let row_height = ui.text_style_height(&egui::TextStyle::Monospace).max(1.0);
                    let scroll_changed = self.last_help_scroll != Some(self.core.help_scroll);
                    let avail_w = ui.available_width().max(40.0);
                    let avail_h = ui.available_height().max(40.0);
                    let mut scroll_area = egui::ScrollArea::both()
                        .id_salt("vivivi_help_scroll")
                        .max_width(avail_w)
                        .max_height(avail_h)
                        .auto_shrink([false, false]);
                    if scroll_changed {
                        scroll_area = scroll_area
                            .vertical_scroll_offset(self.core.help_scroll as f32 * row_height);
                    }
                    let mut clicked_help_link: Option<String> = None;
                    let scroll_out = scroll_area.show(ui, |ui| {
                        if self.core.help_markdown_preview {
                            clicked_help_link =
                                super::markdown_preview::render_gui_markdown_preview(
                                    ui,
                                    &self.core.help_lines,
                                    pal,
                                    &mut self.mermaid_cache,
                                    (avail_w - 28.0).max(240.0),
                                    is_ja,
                                );
                        } else {
                            let joined = self.core.help_lines.join("\n");
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(joined)
                                        .color(pal.fg_text)
                                        .family(egui::FontFamily::Monospace),
                                )
                                .wrap_mode(egui::TextWrapMode::Extend)
                                .selectable(true),
                            );
                        }
                        // 水平スクロールバーやウィンドウ下端との干渉を避ける末尾余白
                        ui.add_space(16.0);
                    });
                    let max_offset_y =
                        (scroll_out.content_size.y - scroll_out.inner_rect.height()).max(0.0);
                    let max_scroll_lines = (max_offset_y / row_height).ceil().max(0.0) as usize;
                    self.core.help_max_scroll = Some(max_scroll_lines);
                    if let Some(target) = clicked_help_link {
                        if target.starts_with("http://") || target.starts_with("https://") {
                            ctx.open_url(egui::OpenUrl::new_tab(target));
                        } else {
                            let path_part = target.split('#').next().unwrap_or(&target).trim();
                            let topic = path_part.strip_prefix("./").unwrap_or(path_part);
                            if !topic.is_empty() {
                                self.core.open_help(Some(topic));
                                self.last_help_scroll = None;
                            }
                        }
                    } else if scroll_changed {
                        self.last_help_scroll = Some(self.core.help_scroll);
                    } else {
                        let synced_line = ((scroll_out.state.clamped_offset().y / row_height)
                            .round()
                            .max(0.0) as usize)
                            .min(max_scroll_lines);
                        self.core.help_scroll = synced_line;
                        self.last_help_scroll = Some(synced_line);
                    }
                });
            self.core.show_help = open;
            if !open {
                self.last_help_scroll = None;
                self.core.help_max_scroll = None;
            }
        } else {
            self.last_help_scroll = None;
            self.core.help_max_scroll = None;
        }
    }

    /// 5.2 印刷・出力プレビュー (:preview / :todo / :diff 等) モーダルを描画します。
    pub(super) fn render_preview_modal(&mut self, ctx: &egui::Context, pal: &GuiPalette) {
        if self.core.show_preview {
            let mut open = self.core.show_preview;
            let screen_rect = ctx.content_rect();
            let preview_width = (screen_rect.width() - 48.0).clamp(760.0, 1120.0);
            let preview_height = (screen_rect.height() - 64.0).clamp(480.0, 880.0);
            let preview_pos = egui::Pos2::new(
                (screen_rect.left() + (screen_rect.width() - preview_width) * 0.5).max(8.0),
                (screen_rect.top() + (screen_rect.height() - preview_height) * 0.5).max(24.0),
            );
            egui::Window::new("Preview / Output")
                .id(egui::Id::unique("vivivi_preview_modal_v2"))
                .open(&mut open)
                .default_pos(preview_pos)
                .default_size([preview_width, preview_height])
                .show(ctx, |ui| {
                    let is_ja = self.is_ja();
                    let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
                    ui.horizontal_wrapped(|ui| {
                        if crate::app::panels::ui_icons::ui_icon_button(
                            ui,
                            crate::app::panels::ui_icons::UiIcon::Printer,
                            tr("印刷 (OSダイアログ)", "Print (OS Dialog)"),
                        )
                        .clicked()
                            && let Err(e) = self.core.open_os_print_dialog()
                        {
                            self.core.status_message = Some(if is_ja {
                                format!("印刷起動エラー: {e}")
                            } else {
                                format!("Print error: {e}")
                            });
                        }
                        if crate::app::panels::ui_icons::ui_icon_button(
                            ui,
                            crate::app::panels::ui_icons::UiIcon::FileText,
                            tr("PDF出力 (p)", "Export PDF (p)"),
                        )
                        .clicked()
                            && let Err(e) = self.core.export_pdf(None)
                        {
                            self.core.status_message = Some(if is_ja {
                                format!("PDF出力エラー: {e}")
                            } else {
                                format!("PDF export error: {e}")
                            });
                        }
                        if self.core.preview_is_print {
                            ui.separator();
                            ui.label(tr("横幅:", "Width:"));
                            if ui.small_button("-10").clicked() {
                                self.core.adjust_preview_columns(-10);
                            }
                            let mut cols = self.core.preview_columns;
                            let drag = ui.add(
                                egui::DragValue::new(&mut cols)
                                    .range(
                                        vivivi_app::App::PREVIEW_MIN_COLUMNS
                                            ..=vivivi_app::App::PREVIEW_MAX_COLUMNS,
                                    )
                                    .speed(1.0)
                                    .suffix(tr(" 桁", " cols")),
                            );
                            if drag.changed() {
                                self.core.set_preview_columns(cols);
                            }
                            if ui.small_button("+10").clicked() {
                                self.core.adjust_preview_columns(10);
                            }
                            ui.add_space(4.0);
                            for preset in [80usize, 100, 120, 160, 200] {
                                if ui
                                    .selectable_label(
                                        self.core.preview_columns == preset,
                                        format!("{preset}"),
                                    )
                                    .clicked()
                                {
                                    self.core.set_preview_columns(preset);
                                }
                            }
                        }
                    });
                    if self.core.preview_is_print {
                        use vivivi_app::print_engine::{
                            PaperOrientation, PaperSize, PrintMargin,
                        };
                        let mut changed = false;
                        let mut layout_changed = false;
                        ui.horizontal_wrapped(|ui| {
                            ui.label(tr("用紙:", "Paper:"));
                            for ps in [PaperSize::A4, PaperSize::B5, PaperSize::Letter] {
                                if ui
                                    .selectable_label(
                                        self.core.print_options.paper_size == ps,
                                        ps.label(),
                                    )
                                    .clicked()
                                {
                                    self.core.print_options.paper_size = ps;
                                    layout_changed = true;
                                    changed = true;
                                }
                            }
                            ui.separator();
                            for ori in [PaperOrientation::Portrait, PaperOrientation::Landscape] {
                                let ori_label = if is_ja {
                                    ori.label()
                                } else {
                                    match ori {
                                        PaperOrientation::Portrait => "Portrait",
                                        PaperOrientation::Landscape => "Landscape",
                                    }
                                };
                                if ui
                                    .selectable_label(
                                        self.core.print_options.orientation == ori,
                                        ori_label,
                                    )
                                    .clicked()
                                {
                                    self.core.print_options.orientation = ori;
                                    layout_changed = true;
                                    changed = true;
                                }
                            }
                            ui.separator();
                            ui.label(tr("余白:", "Margin:"));
                            for m in [PrintMargin::Narrow, PrintMargin::Normal, PrintMargin::Wide] {
                                let m_label = if is_ja {
                                    m.label()
                                } else {
                                    match m {
                                        PrintMargin::Narrow => "Narrow",
                                        PrintMargin::Normal => "Normal",
                                        PrintMargin::Wide => "Wide",
                                    }
                                };
                                if ui
                                    .selectable_label(
                                        self.core.print_options.margin == m,
                                        m_label,
                                    )
                                    .clicked()
                                {
                                    self.core.print_options.margin = m;
                                    layout_changed = true;
                                    changed = true;
                                }
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .checkbox(
                                    &mut self.core.print_options.show_header,
                                    tr("ヘッダー", "Header"),
                                )
                                .changed()
                            {
                                changed = true;
                            }
                            if ui
                                .checkbox(
                                    &mut self.core.print_options.show_footer,
                                    tr("フッター", "Footer"),
                                )
                                .changed()
                            {
                                changed = true;
                            }
                            if ui
                                .checkbox(
                                    &mut self.core.print_options.show_line_numbers,
                                    tr("行番号", "Line numbers"),
                                )
                                .changed()
                            {
                                changed = true;
                            }
                            ui.checkbox(
                                &mut self.core.print_options.color_syntax,
                                tr("カラー構文ハイライト", "Syntax colors"),
                            );
                        });
                        if layout_changed {
                            self.core.sync_preview_columns_from_print_options();
                        }
                        if changed {
                            self.core.regenerate_print_preview();
                        }
                    }
                    ui.label(
                        egui::RichText::new(if self.core.preview_is_print {
                            tr(
                                "（p: PDF保存 / -,+: 横幅変更 / j,k: スクロール / d,u: 半画面 / g,G: 先頭・末尾 / q,Esc: 閉じる）",
                                "(p: Save PDF / -,+: Width / j,k: Scroll / d,u: Half page / g,G: Top/Bottom / q,Esc: Close)",
                            )
                        } else {
                            tr(
                                "（p: PDF保存 / j,k: スクロール / d,u: 半画面 / g,G: 先頭・末尾 / q,Esc: 閉じる）",
                                "(p: Save PDF / j,k: Scroll / d,u: Half page / g,G: Top/Bottom / q,Esc: Close)",
                            )
                        })
                        .small()
                        .color(pal.fg_dimmed),
                    );
                    ui.separator();
                    let row_height = ui
                        .text_style_height(&egui::TextStyle::Monospace)
                        .max(1.0);
                    let scroll_changed = self.last_preview_scroll != Some(self.core.preview_scroll);
                    let avail_w = ui.available_width().max(40.0);
                    let avail_h = ui.available_height().max(40.0);
                    let mut scroll_area = egui::ScrollArea::both()
                        .id_salt("vivivi_preview_scroll")
                        .max_width(avail_w)
                        .max_height(avail_h)
                        .auto_shrink([false, false]);
                    if scroll_changed {
                        scroll_area = scroll_area
                            .vertical_scroll_offset(self.core.preview_scroll as f32 * row_height);
                    }
                    let scroll_out = scroll_area.show(ui, |ui| {
                        let joined = self.core.preview_lines.join("\n");
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(joined)
                                    .color(pal.fg_text)
                                    .family(egui::FontFamily::Monospace),
                            )
                            .wrap_mode(egui::TextWrapMode::Extend)
                            .selectable(true),
                        );
                        ui.add_space(12.0);
                    });
                    let max_offset_y =
                        (scroll_out.content_size.y - scroll_out.inner_rect.height()).max(0.0);
                    let max_scroll_lines = (max_offset_y / row_height).ceil().max(0.0) as usize;
                    if scroll_changed {
                        self.last_preview_scroll = Some(self.core.preview_scroll);
                    } else {
                        let synced_line = ((scroll_out.state.clamped_offset().y / row_height)
                            .round()
                            .max(0.0) as usize)
                            .min(max_scroll_lines);
                        self.core.preview_scroll = synced_line;
                        self.last_preview_scroll = Some(synced_line);
                    }
                });
            self.core.show_preview = open;
            if !open {
                self.last_preview_scroll = None;
            }
        } else {
            self.last_preview_scroll = None;
        }
    }
}
