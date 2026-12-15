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
                    ui.horizontal(|ui| {
                        if ui
                            .selectable_label(self.core.help_markdown_preview, "📖 プレビュー")
                            .clicked()
                        {
                            self.core.help_markdown_preview = true;
                            self.core.help_scroll = 0;
                            self.core.help_max_scroll = None;
                        }
                        if ui
                            .selectable_label(!self.core.help_markdown_preview, "📝 生Markdown")
                            .clicked()
                        {
                            self.core.help_markdown_preview = false;
                            self.core.help_scroll = 0;
                            self.core.help_max_scroll = None;
                        }
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new("（m キーでも表示切替）")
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
                    let scroll_out = scroll_area.show(ui, |ui| {
                        if self.core.help_markdown_preview {
                            render_gui_markdown_preview(ui, &self.core.help_lines, pal);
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
                    if scroll_changed {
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
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("🖨 印刷 (OSダイアログ)").clicked()
                            && let Err(e) = self.core.open_os_print_dialog()
                        {
                            self.core.status_message = Some(format!("印刷起動エラー: {e}"));
                        }
                        if ui.button("📄 PDF出力 (p)").clicked()
                            && let Err(e) = self.core.export_pdf(None)
                        {
                            self.core.status_message = Some(format!("PDF出力エラー: {e}"));
                        }
                        if self.core.preview_is_print {
                            ui.separator();
                            ui.label("横幅:");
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
                                    .suffix(" 桁"),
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
                        ui.horizontal_wrapped(|ui| {
                            ui.label("用紙:");
                            for ps in [PaperSize::A4, PaperSize::B5, PaperSize::Letter] {
                                if ui
                                    .selectable_label(
                                        self.core.print_options.paper_size == ps,
                                        ps.label(),
                                    )
                                    .clicked()
                                {
                                    self.core.print_options.paper_size = ps;
                                    changed = true;
                                }
                            }
                            ui.separator();
                            for ori in [PaperOrientation::Portrait, PaperOrientation::Landscape] {
                                if ui
                                    .selectable_label(
                                        self.core.print_options.orientation == ori,
                                        ori.label(),
                                    )
                                    .clicked()
                                {
                                    self.core.print_options.orientation = ori;
                                    changed = true;
                                }
                            }
                            ui.separator();
                            ui.label("余白:");
                            for m in [PrintMargin::Narrow, PrintMargin::Normal, PrintMargin::Wide] {
                                if ui
                                    .selectable_label(
                                        self.core.print_options.margin == m,
                                        m.label(),
                                    )
                                    .clicked()
                                {
                                    self.core.print_options.margin = m;
                                    changed = true;
                                }
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .checkbox(&mut self.core.print_options.show_header, "ヘッダー")
                                .changed()
                            {
                                changed = true;
                            }
                            if ui
                                .checkbox(&mut self.core.print_options.show_footer, "フッター")
                                .changed()
                            {
                                changed = true;
                            }
                            if ui
                                .checkbox(&mut self.core.print_options.show_line_numbers, "行番号")
                                .changed()
                            {
                                changed = true;
                            }
                            ui.checkbox(
                                &mut self.core.print_options.color_syntax,
                                "カラー構文ハイライト",
                            );
                        });
                        if changed {
                            self.core.regenerate_print_preview();
                        }
                    }
                    ui.label(
                        egui::RichText::new(if self.core.preview_is_print {
                            "（p: PDF保存 / -,+: 横幅変更 / j,k: スクロール / d,u: 半画面 / g,G: 先頭・末尾 / q,Esc: 閉じる）"
                        } else {
                            "（p: PDF保存 / j,k: スクロール / d,u: 半画面 / g,G: 先頭・末尾 / q,Esc: 閉じる）"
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

/// ヘルプ用 Markdown 行配列を `egui` のリッチプレビュー UI として描画します。
fn render_gui_markdown_preview(ui: &mut egui::Ui, lines: &[String], pal: &GuiPalette) {
    use vivivi_app::tui::ui::markdown::{MdBlock, parse_markdown};

    let blocks = parse_markdown(lines);
    for (block_idx, block) in blocks.iter().enumerate() {
        match block {
            MdBlock::Heading { level, spans } => {
                if block_idx > 0 {
                    ui.add_space(match level {
                        1 => 10.0,
                        2 => 8.0,
                        _ => 4.0,
                    });
                }
                let (font_size, color, underline) = match level {
                    1 => (19.0, pal.accent_cyan, true),
                    2 => (16.0, pal.accent_yellow, false),
                    3 => (14.5, pal.accent_green, false),
                    _ => (13.5, pal.accent_blue, false),
                };
                let job = build_inline_layout_job(spans, font_size, color, true, underline, pal);
                ui.add(egui::Label::new(job).selectable(true));
                if *level == 1 {
                    ui.separator();
                }
            }
            MdBlock::Rule => {
                ui.add_space(4.0);
                ui.separator();
                ui.add_space(4.0);
            }
            MdBlock::CodeBlock { lang, lines } => {
                egui::Frame::NONE
                    .fill(pal.bg_panel)
                    .stroke(egui::Stroke::new(1.0_f32, pal.border))
                    .corner_radius(egui::CornerRadius::same(3))
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        if !lang.is_empty() {
                            ui.label(
                                egui::RichText::new(lang)
                                    .small()
                                    .color(pal.fg_dimmed)
                                    .family(egui::FontFamily::Monospace),
                            );
                        }
                        let joined = lines.join("\n");
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(joined)
                                    .color(pal.accent_cyan)
                                    .family(egui::FontFamily::Monospace),
                            )
                            .wrap_mode(egui::TextWrapMode::Extend)
                            .selectable(true),
                        );
                    });
            }
            MdBlock::Table { headers, rows } => {
                egui::Frame::NONE
                    .fill(pal.bg_panel)
                    .stroke(egui::Stroke::new(1.0_f32, pal.border))
                    .corner_radius(egui::CornerRadius::same(3))
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        egui::Grid::new(format!("help_md_table_{block_idx}"))
                            .striped(true)
                            .spacing([16.0, 5.0])
                            .show(ui, |ui| {
                                for cell in headers {
                                    let job = build_inline_layout_job(
                                        cell,
                                        13.0,
                                        pal.accent_yellow,
                                        true,
                                        false,
                                        pal,
                                    );
                                    ui.add(
                                        egui::Label::new(job)
                                            .wrap_mode(egui::TextWrapMode::Extend)
                                            .selectable(true),
                                    );
                                }
                                ui.end_row();

                                for row in rows {
                                    for cell in row {
                                        let job = build_inline_layout_job(
                                            cell,
                                            13.0,
                                            pal.fg_text,
                                            false,
                                            false,
                                            pal,
                                        );
                                        ui.add(
                                            egui::Label::new(job)
                                                .wrap_mode(egui::TextWrapMode::Extend)
                                                .selectable(true),
                                        );
                                    }
                                    ui.end_row();
                                }
                            });
                    });
            }
            MdBlock::ListItem {
                indent,
                marker,
                spans,
            } => {
                ui.horizontal_wrapped(|ui| {
                    ui.add_space((*indent as f32) * 16.0 + 6.0);
                    ui.label(
                        egui::RichText::new(marker)
                            .strong()
                            .color(pal.accent_yellow),
                    );
                    let job = build_inline_layout_job(spans, 13.0, pal.fg_text, false, false, pal);
                    ui.add(egui::Label::new(job).selectable(true));
                });
            }
            MdBlock::Quote { spans } => {
                egui::Frame::NONE
                    .fill(GuiPalette::blend(pal.bg_editor, pal.bg_statusline, 0.5))
                    .inner_margin(egui::Margin::symmetric(10, 4))
                    .show(ui, |ui| {
                        let job =
                            build_inline_layout_job(spans, 13.0, pal.fg_dimmed, false, false, pal);
                        ui.add(egui::Label::new(job).selectable(true));
                    });
            }
            MdBlock::Paragraph { spans } => {
                let job = build_inline_layout_job(spans, 13.0, pal.fg_text, false, false, pal);
                ui.add(egui::Label::new(job).selectable(true));
            }
            MdBlock::Blank => {
                ui.add_space(4.0);
            }
        }
    }
}

/// インライン Markdown 要素列から `egui::text::LayoutJob` を構築します。
fn build_inline_layout_job(
    spans: &[vivivi_app::tui::ui::markdown::MdInline],
    font_size: f32,
    base_color: egui::Color32,
    is_heading: bool,
    underline: bool,
    pal: &GuiPalette,
) -> egui::text::LayoutJob {
    use vivivi_app::tui::ui::markdown::MdInline;

    let mut job = egui::text::LayoutJob::default();
    let base_underline = if underline {
        egui::Stroke::new(1.0_f32, base_color)
    } else {
        egui::Stroke::NONE
    };
    let code_bg = GuiPalette::blend(pal.bg_editor, pal.bg_statusline, 0.85);

    for span in spans {
        match span {
            MdInline::Text(text) => {
                job.append(
                    text,
                    0.0,
                    egui::TextFormat {
                        font_id: egui::FontId::proportional(font_size),
                        color: base_color,
                        underline: base_underline,
                        ..Default::default()
                    },
                );
            }
            MdInline::Bold(text) => {
                let bold_color = if is_heading {
                    base_color
                } else {
                    pal.accent_yellow
                };
                job.append(
                    text,
                    0.0,
                    egui::TextFormat {
                        font_id: egui::FontId::proportional(font_size),
                        color: bold_color,
                        underline: base_underline,
                        ..Default::default()
                    },
                );
            }
            MdInline::Code(code) => {
                job.append(
                    &format!(" {code} "),
                    0.0,
                    egui::TextFormat {
                        font_id: egui::FontId::monospace((font_size - 0.5).max(11.0)),
                        color: pal.accent_cyan,
                        background: code_bg,
                        ..Default::default()
                    },
                );
            }
            MdInline::Link { label, .. } => {
                job.append(
                    label,
                    0.0,
                    egui::TextFormat {
                        font_id: egui::FontId::proportional(font_size),
                        color: pal.accent_blue,
                        underline: egui::Stroke::new(1.0_f32, pal.accent_blue),
                        ..Default::default()
                    },
                );
            }
        }
    }

    job
}
