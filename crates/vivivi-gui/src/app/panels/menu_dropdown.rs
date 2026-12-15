//! メニューバーのドロップダウン項目（File / Edit / View / Window / Tools / Help）描画モジュール。

use eframe::egui;
use egui::{Color32, Frame, Margin, Stroke, Vec2};

use super::super::{SidebarTab, ViviviGuiApp};
use super::{MenuRenderCtx, TOP_MENU_COUNT, apply_menu_popup_style};

impl ViviviGuiApp {
    /// 選択中トップメニューのドロップダウンを描画し、キーボード／マウス操作を処理します。
    pub(super) fn render_menu_dropdown(
        &mut self,
        ctx: &egui::Context,
        top_menu_rects: [Option<egui::Rect>; TOP_MENU_COUNT],
        top_bar_rect: Option<egui::Rect>,
    ) {
        if !self.menu_bar.active || !self.menu_bar.dropdown_open {
            self.menu_bar.trigger_selected_item = false;
            return;
        }

        let selected_top = self.menu_bar.selected_top.min(TOP_MENU_COUNT - 1);
        let anchor_pos = top_menu_rects[selected_top]
            .map(|r| egui::pos2(r.left(), r.bottom() + 2.0))
            .unwrap_or_else(|| egui::pos2(4.0, 26.0));

        let pal = self.palette();
        let trigger = self.menu_bar.trigger_selected_item;
        self.menu_bar.trigger_selected_item = false;

        let mut menu_ctx = MenuRenderCtx::new(self.menu_bar.selected_item, trigger, pal.bg_hover);
        let mut should_close = false;
        let mut trigger_open_file = false;
        let mut trigger_open_folder = false;
        let mut color_theme_anchor: Option<egui::Pos2> = None;
        if selected_top != 2 {
            self.menu_bar.color_theme_submenu_open = false;
        }

        let popup_resp = egui::Area::new(egui::Id::unique("top_menu_dropdown_popup"))
            .order(egui::Order::Foreground)
            .fixed_pos(anchor_pos)
            .show(ctx, |ui| {
                Frame::popup(ui.style())
                    .fill(pal.bg_panel)
                    .stroke(Stroke::new(1.0_f32, pal.border))
                    .shadow(egui::epaint::Shadow::NONE)
                    .inner_margin(Margin::same(4))
                    .show(ui, |ui| match selected_top {
                        0 => {
                            // File
                            apply_menu_popup_style(ui, 220.0);
                            if menu_ctx.item(ui, "New Tab", ":tabnew") {
                                self.core.new_tab(None);
                                should_close = true;
                            }
                            if menu_ctx.item(ui, "Open File...", ":e") {
                                trigger_open_file = true;
                                should_close = true;
                            }
                            if menu_ctx.item(ui, "Open Folder...", "") {
                                trigger_open_folder = true;
                                should_close = true;
                            }
                            if menu_ctx.item(ui, "Save", ":w") {
                                self.core.execute_ex("w");
                                should_close = true;
                            }
                            if menu_ctx.item(ui, "Save As...", "ctrl-shift-s") {
                                self.open_save_as_dialog();
                                should_close = true;
                            }
                            if menu_ctx.item(ui, "Recent Files", ":recent") {
                                self.core.execute_ex("recent");
                                should_close = true;
                            }
                            if menu_ctx.item(ui, "2-Pane Filer", ":filer") {
                                self.core.execute_ex("filer");
                                should_close = true;
                            }
                            ui.separator();
                            if menu_ctx.item(ui, "Print Preview...", ":preview") {
                                self.core.open_print_preview(None);
                                should_close = true;
                            }
                            ui.separator();
                            if menu_ctx.item(ui, "Close Tab", ":tabclose") {
                                let _ = self.core.close_tab();
                                should_close = true;
                            }
                            if menu_ctx.item(ui, "Quit", ":q") {
                                self.core.execute_ex("q");
                                should_close = true;
                            }
                        }
                        1 => {
                            // Edit
                            apply_menu_popup_style(ui, 240.0);
                            if menu_ctx.item(ui, "Undo", "u") {
                                self.core.execute_ex("undo");
                                should_close = true;
                            }
                            if menu_ctx.item(ui, "Redo", "ctrl-r") {
                                self.core.execute_ex("redo");
                                should_close = true;
                            }
                            ui.separator();
                            let mut keisen = self.core.keisen_mode.is_active;
                            if menu_ctx.toggle_item(ui, &mut keisen, "Toggle Keisen Mode", "f5") {
                                self.core.keisen_mode.toggle();
                                should_close = true;
                            }
                            let mut csv_mode = self.core.is_csv_active;
                            if menu_ctx.toggle_item(ui, &mut csv_mode, "Toggle CSV Mode", ":csv") {
                                self.core.execute_ex("csv");
                                should_close = true;
                            }
                            let mut ro_mode = self.core.is_read_only;
                            if menu_ctx.toggle_item(ui, &mut ro_mode, "Read-Only Mode", ":set ro") {
                                self.core.set_read_only(ro_mode);
                                should_close = true;
                            }
                            if menu_ctx.item(ui, "Clipboard History", "f6") {
                                self.core.show_clipboard_hist = !self.core.show_clipboard_hist;
                                should_close = true;
                            }
                            ui.separator();
                            if menu_ctx.item(ui, "Preferences...", "ctrl-,") {
                                self.core.sync_runtime_to_config();
                                self.settings_dialog.open(&self.core.config);
                                should_close = true;
                            }
                        }
                        2 => {
                            // View
                            apply_menu_popup_style(ui, 250.0);
                            if menu_ctx.toggle_item(ui, &mut self.sidebar_open, "Sidebar", "ctrl-e")
                            {
                                should_close = true;
                            }
                            let mut outline_open =
                                self.sidebar_open && self.sidebar_tab == SidebarTab::Outline;
                            if menu_ctx.toggle_item(ui, &mut outline_open, "Outline", "f8") {
                                self.core.toggle_outline();
                                self.sync_sidebar_requests();
                                should_close = true;
                            }
                            if menu_ctx.toggle_item(
                                ui,
                                &mut self.core.show_visualize_graph,
                                "Visualize Project Graph",
                                ":graph",
                            ) {
                                should_close = true;
                            }
                            let mut hex_mode = self.core.is_hex_mode;
                            if menu_ctx.toggle_item(
                                ui,
                                &mut hex_mode,
                                "Binary Mode (Hex Editor)",
                                ":hex",
                            ) {
                                self.core.toggle_hex_mode();
                                should_close = true;
                            }
                            ui.separator();
                            if menu_ctx.toggle_item(
                                ui,
                                &mut self.core.config.appearance.gui.show_minimap,
                                "Minimap",
                                ":minimap",
                            ) {
                                self.minimap_open = self.core.config.appearance.gui.show_minimap;
                                should_close = true;
                            }
                            if menu_ctx.toggle_item(
                                ui,
                                &mut self.core.show_line_numbers,
                                "Line Numbers",
                                ":set nu",
                            ) {
                                self.core.config.appearance.line_number =
                                    self.core.show_line_numbers;
                                should_close = true;
                            }
                            if menu_ctx.toggle_item(
                                ui,
                                &mut self.core.show_ruler,
                                "Column Ruler",
                                ":set ru",
                            ) {
                                self.core.config.appearance.ruler = self.core.show_ruler;
                                should_close = true;
                            }
                            if menu_ctx.item(ui, "Markdown Preview", ":mdpreview") {
                                self.core.open_markdown_preview();
                                should_close = true;
                            }
                            if menu_ctx.toggle_item(
                                ui,
                                &mut self.core.relative_number,
                                "Relative Line Numbers",
                                ":set rnu",
                            ) {
                                self.core.config.appearance.relative_number =
                                    self.core.relative_number;
                                should_close = true;
                            }
                            if menu_ctx.toggle_item(
                                ui,
                                &mut self.core.wrap,
                                "Word Wrap",
                                ":set wrap",
                            ) {
                                self.core.config.appearance.wrap = self.core.wrap;
                                should_close = true;
                            }
                            if menu_ctx.toggle_item(
                                ui,
                                &mut self.core.list_chars_config.enabled,
                                "Invisible Chars",
                                ":set list",
                            ) {
                                self.core.config.invisibles.enabled =
                                    self.core.list_chars_config.enabled;
                                should_close = true;
                            }
                            if menu_ctx.toggle_item(
                                ui,
                                &mut self.core.config.appearance.gui.enable_gravity_drop,
                                "Delete Particles",
                                "",
                            ) {
                                self.particles.enabled =
                                    self.core.config.appearance.gui.enable_gravity_drop;
                                should_close = true;
                            }

                            ui.separator();
                            let idx_theme = menu_ctx.current_idx;
                            let clicked_theme = menu_ctx.item(ui, "Color Theme", "▶");
                            let theme_rect = ui.min_rect();
                            // 直前ウィジェットの右端にサブメニューの基準位置を設定
                            let item_rect = egui::Rect::from_min_max(
                                egui::pos2(theme_rect.left(), theme_rect.bottom() - 24.0),
                                theme_rect.max,
                            );
                            color_theme_anchor =
                                Some(egui::pos2(item_rect.right() + 4.0, item_rect.top() - 4.0));
                            if clicked_theme || menu_ctx.hovered_idx == Some(idx_theme) {
                                self.menu_bar.color_theme_submenu_open = true;
                            } else if menu_ctx.hovered_idx.is_some() {
                                self.menu_bar.color_theme_submenu_open = false;
                            }
                        }
                        3 => {
                            // Window
                            apply_menu_popup_style(ui, 220.0);
                            if menu_ctx.item(ui, "Split Horizontal", ":sp") {
                                self.core.execute_ex("sp");
                                should_close = true;
                            }
                            if menu_ctx.item(ui, "Split Vertical", ":vsp") {
                                self.core.execute_ex("vsp");
                                should_close = true;
                            }
                            ui.separator();
                            if menu_ctx.item(ui, "Close Window", ":close") {
                                self.core.execute_ex("close");
                                should_close = true;
                            }
                            if menu_ctx.item(ui, "Only Window", ":only") {
                                self.core.execute_ex("only");
                                should_close = true;
                            }
                        }
                        4 => {
                            // Tools
                            apply_menu_popup_style(ui, 260.0);
                            if menu_ctx.item(ui, "LSP Start", ":lsp start") {
                                self.core.start_lsp(None);
                                should_close = true;
                            }
                            if menu_ctx.item(ui, "LSP Stop", ":lsp stop") {
                                self.core.stop_lsp();
                                should_close = true;
                            }
                            if menu_ctx.item(ui, "LSP Hover", "K") {
                                self.core.request_lsp_hover();
                                should_close = true;
                            }
                            if menu_ctx.item(ui, "Go to Definition", "gd") {
                                self.core.request_lsp_definition();
                                should_close = true;
                            }
                            if menu_ctx.item(ui, "LSP Completion", ":lsp comp") {
                                self.core.request_lsp_completion();
                                should_close = true;
                            }
                            if menu_ctx.toggle_item(
                                ui,
                                &mut self.core.lsp_show_diagnostics_panel,
                                "LSP Diagnostics",
                                ":lsp diag",
                            ) {
                                should_close = true;
                            }
                            ui.separator();
                            if menu_ctx.item(ui, "Expand Selection", "alt-up") {
                                self.core.expand_smart_selection();
                                should_close = true;
                            }
                            if menu_ctx.item(ui, "Shrink Selection", "alt-down") {
                                self.core.shrink_smart_selection();
                                should_close = true;
                            }
                            if menu_ctx.item(ui, "View Syntax Tree (AST)", ":ast") {
                                self.core.execute_ex("ast");
                                should_close = true;
                            }
                            ui.separator();
                            if menu_ctx.item(ui, "External Command...", ":cmd") {
                                self.core.open_cmd_exec_dialog();
                                should_close = true;
                            }
                            if menu_ctx.item(ui, "Trim Trailing Whitespace", ":trim") {
                                self.core.execute_ex("trim");
                                should_close = true;
                            }
                        }
                        _ => {
                            // Help
                            apply_menu_popup_style(ui, 240.0);
                            if menu_ctx.item(ui, "Vi Cheatsheet", ":help") {
                                self.core.execute_ex("help");
                                should_close = true;
                            }
                            if menu_ctx.item(ui, "OnePointTips...", ":tips") {
                                self.core.open_tips_dialog();
                                should_close = true;
                            }
                            ui.separator();
                            if menu_ctx.item(ui, "Check for Updates...", ":checkupdate") {
                                self.core.status_message =
                                    Some("🔄 アップデートを確認中...".to_string());
                                self.core.check_for_updates(true);
                                should_close = true;
                            }
                            if let moult_update::UpdateStatus::ReadyToApply { ref release, .. } =
                                self.core.update_status()
                                && menu_ctx.item(
                                    ui,
                                    &format!("Restart to Update (v{})", release.version),
                                    ":restart",
                                )
                            {
                                if let Err(e) = self.core.apply_update_and_restart() {
                                    self.core.status_message = Some(e);
                                }
                                should_close = true;
                            }
                            ui.separator();
                            ui.label(
                                egui::RichText::new("vivivi - Vi-like Editor in Rust")
                                    .color(pal.fg_dimmed)
                                    .size(11.5),
                            );
                        }
                    });
            });

        self.menu_bar.last_item_count = menu_ctx.current_idx;
        if let Some(hov) = menu_ctx.hovered_idx {
            self.menu_bar.selected_item = hov;
        }

        // `View -> Color Theme` サブメニューを親メニューの右横に描画
        let mut submenu_rect: Option<egui::Rect> = None;
        if selected_top == 2
            && self.menu_bar.color_theme_submenu_open
            && let Some(sub_pos) = color_theme_anchor
        {
            let sub_resp = egui::Area::new(egui::Id::unique("top_menu_color_theme_submenu"))
                .order(egui::Order::Foreground)
                .fixed_pos(sub_pos)
                .show(ctx, |ui| {
                    Frame::popup(ui.style())
                        .fill(pal.bg_panel)
                        .stroke(Stroke::new(1.0_f32, pal.border))
                        .shadow(egui::epaint::Shadow::NONE)
                        .inner_margin(Margin::same(4))
                        .show(ui, |ui| {
                            apply_menu_popup_style(ui, 180.0);
                            let available = vivivi_app::theme::Theme::list_available_themes();
                            for theme_name in available {
                                let is_active = Self::theme_name_matches(
                                    &self.active_theme.meta.name,
                                    &theme_name,
                                );
                                let prefix = if is_active { "✓ " } else { "  " };
                                let btn = egui::Button::new(format!("{prefix}{theme_name}"))
                                    .min_size(Vec2::new(ui.available_width(), 0.0))
                                    .stroke(Stroke::NONE)
                                    .fill(if is_active {
                                        pal.bg_hover
                                    } else {
                                        Color32::TRANSPARENT
                                    });
                                if ui.add(btn).clicked() {
                                    self.active_theme =
                                        vivivi_app::theme::Theme::load_by_name(&theme_name);
                                    crate::theme::apply_theme(ctx, &self.active_theme);
                                    self.core.config.appearance.theme = theme_name;
                                    self.syntax_cache.clear();
                                    should_close = true;
                                }
                            }
                        });
                });
            submenu_rect = Some(sub_resp.response.rect);
        }

        // ポップアップおよびトップメニューバーの外側をクリックしたら閉じる
        // ※ `ctx.input` のクロージャ内で `ctx.memory` を呼ぶと RwLock デッドロックになるため事前に取得する
        let any_egui_popup_open = egui::Popup::is_any_open(ctx);
        let clicked_outside = ctx.input(|i| {
            if i.pointer.any_pressed()
                && let Some(pos) = i.pointer.interact_pos()
            {
                let in_popup = popup_resp.response.rect.contains(pos);
                let in_submenu = submenu_rect.is_some_and(|r| r.contains(pos));
                let in_top_bar = top_bar_rect.is_some_and(|r| r.contains(pos));
                !in_popup && !in_submenu && !in_top_bar && !any_egui_popup_open
            } else {
                false
            }
        });

        if should_close || clicked_outside {
            self.menu_bar.close();
        }

        // OS ネイティブのファイル/フォルダ選択ダイアログはポップアップ閉鎖後に起動
        if trigger_open_file {
            self.trigger_open_file_dialog();
        } else if trigger_open_folder {
            self.trigger_open_folder_dialog();
        }
    }
}
