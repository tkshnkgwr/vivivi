//! クリップボード履歴 (F6)・最近使ったファイル/お気に入り (F7)・2ペインファイラー (:filer) モーダル描画モジュール。

use eframe::egui;
use std::path::PathBuf;

use super::super::ViviviGuiApp;
use crate::theme::GuiPalette;

impl ViviviGuiApp {
    /// 5.3 クリップボード履歴 (F6) モーダルを描画します。
    pub(super) fn render_clipboard_history_modal(&mut self, ctx: &egui::Context, pal: &GuiPalette) {
        if !self.core.show_clipboard_hist {
            return;
        }
        let mut open = self.core.show_clipboard_hist;
        let mut paste_idx: Option<usize> = None;
        let is_ja = self.is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        egui::Window::new(tr("クリップボード履歴 (F6)", "Clipboard History (F6)"))
            .open(&mut open)
            .default_size([480.0, 320.0])
            .show(ctx, |ui| {
                let items: Vec<String> = self
                    .core
                    .vi
                    .registers()
                    .history()
                    .items()
                    .iter()
                    .map(|rc| rc.content.preview_text(60))
                    .collect();
                if items.is_empty() {
                    ui.label(
                        egui::RichText::new(tr("(履歴はありません)", "(No history)"))
                            .color(pal.fg_dimmed),
                    );
                } else {
                    ui.horizontal(|ui| {
                        if crate::app::panels::ui_icons::ui_icon_button(
                            ui,
                            crate::app::panels::ui_icons::UiIcon::Clipboard,
                            tr("貼り付け (Enter)", "Paste (Enter)"),
                        )
                        .clicked()
                        {
                            paste_idx = Some(self.core.selected_cb_idx);
                        }
                        ui.label(
                            egui::RichText::new(tr(
                                "（ダブルクリックまたは Enter で貼付 / j,k:選択 / F6,q,Esc:閉じる）",
                                "(Double-click or Enter to paste / j,k:select / F6,q,Esc:close)",
                            ))
                            .small()
                            .color(pal.fg_dimmed),
                        );
                    });
                    ui.separator();
                    let sel_state_id = egui::Id::unique("vivivi_cb_hist_last_sel");
                    let cur_sel = Some(self.core.selected_cb_idx);
                    let prev_sel = ctx.data_mut(|d| {
                        let prev = d.get_temp::<Option<usize>>(sel_state_id).flatten();
                        d.insert_temp(sel_state_id, cur_sel);
                        prev
                    });
                    let should_scroll = cur_sel != prev_sel;

                    egui::ScrollArea::vertical()
                        .id_salt("vivivi_cb_hist_scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for (idx, preview) in items.iter().enumerate() {
                                let is_sel = idx == self.core.selected_cb_idx;
                                let resp = ui.selectable_label(
                                    is_sel,
                                    format!("{}: {}", idx + 1, preview),
                                );
                                if is_sel && should_scroll {
                                    resp.scroll_to_me(None);
                                }
                                if resp.double_clicked() {
                                    self.core.selected_cb_idx = idx;
                                    paste_idx = Some(idx);
                                } else if resp.clicked() {
                                    self.core.selected_cb_idx = idx;
                                }
                            }
                        });
                }
            });
        if let Some(idx) = paste_idx {
            self.core.paste_clipboard_item(idx);
            open = false;
        }
        self.core.show_clipboard_hist = open;
    }

    /// 5.4 最近使ったファイル ＆ お気に入り (:recent / F7) モーダルを描画します。
    pub(super) fn render_recent_files_modal(&mut self, ctx: &egui::Context, pal: &GuiPalette) {
        if !self.core.show_recent_modal {
            return;
        }
        let mut open = self.core.show_recent_modal;
        let mut file_to_open: Option<PathBuf> = None;
        let is_ja = self.is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        egui::Window::new(tr(
            "最近使ったファイル・お気に入り (F7)",
            "Recent & Favorite Files (F7)",
        ))
        .open(&mut open)
        .default_size([520.0, 360.0])
        .show(ctx, |ui| {
            let mut all_entries = Vec::new();
            for fav in &self.core.recent_manager.favorite_files {
                all_entries.push((true, fav.clone()));
            }
            for rec in &self.core.recent_manager.recent_files {
                if !self.core.recent_manager.favorite_files.contains(rec) {
                    all_entries.push((false, rec.clone()));
                }
            }

            if all_entries.is_empty() {
                ui.label(
                    egui::RichText::new(tr("(履歴はありません)", "(No history)"))
                        .color(pal.fg_dimmed),
                );
            } else {
                ui.label(
                    egui::RichText::new(tr(
                        "（クリック/Enter:開く / f:お気に入り / d,Del:削除 / F7,q,Esc:閉じる）",
                        "(Click/Enter:open / f:favorite / d,Del:remove / F7,q,Esc:close)",
                    ))
                    .small()
                    .color(pal.fg_dimmed),
                );
                ui.separator();
                let sel_state_id = egui::Id::unique("vivivi_recent_last_sel");
                let cur_sel = Some(self.core.selected_recent_idx);
                let prev_sel = ctx.data_mut(|d| {
                    let prev = d.get_temp::<Option<usize>>(sel_state_id).flatten();
                    d.insert_temp(sel_state_id, cur_sel);
                    prev
                });
                let should_scroll = cur_sel != prev_sel;

                egui::ScrollArea::vertical()
                    .id_salt("vivivi_recent_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for (idx, (is_fav, path)) in all_entries.iter().enumerate() {
                            let icon = if *is_fav {
                                super::super::panels::ui_icons::UiIcon::Star
                            } else {
                                super::super::panels::ui_icons::UiIcon::FileText
                            };
                            let label = path.display().to_string();
                            let is_sel = idx == self.core.selected_recent_idx;
                            let resp = super::super::panels::ui_icons::ui_icon_selectable(
                                ui, is_sel, icon, &label,
                            );
                            if is_sel && should_scroll {
                                resp.scroll_to_me(None);
                            }
                            if resp.clicked() {
                                self.core.selected_recent_idx = idx;
                                file_to_open = Some(path.clone());
                            }
                        }
                    });
            }
        });
        if let Some(target) = file_to_open {
            if self.core.buffer.is_modified() {
                self.core.status_message = Some(
                    self.tr(
                        "E37: 未保存の変更があります (:w で保存、または :e! で破棄)",
                        "E37: Unsaved changes (:w to save or :e! to discard)",
                    )
                    .to_string(),
                );
            } else {
                open = false;
                if let Err(e) = self.core.open_file(target) {
                    self.core.status_message = Some(if self.is_ja() {
                        format!("ファイル読込エラー: {e}")
                    } else {
                        format!("Failed to open file: {e}")
                    });
                }
            }
        }
        self.core.show_recent_modal = open;
    }

    /// 5.5 2ペイン・ファイラー (:filer) モーダルを描画します。
    pub(super) fn render_filer_modal(&mut self, ctx: &egui::Context, pal: &GuiPalette) {
        if !self.core.show_filer {
            return;
        }
        let mut open = self.core.show_filer;
        let mut clicked_pane_idx: Option<(vivivi_modes::filer::ActiveFilerPane, usize, bool)> =
            None;
        let is_ja = self.is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        egui::Window::new(tr("2ペイン・ファイラー (:filer)", "2-Pane Filer (:filer)"))
            .id(egui::Id::unique("vivivi_filer_modal"))
            .open(&mut open)
            .default_size([680.0, 440.0])
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new(tr(
                        "（Tab:ペイン切替 / Enter,ダブルクリック:開く / Backspace,h:親へ / Space:選択 / c:コピー / d,x,Del:削除 / q,Esc:閉じる）",
                        "(Tab:switch / Enter,Dbl-click:open / Backspace,h:parent / Space:select / c:copy / d,x,Del:delete / q,Esc:close)",
                    ))
                    .small()
                    .color(pal.fg_dimmed),
                );
                ui.separator();
                if let Some(ref filer) = self.core.filer {
                    let is_left_active =
                        filer.active == vivivi_modes::filer::ActiveFilerPane::Left;
                    let is_right_active = !is_left_active;
                    let frame_margin = 6.0_f32;
                    let frame_stroke_pad = 4.0_f32; // アクティブ枠線 1.5px * 2 + 余裕 1px
                    let frame_pad = frame_margin * 2.0 + frame_stroke_pad;
                    let item_spacing_x = ui.spacing().item_spacing.x;
                    // ui.horizontal 内の ui.separator() と左右の item_spacing.x、
                    // および各 Frame の inner_margin + stroke を正確に差し引き、ウィンドウの自動膨張を防ぐ
                    let sep_width = item_spacing_x.max(6.0);
                    let total_gap = item_spacing_x * 2.0 + sep_width;
                    let inner_w =
                        ((ui.available_width() - total_gap) * 0.5 - frame_pad).max(120.0);
                    let inner_h = (ui.available_height() - frame_pad).max(160.0);

                    ui.horizontal(|ui| {
                        let render_pane =
                            |ui: &mut egui::Ui,
                             pane: &vivivi_modes::filer::FilerPane,
                             pane_kind: vivivi_modes::filer::ActiveFilerPane,
                             is_active: bool,
                             label: &str,
                             salt: &str,
                             sel_temp_id: &str,
                             clicked_out: &mut Option<(
                                vivivi_modes::filer::ActiveFilerPane,
                                usize,
                                bool,
                            )>| {
                                let frame_fill = if is_active {
                                    pal.bg_editor
                                } else {
                                    pal.bg_panel
                                };
                                let frame_stroke = if is_active {
                                    egui::Stroke::new(1.5, pal.accent_blue)
                                } else {
                                    egui::Stroke::new(1.0, pal.border)
                                };
                                egui::Frame::new()
                                    .fill(frame_fill)
                                    .stroke(frame_stroke)
                                    .corner_radius(egui::CornerRadius::same(4))
                                    .inner_margin(egui::Margin::same(frame_margin as i8))
                                    .show(ui, |ui| {
                                        ui.set_min_size(egui::vec2(inner_w, inner_h));
                                        ui.set_max_size(egui::vec2(inner_w, inner_h));
                                        ui.vertical(|ui| {
                                            let header_color = if is_active {
                                                pal.accent_blue
                                            } else {
                                                pal.fg_dimmed
                                            };
                                            let header_text = format!(
                                                "{}{label}: {}",
                                                if is_active { "▶ " } else { "" },
                                                pane.current_dir.display()
                                            );
                                            ui.add(
                                                egui::Label::new(
                                                    egui::RichText::new(header_text)
                                                        .strong()
                                                        .color(header_color),
                                                )
                                                .truncate(),
                                            );
                                            ui.separator();

                                            let sel_id = egui::Id::unique(sel_temp_id);
                                            let cur_sel = is_active.then_some(pane.cursor);
                                            let prev_sel = ctx.data_mut(|d| {
                                                let prev =
                                                    d.get_temp::<Option<usize>>(sel_id).flatten();
                                                d.insert_temp(sel_id, cur_sel);
                                                prev
                                            });
                                            let should_scroll =
                                                cur_sel.is_some() && cur_sel != prev_sel;

                                            let scroll_h = ui.available_height().max(80.0);
                                            egui::ScrollArea::vertical()
                                                .id_salt(salt)
                                                .max_width(inner_w)
                                                .max_height(scroll_h)
                                                .auto_shrink([false, false])
                                                .show(ui, |ui| {
                                                    for (i, entry) in
                                                        pane.entries.iter().enumerate()
                                                    {
                                                        let sel_mark = if entry.is_selected {
                                                            "[✓] "
                                                        } else {
                                                            ""
                                                        };
                                                        let icon = if entry.is_dir {
                                                            super::super::panels::ui_icons::UiIcon::Folder
                                                        } else {
                                                            super::super::panels::ui_icons::UiIcon::FileText
                                                        };
                                                        let is_cur = is_active && i == pane.cursor;
                                                        let resp =
                                                            super::super::panels::ui_icons::ui_icon_selectable(
                                                                ui,
                                                                is_cur,
                                                                icon,
                                                                &format!("{sel_mark}{}", entry.name),
                                                            );
                                                        if is_cur && should_scroll {
                                                            resp.scroll_to_me(None);
                                                        }
                                                        if resp.double_clicked() {
                                                            *clicked_out =
                                                                Some((pane_kind, i, true));
                                                        } else if resp.clicked() {
                                                            *clicked_out =
                                                                Some((pane_kind, i, false));
                                                        }
                                                    }
                                                });
                                        });
                                    });
                            };

                        render_pane(
                            ui,
                            &filer.left,
                            vivivi_modes::filer::ActiveFilerPane::Left,
                            is_left_active,
                            tr("左", "Left"),
                            "filer_left",
                            "vivivi_filer_left_last_sel",
                            &mut clicked_pane_idx,
                        );
                        ui.separator();
                        render_pane(
                            ui,
                            &filer.right,
                            vivivi_modes::filer::ActiveFilerPane::Right,
                            is_right_active,
                            tr("右", "Right"),
                            "filer_right",
                            "vivivi_filer_right_last_sel",
                            &mut clicked_pane_idx,
                        );
                    });
                }
            });

        // 削除確認ダイアログ表示 (d / Delete / x 押下時)
        if self.core.filer_confirm_delete {
            let mut do_delete = false;
            let mut do_cancel = false;
            egui::Window::new("ファイル削除の確認")
                .id(egui::Id::unique("vivivi_filer_confirm_delete_modal"))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.label("選択中（またはカーソル位置）のファイル・フォルダを削除しますか？");
                    ui.label(
                        egui::RichText::new(
                            "※この操作は取り消せません（y / Enter: 削除、n / Esc: キャンセル）",
                        )
                        .small()
                        .color(pal.accent_red),
                    );
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if crate::app::panels::ui_icons::ui_icon_button_colored(
                            ui,
                            crate::app::panels::ui_icons::UiIcon::Trash,
                            "削除する (y)",
                            None,
                            Some(pal.accent_red),
                        )
                        .clicked()
                        {
                            do_delete = true;
                        }
                        if crate::app::panels::ui_icons::ui_icon_button(
                            ui,
                            crate::app::panels::ui_icons::UiIcon::Close,
                            "キャンセル (n)",
                        )
                        .clicked()
                        {
                            do_cancel = true;
                        }
                    });
                });
            if do_delete {
                self.core.filer_confirm_delete = false;
                if let Some(ref mut filer) = self.core.filer {
                    match filer.delete_selected() {
                        Ok(0) => {
                            self.core.status_message = Some(
                                "削除対象がありません（親ディレクトリ「..」は削除できません）"
                                    .to_string(),
                            );
                        }
                        Ok(cnt) => {
                            self.core.status_message =
                                Some(format!("{cnt} 件のファイルを削除しました"));
                        }
                        Err(e) => {
                            self.core.status_message = Some(format!("削除失敗: {e}"));
                        }
                    }
                }
            } else if do_cancel {
                self.core.filer_confirm_delete = false;
                self.core.status_message = Some("削除をキャンセルしました".to_string());
            }
        }

        if let Some((pane, idx, should_enter)) = clicked_pane_idx {
            let mut file_to_open: Option<PathBuf> = None;
            if let Some(ref mut filer) = self.core.filer {
                filer.active = pane;
                filer.active_pane_mut().cursor = idx;
                if should_enter {
                    match filer.active_pane_mut().enter() {
                        Ok(Some(path)) => file_to_open = Some(path),
                        Ok(None) => {}
                        Err(e) => {
                            self.core.status_message = Some(format!("ファイラーエラー: {e}"));
                        }
                    }
                }
            }
            if let Some(path) = file_to_open {
                if self.core.buffer.is_modified() {
                    self.core.status_message = Some(
                        "E37: 未保存の変更があります (:w で保存、または :e! で破棄)".to_string(),
                    );
                } else {
                    self.core.close_filer();
                    open = false;
                    if let Err(e) = self.core.open_file(path) {
                        self.core.status_message = Some(format!("ファイル読込エラー: {e}"));
                    }
                }
            }
        }
        if !open {
            self.core.close_filer();
        }
    }
}
