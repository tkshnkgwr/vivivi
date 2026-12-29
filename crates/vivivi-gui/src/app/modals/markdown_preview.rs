//! Markdown リッチプレビュー描画および Mermaid 図クリック拡大モーダルモジュール。
//!
//! 共通 Markdown パーサー（`vivivi_app::tui::ui::markdown`）が解析したブロック列を
//! `egui` ウィジェットとして描画し、```` ```mermaid ```` ブロックの SVG ラスタライズ表示・
//! 図/コード切替・クリック拡大＆原寸（100%）ビューアを提供します。

use eframe::egui;

use super::super::ViviviGuiApp;
use crate::theme::GuiPalette;

impl ViviviGuiApp {
    /// 5.3 Mermaid 図のクリック拡大・原寸表示モーダルを描画します。
    pub(super) fn render_mermaid_viewer_modal(&mut self, ctx: &egui::Context, pal: &GuiPalette) {
        if !self.mermaid_cache.viewer.open {
            return;
        }

        use crate::mermaid::MermaidZoomMode;

        let is_ja = self.is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        let mut open = self.mermaid_cache.viewer.open;
        let title = if self.mermaid_cache.viewer.title.is_empty() {
            tr("Mermaid 図ビューア", "Mermaid Diagram Viewer").to_string()
        } else {
            self.mermaid_cache.viewer.title.clone()
        };
        let code = self.mermaid_cache.viewer.code.clone();

        let screen_rect = ctx.content_rect();
        let modal_w = (screen_rect.width() * 0.88).clamp(520.0, 1480.0);
        let modal_h = (screen_rect.height() * 0.86).clamp(380.0, 1020.0);
        let modal_pos = egui::Pos2::new(
            (screen_rect.left() + (screen_rect.width() - modal_w) * 0.5).max(8.0),
            (screen_rect.top() + (screen_rect.height() - modal_h) * 0.5).max(24.0),
        );

        egui::Window::new(title)
            .id(egui::Id::unique("vivivi_mermaid_viewer_modal_v1"))
            .open(&mut open)
            .default_pos(modal_pos)
            .default_size([modal_w, modal_h])
            .collapsible(false)
            .show(ctx, |ui| {
                let mut zoom_mode = self.mermaid_cache.viewer.zoom_mode;
                ui.horizontal_wrapped(|ui| {
                    if super::super::panels::ui_icons::ui_icon_selectable(
                        ui,
                        zoom_mode == MermaidZoomMode::Fit,
                        super::super::panels::ui_icons::UiIcon::Search,
                        tr("フィット (f)", "Fit (f)"),
                    )
                    .clicked()
                    {
                        zoom_mode = MermaidZoomMode::Fit;
                    }
                    if super::super::panels::ui_icons::ui_icon_selectable(
                        ui,
                        zoom_mode == MermaidZoomMode::Actual,
                        super::super::panels::ui_icons::UiIcon::Maximize,
                        tr("原寸 100% (0)", "Actual 100% (0)"),
                    )
                    .clicked()
                    {
                        zoom_mode = MermaidZoomMode::Actual;
                    }
                    ui.separator();
                    if ui.small_button("－").clicked() {
                        let cur = match zoom_mode {
                            MermaidZoomMode::Custom(z) => z,
                            _ => 1.0,
                        };
                        zoom_mode = MermaidZoomMode::Custom((cur - 0.25).clamp(0.25, 4.0));
                    }
                    let zoom_label = match zoom_mode {
                        MermaidZoomMode::Fit => tr("フィット", "Fit").to_string(),
                        MermaidZoomMode::Actual => "100%".to_string(),
                        MermaidZoomMode::Custom(z) => format!("{}%", (z * 100.0).round() as u32),
                    };
                    ui.label(egui::RichText::new(zoom_label).color(pal.fg_text).strong());
                    if ui.small_button("＋").clicked() {
                        let cur = match zoom_mode {
                            MermaidZoomMode::Custom(z) => z,
                            _ => 1.0,
                        };
                        zoom_mode = MermaidZoomMode::Custom((cur + 0.25).clamp(0.25, 4.0));
                    }
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new(tr("（Esc / q で閉じる）", "(Esc / q to close)"))
                            .small()
                            .color(pal.fg_dimmed),
                    );
                });
                self.mermaid_cache.viewer.zoom_mode = zoom_mode;
                ui.separator();

                let avail_w = ui.available_width().max(80.0);
                let avail_h = ui.available_height().max(80.0);
                let dpi = ctx.pixels_per_point().clamp(1.0, 2.5);
                let zoom_hint = match zoom_mode {
                    MermaidZoomMode::Custom(z) => z.max(1.0),
                    _ => 1.0,
                };
                let raster_scale = (dpi * zoom_hint).clamp(1.0, 3.0);

                egui::ScrollArea::both()
                    .id_salt("vivivi_mermaid_viewer_scroll")
                    .max_width(avail_w)
                    .max_height(avail_h)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        match self
                            .mermaid_cache
                            .get_or_render(ctx, &code, pal, raster_scale)
                        {
                            Ok((texture, logical_size)) => {
                                let display_size = match zoom_mode {
                                    MermaidZoomMode::Fit => {
                                        let fit_w = (avail_w - 20.0).max(80.0);
                                        let fit_h = (avail_h - 20.0).max(80.0);
                                        let ratio = (fit_w / logical_size.x.max(1.0))
                                            .min(fit_h / logical_size.y.max(1.0))
                                            .min(1.0);
                                        logical_size * ratio
                                    }
                                    MermaidZoomMode::Actual => logical_size,
                                    MermaidZoomMode::Custom(z) => logical_size * z,
                                };
                                ui.add(egui::Image::new((texture.id(), display_size)));
                                ui.add_space(12.0);
                            }
                            Err(err) => {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 4.0;
                                    super::super::panels::ui_icons::ui_icon(
                                        ui,
                                        super::super::panels::ui_icons::UiIcon::AlertTriangle,
                                        13.0,
                                        pal.accent_red,
                                    );
                                    ui.label(egui::RichText::new(err).color(pal.accent_red));
                                });
                            }
                        }
                    });
            });

        self.mermaid_cache.viewer.open = open;
    }
}

/// ヘルプ・編集中バッファ用 Markdown 行配列を `egui` のリッチプレビュー UI として描画します。
///
/// リンクがクリックされた場合は、遷移先の URL または相対パス（例: `basic.md`）を返します。
pub(super) fn render_gui_markdown_preview(
    ui: &mut egui::Ui,
    lines: &[String],
    pal: &GuiPalette,
    mermaid_cache: &mut crate::mermaid::MermaidCache,
    max_diagram_width: f32,
    is_ja: bool,
) -> Option<String> {
    use vivivi_app::tui::ui::markdown::{MdBlock, parse_markdown};

    let mut clicked_link: Option<String> = None;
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
                render_inline_spans(
                    ui,
                    spans,
                    InlineRenderStyle {
                        font_size,
                        base_color: color,
                        is_heading: true,
                        underline,
                        wrap: true,
                    },
                    pal,
                    &mut clicked_link,
                );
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
                if lang.eq_ignore_ascii_case("mermaid") {
                    render_mermaid_code_block(
                        ui,
                        block_idx,
                        lines,
                        pal,
                        mermaid_cache,
                        max_diagram_width,
                        is_ja,
                    );
                } else if lang.eq_ignore_ascii_case("svg") {
                    render_svg_code_block(ui, lines, pal, mermaid_cache, max_diagram_width, is_ja);
                } else {
                    render_plain_code_block(ui, lang, lines, pal);
                }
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
                                    render_inline_spans(
                                        ui,
                                        cell,
                                        InlineRenderStyle {
                                            font_size: 13.0,
                                            base_color: pal.accent_yellow,
                                            is_heading: true,
                                            underline: false,
                                            wrap: false,
                                        },
                                        pal,
                                        &mut clicked_link,
                                    );
                                }
                                ui.end_row();

                                for row in rows {
                                    for cell in row {
                                        render_inline_spans(
                                            ui,
                                            cell,
                                            InlineRenderStyle {
                                                font_size: 13.0,
                                                base_color: pal.fg_text,
                                                is_heading: false,
                                                underline: false,
                                                wrap: false,
                                            },
                                            pal,
                                            &mut clicked_link,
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
                    render_inline_spans(
                        ui,
                        spans,
                        InlineRenderStyle {
                            font_size: 13.0,
                            base_color: pal.fg_text,
                            is_heading: false,
                            underline: false,
                            wrap: true,
                        },
                        pal,
                        &mut clicked_link,
                    );
                });
            }
            MdBlock::Quote { spans } => {
                egui::Frame::NONE
                    .fill(GuiPalette::blend(pal.bg_editor, pal.bg_statusline, 0.5))
                    .inner_margin(egui::Margin::symmetric(10, 4))
                    .show(ui, |ui| {
                        render_inline_spans(
                            ui,
                            spans,
                            InlineRenderStyle {
                                font_size: 13.0,
                                base_color: pal.fg_dimmed,
                                is_heading: false,
                                underline: false,
                                wrap: true,
                            },
                            pal,
                            &mut clicked_link,
                        );
                    });
            }
            MdBlock::Paragraph { spans } => {
                render_inline_spans(
                    ui,
                    spans,
                    InlineRenderStyle {
                        font_size: 13.0,
                        base_color: pal.fg_text,
                        is_heading: false,
                        underline: false,
                        wrap: true,
                    },
                    pal,
                    &mut clicked_link,
                );
            }
            MdBlock::Blank => {
                ui.add_space(4.0);
            }
        }
    }

    clicked_link
}

/// インライン Markdown 描画時のテキストスタイル設定。
#[derive(Clone, Copy)]
struct InlineRenderStyle {
    /// フォントサイズ（pt）。
    font_size: f32,
    /// 基本文字色。
    base_color: egui::Color32,
    /// 見出し行かどうか。
    is_heading: bool,
    /// 下線を付与するかどうか。
    underline: bool,
    /// 自動折り返しを有効にするかどうか。
    wrap: bool,
}

/// インライン Markdown 要素列を描画します。
///
/// リンクを含まない場合は高速な単一 `LayoutJob` で描画し、リンクを含む場合は
/// リンク部分をクリック可能なウィジェットとして描画して遷移先を記録します。
fn render_inline_spans(
    ui: &mut egui::Ui,
    spans: &[vivivi_app::tui::ui::markdown::MdInline],
    style: InlineRenderStyle,
    pal: &GuiPalette,
    clicked_link: &mut Option<String>,
) {
    use vivivi_app::tui::ui::markdown::MdInline;
    let InlineRenderStyle {
        font_size,
        base_color,
        is_heading,
        underline,
        wrap,
    } = style;

    let has_link = spans.iter().any(|s| matches!(s, MdInline::Link { .. }));
    if !has_link {
        let job = build_inline_layout_job(spans, font_size, base_color, is_heading, underline, pal);
        let mut label = egui::Label::new(job).selectable(true);
        if !wrap {
            label = label.wrap_mode(egui::TextWrapMode::Extend);
        }
        ui.add(label);
        return;
    }

    let draw_items = |ui: &mut egui::Ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let code_bg = GuiPalette::blend(pal.bg_editor, pal.bg_statusline, 0.85);
        for span in spans {
            match span {
                MdInline::Text(text) => {
                    let mut rich = egui::RichText::new(text).size(font_size).color(base_color);
                    if underline {
                        rich = rich.underline();
                    }
                    ui.add(
                        egui::Label::new(rich)
                            .wrap_mode(if wrap {
                                egui::TextWrapMode::Wrap
                            } else {
                                egui::TextWrapMode::Extend
                            })
                            .selectable(true),
                    );
                }
                MdInline::Bold(text) => {
                    let bold_color = if is_heading {
                        base_color
                    } else {
                        pal.accent_yellow
                    };
                    let mut rich = egui::RichText::new(text)
                        .size(font_size)
                        .color(bold_color)
                        .strong();
                    if underline {
                        rich = rich.underline();
                    }
                    ui.add(
                        egui::Label::new(rich)
                            .wrap_mode(if wrap {
                                egui::TextWrapMode::Wrap
                            } else {
                                egui::TextWrapMode::Extend
                            })
                            .selectable(true),
                    );
                }
                MdInline::Code(code) => {
                    let rich = egui::RichText::new(format!(" {code} "))
                        .size((font_size - 0.5).max(11.0))
                        .family(egui::FontFamily::Monospace)
                        .color(pal.accent_cyan)
                        .background_color(code_bg);
                    ui.add(
                        egui::Label::new(rich)
                            .wrap_mode(if wrap {
                                egui::TextWrapMode::Wrap
                            } else {
                                egui::TextWrapMode::Extend
                            })
                            .selectable(true),
                    );
                }
                MdInline::Link { label, target } => {
                    let rich = egui::RichText::new(label)
                        .size(font_size)
                        .color(pal.accent_blue)
                        .underline();
                    let resp = ui
                        .add(
                            egui::Label::new(rich)
                                .wrap_mode(if wrap {
                                    egui::TextWrapMode::Wrap
                                } else {
                                    egui::TextWrapMode::Extend
                                })
                                .sense(egui::Sense::click()),
                        )
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(target);
                    if resp.clicked() && clicked_link.is_none() {
                        *clicked_link = Some(target.clone());
                    }
                }
            }
        }
    };

    if wrap {
        ui.horizontal_wrapped(draw_items);
    } else {
        ui.horizontal(draw_items);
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

/// 通常のフェンスドコードブロックを描画します。
fn render_plain_code_block(ui: &mut egui::Ui, lang: &str, lines: &[String], pal: &GuiPalette) {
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

/// ```` ```mermaid ```` コードブロックを SVG ラスタライズ図（または生コード）として描画します。
///
/// プレビュー幅に収まるよう自動フィット表示し、図をクリック（またはボタン押下）すると
/// 拡大・原寸表示モーダルを開きます。構文エラー時は生コードへ安全にフォールバックします。
fn render_mermaid_code_block(
    ui: &mut egui::Ui,
    block_idx: usize,
    lines: &[String],
    pal: &GuiPalette,
    mermaid_cache: &mut crate::mermaid::MermaidCache,
    max_diagram_width: f32,
    is_ja: bool,
) {
    let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
    let code = lines.join("\n");
    let mut show_code = mermaid_cache.is_showing_code(&code);
    let mut open_viewer_requested = false;

    egui::Frame::NONE
        .fill(pal.bg_panel)
        .stroke(egui::Stroke::new(1.0_f32, pal.border))
        .corner_radius(egui::CornerRadius::same(4))
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    super::super::panels::ui_icons::ui_icon(
                        ui,
                        super::super::panels::ui_icons::UiIcon::Diagram,
                        13.0,
                        pal.accent_cyan,
                    );
                    ui.label(
                        egui::RichText::new("Mermaid")
                            .small()
                            .strong()
                            .color(pal.accent_cyan),
                    );
                });
                ui.add_space(6.0);
                if ui
                    .selectable_label(!show_code, tr("図", "Diagram"))
                    .clicked()
                {
                    show_code = false;
                    mermaid_cache.set_show_code(&code, false);
                }
                if ui
                    .selectable_label(show_code, tr("コード", "Code"))
                    .clicked()
                {
                    show_code = true;
                    mermaid_cache.set_show_code(&code, true);
                }
                if !show_code
                    && super::super::panels::ui_icons::ui_icon_button(
                        ui,
                        super::super::panels::ui_icons::UiIcon::Search,
                        tr("拡大・原寸", "Zoom"),
                    )
                    .clicked()
                {
                    open_viewer_requested = true;
                }
            });
            ui.add_space(4.0);

            if show_code {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&code)
                            .color(pal.accent_cyan)
                            .family(egui::FontFamily::Monospace),
                    )
                    .wrap_mode(egui::TextWrapMode::Extend)
                    .selectable(true),
                );
            } else {
                let dpi = ui.ctx().pixels_per_point().clamp(1.0, 2.5);
                let fit_w = (max_diagram_width - 24.0).max(200.0);
                match mermaid_cache.get_or_render(ui.ctx(), &code, pal, dpi) {
                    Ok((texture, logical_size)) => {
                        let scale = if logical_size.x > fit_w {
                            fit_w / logical_size.x.max(1.0)
                        } else {
                            1.0
                        };
                        let display_size = logical_size * scale;
                        let img_resp = ui
                            .add(
                                egui::Image::new((texture.id(), display_size))
                                    .sense(egui::Sense::click()),
                            )
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text(tr(
                                "クリックで拡大・原寸表示",
                                "Click to zoom / view actual size",
                            ));
                        if img_resp.clicked() {
                            open_viewer_requested = true;
                        }
                        if scale < 0.99 {
                            let pct = (scale * 100.0).round() as u32;
                            ui.label(
                                egui::RichText::new(if is_ja {
                                    format!("（縮小表示 {pct}% — クリックで原寸表示）")
                                } else {
                                    format!("(Scaled {pct}% — click for actual size)")
                                })
                                .small()
                                .color(pal.fg_dimmed),
                            );
                        }
                    }
                    Err(err) => {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            super::super::panels::ui_icons::ui_icon(
                                ui,
                                super::super::panels::ui_icons::UiIcon::AlertTriangle,
                                13.0,
                                pal.accent_red,
                            );
                            ui.label(egui::RichText::new(err).small().color(pal.accent_red));
                        });
                        ui.add_space(4.0);
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&code)
                                    .color(pal.accent_cyan)
                                    .family(egui::FontFamily::Monospace),
                            )
                            .wrap_mode(egui::TextWrapMode::Extend)
                            .selectable(true),
                        );
                    }
                }
            }
        });

    if open_viewer_requested {
        let title = if is_ja {
            format!("Mermaid 図 #{}", block_idx + 1)
        } else {
            format!("Mermaid Diagram #{}", block_idx + 1)
        };
        mermaid_cache.open_viewer(title, code);
    }
}

/// Markdown プレビュー内の `svg` コードブロックを図／コード切替付きでインライン描画します。
fn render_svg_code_block(
    ui: &mut egui::Ui,
    lines: &[String],
    pal: &GuiPalette,
    mermaid_cache: &mut crate::mermaid::MermaidCache,
    max_diagram_width: f32,
    is_ja: bool,
) {
    let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
    let code = lines.join("\n");
    let mut show_code = mermaid_cache.is_showing_code(&code);

    egui::Frame::NONE
        .fill(pal.bg_panel)
        .stroke(egui::Stroke::new(1.0_f32, pal.border))
        .corner_radius(egui::CornerRadius::same(4))
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    super::super::panels::ui_icons::ui_icon(
                        ui,
                        super::super::panels::ui_icons::UiIcon::Eye,
                        13.0,
                        pal.accent_cyan,
                    );
                    ui.label(
                        egui::RichText::new("SVG")
                            .small()
                            .strong()
                            .color(pal.accent_cyan),
                    );
                });
                ui.add_space(6.0);
                if ui.selectable_label(!show_code, tr("図", "Image")).clicked() {
                    show_code = false;
                    mermaid_cache.set_show_code(&code, false);
                }
                if ui
                    .selectable_label(show_code, tr("コード", "Code"))
                    .clicked()
                {
                    show_code = true;
                    mermaid_cache.set_show_code(&code, true);
                }
            });
            ui.add_space(4.0);

            if show_code {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&code)
                            .color(pal.accent_cyan)
                            .family(egui::FontFamily::Monospace),
                    )
                    .wrap_mode(egui::TextWrapMode::Extend)
                    .selectable(true),
                );
            } else {
                let dpi = ui.ctx().pixels_per_point().clamp(1.0, 2.5);
                let fit_w = (max_diagram_width - 24.0).max(200.0);
                match mermaid_cache.get_or_render_svg(ui.ctx(), &code, dpi) {
                    Ok((texture, logical_size)) => {
                        let scale = if logical_size.x > fit_w {
                            fit_w / logical_size.x.max(1.0)
                        } else {
                            1.0
                        };
                        let display_size = logical_size * scale;
                        ui.add(egui::Image::new((texture.id(), display_size)));
                    }
                    Err(err) => {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            super::super::panels::ui_icons::ui_icon(
                                ui,
                                super::super::panels::ui_icons::UiIcon::AlertTriangle,
                                13.0,
                                pal.accent_red,
                            );
                            ui.label(egui::RichText::new(err).small().color(pal.accent_red));
                        });
                    }
                }
            }
        });
}
