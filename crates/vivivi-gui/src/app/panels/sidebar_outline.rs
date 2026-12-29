//! サイドバーの Outline（シンボルツリー）タブ描画モジュール。

use eframe::egui;

use super::super::ViviviGuiApp;
use super::sidebar::{SidebarTreeRowSpec, render_sidebar_tree_row};

impl ViviviGuiApp {
    /// サイドバーの Outline（シンボルツリー）タブを描画します。
    pub(super) fn render_outline_tab(&mut self, ui: &mut egui::Ui, pal: &crate::theme::GuiPalette) {
        self.core.sync_outline_if_dirty();
        ui.label(
            egui::RichText::new("SYMBOLS / OUTLINE")
                .color(pal.fg_dimmed)
                .size(11.0),
        );
        ui.add_space(4.0);

        if self.core.outline_items.is_empty() {
            ui.label(
                egui::RichText::new(self.tr("(シンボルなし)", "(No symbols detected)"))
                    .color(pal.fg_dimmed),
            );
        } else {
            let cursor_line = self.core.cursor.pos.line;
            let active_outline_idx = if self.core.outline_focus {
                Some(self.core.selected_outline_idx)
            } else {
                self.core
                    .outline_items
                    .iter()
                    .rposition(|item| item.line_idx <= cursor_line)
            };
            let outline_sel_id = egui::Id::unique("vivivi_outline_last_sel");
            let outline_cur_sel = self
                .core
                .outline_focus
                .then_some(self.core.selected_outline_idx);
            let outline_prev_sel = ui.ctx().data_mut(|d| {
                let prev = d.get_temp::<Option<usize>>(outline_sel_id).flatten();
                d.insert_temp(outline_sel_id, outline_cur_sel);
                prev
            });
            let should_scroll_outline =
                outline_cur_sel.is_some() && outline_cur_sel != outline_prev_sel;
            let mut jump_line = None;
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for (idx, item) in self.core.outline_items.iter().enumerate() {
                    let depth = item.level.saturating_sub(1);
                    let (icon, icon_color) = match item.kind {
                        vivivi_modes::outline::OutlineKind::Heading(_) => ("#", pal.accent_blue),
                        vivivi_modes::outline::OutlineKind::Function => ("fn", pal.accent_purple),
                        vivivi_modes::outline::OutlineKind::Struct => ("S", pal.accent_yellow),
                        vivivi_modes::outline::OutlineKind::Enum => ("E", pal.accent_yellow),
                        vivivi_modes::outline::OutlineKind::Class => ("C", pal.accent_yellow),
                        vivivi_modes::outline::OutlineKind::Impl => ("I", pal.accent_cyan),
                        vivivi_modes::outline::OutlineKind::Trait => ("T", pal.accent_cyan),
                        vivivi_modes::outline::OutlineKind::Module => ("m", pal.accent_green),
                        vivivi_modes::outline::OutlineKind::Section => ("§", pal.fg_dimmed),
                    };
                    let symbol_label = format!("L{}: {}", item.line_idx + 1, item.title);
                    let row_resp = render_sidebar_tree_row(
                        ui,
                        pal,
                        SidebarTreeRowSpec {
                            depth,
                            expanded: None,
                            reserve_chevron_space: false,
                            icon,
                            ui_icon: None,
                            file_icon: None,
                            label: &symbol_label,
                            text_color: pal.fg_text,
                            icon_color,
                            is_active: active_outline_idx == Some(idx),
                            badge: None,
                        },
                    );
                    if active_outline_idx == Some(idx) && should_scroll_outline {
                        row_resp.scroll_to_me(None);
                    }
                    if row_resp.clicked() {
                        jump_line = Some(item.line_idx);
                    }
                }
            });
            if let Some(line) = jump_line {
                self.core.outline_focus = false;
                self.core.cursor.pos.line = line;
                self.core.cursor.pos.col = 0;
                self.core.clamp_cursor();
                // 画面中央付近にジャンプ行が配置されるようスクロールを同期
                self.core.scroll.0 = line.saturating_sub(12);
            }
        }
    }
}
