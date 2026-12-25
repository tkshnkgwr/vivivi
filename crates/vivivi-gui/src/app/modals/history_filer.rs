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
        egui::Window::new("Clipboard History (F6)")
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
                    ui.label(egui::RichText::new("(履歴はありません)").color(pal.fg_dimmed));
                } else {
                    ui.horizontal(|ui| {
                        if crate::app::panels::ui_icons::ui_icon_button(
                            ui,
                            crate::app::panels::ui_icons::UiIcon::Clipboard,
                            "貼り付け (Enter)",
                        )
                        .clicked()
                        {
                            paste_idx = Some(self.core.selected_cb_idx);
                        }
                        ui.label(
                            egui::RichText::new("（ダブルクリックまたは Enter で貼付 / j,k:選択 / F6,q,Esc:閉じる）")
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
        egui::Window::new("Recent & Favorite Files (F7)")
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
                    ui.label(egui::RichText::new("(履歴はありません)").color(pal.fg_dimmed));
                } else {
                    ui.label(
                        egui::RichText::new(
                            "（クリック/Enter:開く / f:お気に入り / d,Del:削除 / F7,q,Esc:閉じる）",
                        )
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
                self.core.status_message =
                    Some("E37: 未保存の変更があります (:w で保存、または :e! で破棄)".to_string());
            } else {
                open = false;
                if let Err(e) = self.core.open_file(target) {
                    self.core.status_message = Some(format!("ファイル読込エラー: {e}"));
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
        egui::Window::new("2-Pane Filer (:filer)")
            .open(&mut open)
            .default_size([680.0, 440.0])
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new(
                        "（Tab:ペイン切替 / Enter,ダブルクリック:開く / Backspace,h:親へ / Space:選択 / c:コピー / d,x,Del:削除 / q,Esc:閉じる）",
                    )
                    .small()
                    .color(pal.fg_dimmed),
                );
                ui.separator();
                if let Some(ref filer) = self.core.filer {
                    ui.columns(2, |cols| {
                        let is_left_active =
                            filer.active == vivivi_modes::filer::ActiveFilerPane::Left;
                        cols[0].label(
                            egui::RichText::new(format!(
                                "{}Left: {}",
                                if is_left_active { "▶ " } else { "" },
                                filer.left.current_dir.display()
                            ))
                            .strong(),
                        );
                        cols[0].separator();
                        let left_sel_id = egui::Id::unique("vivivi_filer_left_last_sel");
                        let left_cur_sel = is_left_active.then_some(filer.left.cursor);
                        let left_prev_sel = ctx.data_mut(|d| {
                            let prev = d.get_temp::<Option<usize>>(left_sel_id).flatten();
                            d.insert_temp(left_sel_id, left_cur_sel);
                            prev
                        });
                        let left_should_scroll = left_cur_sel.is_some() && left_cur_sel != left_prev_sel;

                        egui::ScrollArea::vertical()
                            .id_salt("filer_left")
                            .auto_shrink([false, false])
                            .show(&mut cols[0], |ui| {
                                for (i, entry) in filer.left.entries.iter().enumerate() {
                                    let sel_mark = if entry.is_selected { "[✓] " } else { "" };
                                    let icon = if entry.is_dir {
                                        super::super::panels::ui_icons::UiIcon::Folder
                                    } else {
                                        super::super::panels::ui_icons::UiIcon::FileText
                                    };
                                    let is_cur = is_left_active && i == filer.left.cursor;
                                    let resp = super::super::panels::ui_icons::ui_icon_selectable(
                                        ui,
                                        is_cur,
                                        icon,
                                        &format!("{sel_mark}{}", entry.name),
                                    );
                                    if is_cur && left_should_scroll {
                                        resp.scroll_to_me(None);
                                    }
                                    if resp.double_clicked() {
                                        clicked_pane_idx = Some((
                                            vivivi_modes::filer::ActiveFilerPane::Left,
                                            i,
                                            true,
                                        ));
                                    } else if resp.clicked() {
                                        clicked_pane_idx = Some((
                                            vivivi_modes::filer::ActiveFilerPane::Left,
                                            i,
                                            false,
                                        ));
                                    }
                                }
                            });

                        let is_right_active =
                            filer.active == vivivi_modes::filer::ActiveFilerPane::Right;
                        cols[1].label(
                            egui::RichText::new(format!(
                                "{}Right: {}",
                                if is_right_active { "▶ " } else { "" },
                                filer.right.current_dir.display()
                            ))
                            .strong(),
                        );
                        cols[1].separator();
                        let right_sel_id = egui::Id::unique("vivivi_filer_right_last_sel");
                        let right_cur_sel = is_right_active.then_some(filer.right.cursor);
                        let right_prev_sel = ctx.data_mut(|d| {
                            let prev = d.get_temp::<Option<usize>>(right_sel_id).flatten();
                            d.insert_temp(right_sel_id, right_cur_sel);
                            prev
                        });
                        let right_should_scroll =
                            right_cur_sel.is_some() && right_cur_sel != right_prev_sel;

                        egui::ScrollArea::vertical()
                            .id_salt("filer_right")
                            .auto_shrink([false, false])
                            .show(&mut cols[1], |ui| {
                                for (i, entry) in filer.right.entries.iter().enumerate() {
                                    let sel_mark = if entry.is_selected { "[✓] " } else { "" };
                                    let icon = if entry.is_dir {
                                        super::super::panels::ui_icons::UiIcon::Folder
                                    } else {
                                        super::super::panels::ui_icons::UiIcon::FileText
                                    };
                                    let is_cur = is_right_active && i == filer.right.cursor;
                                    let resp = super::super::panels::ui_icons::ui_icon_selectable(
                                        ui,
                                        is_cur,
                                        icon,
                                        &format!("{sel_mark}{}", entry.name),
                                    );
                                    if is_cur && right_should_scroll {
                                        resp.scroll_to_me(None);
                                    }
                                    if resp.double_clicked() {
                                        clicked_pane_idx = Some((
                                            vivivi_modes::filer::ActiveFilerPane::Right,
                                            i,
                                            true,
                                        ));
                                    } else if resp.clicked() {
                                        clicked_pane_idx = Some((
                                            vivivi_modes::filer::ActiveFilerPane::Right,
                                            i,
                                            false,
                                        ));
                                    }
                                }
                            });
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
