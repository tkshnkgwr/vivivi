//! GUI バイナリモード (Hex Editor) レンダリングモジュール。

use eframe::egui;
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Stroke};

use super::super::ViviviGuiApp;

impl ViviviGuiApp {
    /// GUI バイナリモード (Hex Editor) のレンダリング
    pub fn render_hex_editor(&mut self, ui: &mut egui::Ui, area: Rect) {
        let pal = self.palette();
        let hex_doc = match &self.core.hex_doc {
            Some(doc) => doc,
            None => return,
        };

        let row_height = 20.0_f32;
        let font_id = FontId::monospace(14.0);
        let char_w = ui
            .fonts_mut(|f| {
                let sample_w = f
                    .layout_no_wrap("0000000000".to_owned(), font_id.clone(), Color32::WHITE)
                    .size()
                    .x
                    / 10.0;
                f.glyph_width(&font_id, '0').max(sample_w)
            })
            .max(self.font_size * 0.5);
        let total_rows = vivivi_modes::hex::calculate_row_count(hex_doc.len());

        let cursor_offset = self.core.hex_cursor.offset;
        let cursor_row = cursor_offset / vivivi_modes::hex::BYTES_PER_ROW;
        let cursor_col = cursor_offset % vivivi_modes::hex::BYTES_PER_ROW;
        let is_hex_pane = self.core.hex_cursor.pane == vivivi_modes::hex::HexPane::Hex;

        let visible_rows = (area.height() / row_height).floor().max(1.0) as usize;
        let cursor_changed = self.last_hex_cursor_row != Some(cursor_row);
        if cursor_changed {
            if cursor_row < self.core.hex_scroll {
                self.core.hex_scroll = cursor_row;
            } else if cursor_row >= self.core.hex_scroll + visible_rows {
                self.core.hex_scroll = cursor_row.saturating_sub(visible_rows.saturating_sub(1));
            }
        }

        let mut scroll_area = egui::ScrollArea::vertical()
            .id_salt("vivivi_hex_scroll")
            .auto_shrink([false, false]);
        if cursor_changed {
            scroll_area =
                scroll_area.vertical_scroll_offset(self.core.hex_scroll as f32 * row_height);
        }

        let scroll_out = scroll_area.show_rows(ui, row_height, total_rows, |ui, row_range| {
            let painter = ui.painter();
            let start_y = ui.cursor().top();
            let range_start = row_range.start;

            let addr_x = area.left() + 10.0;
            let hex_x = addr_x + 11.0 * char_w;
            let ascii_x = hex_x + 51.0 * char_w;

            for r in row_range {
                let y = start_y + ((r - range_start) as f32) * row_height;
                let row_data = match vivivi_modes::hex::format_hex_row(hex_doc.data(), r) {
                    Some(row) => row,
                    None => continue,
                };

                let is_cursor_row = r == cursor_row;

                // 1. アドレス列
                let addr_text = format!("{:08X}:", row_data.offset);
                painter.text(
                    Pos2::new(addr_x, y),
                    Align2::LEFT_TOP,
                    addr_text,
                    font_id.clone(),
                    pal.accent_blue,
                );

                // 2. 16進ダンプ列（等幅グリッド座標へ1文字ずつ配置）
                for (i, ch) in row_data.hex_dump.chars().enumerate() {
                    if ch != ' ' {
                        painter.text(
                            Pos2::new(hex_x + (i as f32) * char_w, y),
                            Align2::LEFT_TOP,
                            ch.encode_utf8(&mut [0u8; 4]),
                            font_id.clone(),
                            pal.fg_text,
                        );
                    }
                }

                // 3. ASCII列（等幅グリッド座標へ1文字ずつ配置）
                for (i, ch) in row_data.ascii_dump.chars().enumerate() {
                    if ch != ' ' {
                        painter.text(
                            Pos2::new(ascii_x + (i as f32) * char_w, y),
                            Align2::LEFT_TOP,
                            ch.encode_utf8(&mut [0u8; 4]),
                            font_id.clone(),
                            pal.accent_green,
                        );
                    }
                }

                // カーソルハイライト（Hex・ASCII 双方向連動）
                if is_cursor_row && cursor_col < row_data.byte_count {
                    let hex_char_offset = cursor_col * 3 + if cursor_col >= 8 { 1 } else { 0 };
                    let hex_cursor_rect = Rect::from_min_size(
                        Pos2::new(hex_x + (hex_char_offset as f32) * char_w, y),
                        egui::Vec2::new(2.0 * char_w, row_height),
                    );
                    let ascii_cursor_rect = Rect::from_min_size(
                        Pos2::new(ascii_x + (cursor_col as f32) * char_w, y),
                        egui::Vec2::new(char_w, row_height),
                    );

                    let active_stroke = Stroke::new(1.5_f32, Color32::YELLOW);
                    let passive_stroke =
                        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 0, 110));

                    painter.rect_stroke(
                        hex_cursor_rect,
                        CornerRadius::ZERO,
                        if is_hex_pane {
                            active_stroke
                        } else {
                            passive_stroke
                        },
                        egui::StrokeKind::Inside,
                    );
                    painter.rect_stroke(
                        ascii_cursor_rect,
                        CornerRadius::ZERO,
                        if is_hex_pane {
                            passive_stroke
                        } else {
                            active_stroke
                        },
                        egui::StrokeKind::Inside,
                    );
                }
            }
        });

        if cursor_changed {
            self.last_hex_cursor_row = Some(cursor_row);
        } else {
            let max_scroll = total_rows.saturating_sub(1);
            self.core.hex_scroll = ((scroll_out.state.clamped_offset().y / row_height)
                .round()
                .max(0.0) as usize)
                .min(max_scroll);
        }
    }
}
