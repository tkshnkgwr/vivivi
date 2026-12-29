//! 中央ペインの画像ビューア（SVG / 限定ラスター画像）描画モジュール。

use std::path::Path;

use eframe::egui;
use egui::{Color32, CornerRadius, Frame, Margin, Pos2, Rect, Stroke, Vec2};

use super::super::ViviviGuiApp;
use super::super::panels::ui_icons::{UiIcon, ui_icon, ui_icon_button, ui_icon_selectable};
use crate::image_viewer::{ImageBackdrop, ImageFileKind, ImageViewerState, ImageZoomMode};
use crate::theme::GuiPalette;

impl ViviviGuiApp {
    /// SVG ソーステキスト編集中にエディタ上部へ表示するプレビュー復帰バナーを描画します。
    pub(super) fn render_svg_source_banner(
        &mut self,
        ui: &mut egui::Ui,
        pal: &GuiPalette,
        path: &Path,
    ) {
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("image.svg");
        let is_ja = self.is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        Frame::NONE
            .fill(pal.bg_panel)
            .stroke(Stroke::new(1.0_f32, pal.border))
            .inner_margin(Margin::symmetric(10, 4))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui_icon(ui, UiIcon::FileText, 13.0, pal.accent_cyan);
                    ui.label(
                        egui::RichText::new(if is_ja {
                            format!("{file_name} (SVG ソース編集中)")
                        } else {
                            format!("{file_name} (Editing SVG source)")
                        })
                        .small()
                        .strong()
                        .color(pal.fg_text),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui_icon_button(
                            ui,
                            UiIcon::Eye,
                            tr("プレビューに戻る", "Back to Preview"),
                        )
                        .clicked()
                        {
                            self.image_viewer
                                .set_svg_source_mode(path.to_path_buf(), false);
                        }
                    });
                });
            });
    }

    /// 中央ペインに画像ビューア（SVG / PNG / JPEG / GIF / WebP / BMP / ICO）を描画します。
    pub(super) fn render_image_viewer(
        &mut self,
        ui: &mut egui::Ui,
        pal: &GuiPalette,
        path: &Path,
        kind: ImageFileKind,
    ) {
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("image")
            .to_string();

        // 画像データを先にキャッシュ経由で取得（ツールバーへ解像度・サイズを表示するため）
        let svg_source = kind.is_svg().then(|| self.core.buffer.to_string());
        let dpi = ui.ctx().pixels_per_point().clamp(1.0, 2.5);
        let zoom_hint = match self.image_viewer.zoom_mode {
            ImageZoomMode::Custom(z) => z.max(1.0),
            _ => 1.0,
        };
        let raster_scale = (dpi * zoom_hint).clamp(1.0, 4.0);

        let load_result = if let Some(ref src) = svg_source {
            self.image_viewer
                .get_or_render_svg(ui.ctx(), src, raster_scale)
                .map(|entry| {
                    (
                        entry.texture.id(),
                        entry.pixel_size,
                        entry.logical_size,
                        entry.file_bytes,
                    )
                })
                .map_err(str::to_string)
        } else {
            self.image_viewer
                .get_or_load_raster(ui.ctx(), path, kind)
                .map(|entry| {
                    (
                        entry.texture.id(),
                        entry.pixel_size,
                        entry.logical_size,
                        entry.file_bytes,
                    )
                })
                .map_err(str::to_string)
        };

        let is_ja = self.is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        let mut switch_to_svg_source = false;
        let mut switch_to_hex = false;

        // 上部ツールバー
        Frame::NONE
            .fill(pal.bg_panel)
            .stroke(Stroke::new(1.0_f32, pal.border))
            .inner_margin(Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui_icon(ui, UiIcon::Eye, 14.0, pal.accent_cyan);
                    ui.label(egui::RichText::new(&file_name).strong().color(pal.fg_text));
                    Frame::NONE
                        .fill(pal.bg_selection)
                        .corner_radius(CornerRadius::same(3))
                        .inner_margin(Margin::symmetric(5, 1))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(kind.label())
                                    .small()
                                    .strong()
                                    .color(pal.accent_cyan),
                            );
                        });
                    if let Ok((_, [w, h], _, bytes)) = load_result {
                        ui.label(
                            egui::RichText::new(format!(
                                "{w}×{h} px  ({})",
                                ImageViewerState::format_file_size(bytes)
                            ))
                            .small()
                            .color(pal.fg_dimmed),
                        );
                    }

                    ui.separator();

                    // ズーム操作
                    let mut zoom_mode = self.image_viewer.zoom_mode;
                    if ui_icon_selectable(
                        ui,
                        matches!(zoom_mode, ImageZoomMode::Fit),
                        UiIcon::Search,
                        tr("フィット", "Fit"),
                    )
                    .clicked()
                    {
                        zoom_mode = ImageZoomMode::Fit;
                    }
                    if ui_icon_selectable(
                        ui,
                        matches!(zoom_mode, ImageZoomMode::Actual),
                        UiIcon::Maximize,
                        tr("原寸 100%", "100%"),
                    )
                    .clicked()
                    {
                        zoom_mode = ImageZoomMode::Actual;
                    }
                    if ui.small_button("－").clicked() {
                        let cur = match zoom_mode {
                            ImageZoomMode::Custom(z) => z,
                            _ => 1.0,
                        };
                        zoom_mode = ImageZoomMode::Custom((cur - 0.25).clamp(0.1, 8.0));
                    }
                    let zoom_text = match zoom_mode {
                        ImageZoomMode::Fit => tr("フィット", "Fit").to_string(),
                        ImageZoomMode::Actual => "100%".to_string(),
                        ImageZoomMode::Custom(z) => format!("{}%", (z * 100.0).round() as u32),
                    };
                    ui.label(egui::RichText::new(zoom_text).small().color(pal.fg_text));
                    if ui.small_button("＋").clicked() {
                        let cur = match zoom_mode {
                            ImageZoomMode::Custom(z) => z,
                            _ => 1.0,
                        };
                        zoom_mode = ImageZoomMode::Custom((cur + 0.25).clamp(0.1, 8.0));
                    }
                    self.image_viewer.zoom_mode = zoom_mode;

                    ui.separator();

                    // 透過背景切替
                    for (mode, label) in [
                        (ImageBackdrop::Checker, tr("チェッカー", "Checker")),
                        (ImageBackdrop::Dark, tr("ダーク", "Dark")),
                        (ImageBackdrop::Light, tr("ライト", "Light")),
                    ] {
                        if ui
                            .selectable_label(self.image_viewer.backdrop == mode, label)
                            .clicked()
                        {
                            self.image_viewer.backdrop = mode;
                        }
                    }

                    ui.separator();

                    if kind.is_svg() {
                        if ui_icon_button(ui, UiIcon::Pencil, tr("ソース編集", "Edit Source"))
                            .clicked()
                        {
                            switch_to_svg_source = true;
                        }
                    } else if ui_icon_button(ui, UiIcon::FileText, tr("Hex 表示", "Hex View"))
                        .clicked()
                    {
                        switch_to_hex = true;
                    }
                });
            });

        // 本体描画領域
        let avail_size = ui.available_size();
        let avail_w = avail_size.x.max(64.0);
        let avail_h = avail_size.y.max(64.0);

        match load_result {
            Ok((tex_id, _, logical_size, _)) => {
                let display_size = match self.image_viewer.zoom_mode {
                    ImageZoomMode::Fit => {
                        let fit_w = (avail_w - 32.0).max(32.0);
                        let fit_h = (avail_h - 32.0).max(32.0);
                        let ratio = (fit_w / logical_size.x.max(1.0))
                            .min(fit_h / logical_size.y.max(1.0))
                            .min(1.0);
                        logical_size * ratio
                    }
                    ImageZoomMode::Actual => logical_size,
                    ImageZoomMode::Custom(z) => logical_size * z.clamp(0.1, 8.0),
                };

                egui::ScrollArea::both()
                    .id_salt("vivivi_image_viewer_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let pad = 16.0;
                        let content_w = avail_w.max(display_size.x + pad * 2.0);
                        let content_h = avail_h.max(display_size.y + pad * 2.0);
                        let (canvas_rect, _) = ui.allocate_exact_size(
                            Vec2::new(content_w, content_h),
                            egui::Sense::hover(),
                        );
                        let img_rect = Rect::from_center_size(canvas_rect.center(), display_size);
                        paint_image_backdrop(ui.painter(), img_rect, self.image_viewer.backdrop);
                        ui.painter().image(
                            tex_id,
                            img_rect,
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                        ui.painter().rect_stroke(
                            img_rect,
                            CornerRadius::ZERO,
                            Stroke::new(1.0_f32, pal.border),
                            egui::StrokeKind::Outside,
                        );
                    });
            }
            Err(err) => {
                ui.centered_and_justified(|ui| {
                    ui.vertical_centered(|ui| {
                        ui_icon(ui, UiIcon::AlertTriangle, 28.0, pal.accent_red);
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new(err).color(pal.accent_red).strong());
                        if kind.is_svg() {
                            ui.add_space(8.0);
                            if ui_icon_button(
                                ui,
                                UiIcon::Pencil,
                                tr("ソースを編集して修正する", "Edit Source to Fix"),
                            )
                            .clicked()
                            {
                                switch_to_svg_source = true;
                            }
                        }
                    });
                });
            }
        }

        if switch_to_svg_source {
            self.image_viewer
                .set_svg_source_mode(path.to_path_buf(), true);
        }
        if switch_to_hex {
            self.core.toggle_hex_mode();
        }
    }
}

/// 透過確認用の背景（市松模様 / ダーク / ライト）を描画します。
fn paint_image_backdrop(painter: &egui::Painter, rect: Rect, backdrop: ImageBackdrop) {
    match backdrop {
        ImageBackdrop::Dark => {
            painter.rect_filled(rect, CornerRadius::ZERO, Color32::from_rgb(30, 32, 40));
        }
        ImageBackdrop::Light => {
            painter.rect_filled(rect, CornerRadius::ZERO, Color32::from_rgb(240, 240, 244));
        }
        ImageBackdrop::Checker => {
            let light = Color32::from_rgb(208, 210, 216);
            let dark = Color32::from_rgb(156, 160, 170);
            painter.rect_filled(rect, CornerRadius::ZERO, light);
            let cell = 8.0_f32;
            let mut y = rect.top();
            let mut row = 0usize;
            while y < rect.bottom() {
                let y_end = (y + cell).min(rect.bottom());
                let mut x = rect.left();
                let mut col = row % 2;
                while x < rect.right() {
                    let x_end = (x + cell).min(rect.right());
                    if col % 2 == 1 {
                        painter.rect_filled(
                            Rect::from_min_max(Pos2::new(x, y), Pos2::new(x_end, y_end)),
                            CornerRadius::ZERO,
                            dark,
                        );
                    }
                    x += cell;
                    col += 1;
                }
                y += cell;
                row += 1;
            }
        }
    }
}
