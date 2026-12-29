//! メニューバーのドロップダウン項目（File / Edit / View / Window / Tools / Help）描画モジュール。

use eframe::egui;
use egui::{Color32, Frame, Margin, Stroke, Vec2};

use super::super::{SidebarTab, ViviviGuiApp};
use super::{MenuRenderCtx, TOP_MENU_COUNT, apply_menu_popup_style};

/// ドロップダウン描画中に発生した遅延アクションを集約する一時構造体。
#[derive(Default)]
struct MenuDropdownActions {
    should_close: bool,
    trigger_open_file: bool,
    trigger_open_folder: bool,
    color_theme_anchor: Option<egui::Pos2>,
}

impl ViviviGuiApp {
    /// File メニュー項目を描画します。
    fn render_file_menu(
        &mut self,
        ui: &mut egui::Ui,
        menu_ctx: &mut MenuRenderCtx,
        is_ja: bool,
        actions: &mut MenuDropdownActions,
    ) {
        let tr = |ja: &'static str, en: &'static str| if is_ja { ja } else { en };
        apply_menu_popup_style(ui, 240.0);
        if menu_ctx.item(ui, tr("新しいタブ", "New Tab"), ":tabnew") {
            self.core.new_tab(None);
            actions.should_close = true;
        }
        if menu_ctx.item(ui, tr("ファイルを開く...", "Open File..."), ":e") {
            actions.trigger_open_file = true;
            actions.should_close = true;
        }
        if menu_ctx.item(ui, tr("フォルダを開く...", "Open Folder..."), "") {
            actions.trigger_open_folder = true;
            actions.should_close = true;
        }
        if menu_ctx.item(ui, tr("上書き保存", "Save"), ":w") {
            self.core.execute_ex("w");
            actions.should_close = true;
        }
        if menu_ctx.item(ui, tr("名前を付けて保存...", "Save As..."), "ctrl-shift-s") {
            self.open_save_as_dialog();
            actions.should_close = true;
        }
        if menu_ctx.item(ui, tr("最近使ったファイル", "Recent Files"), ":recent") {
            self.core.execute_ex("recent");
            actions.should_close = true;
        }
        if menu_ctx.item(ui, tr("2画面ファイラ", "2-Pane Filer"), ":filer") {
            self.core.execute_ex("filer");
            actions.should_close = true;
        }
        ui.separator();
        if menu_ctx.item(ui, tr("印刷プレビュー...", "Print Preview..."), ":preview") {
            self.core.open_print_preview(None);
            actions.should_close = true;
        }
        ui.separator();
        if menu_ctx.item(ui, tr("タブを閉じる", "Close Tab"), ":tabclose") {
            let _ = self.core.close_tab();
            actions.should_close = true;
        }
        if menu_ctx.item(ui, tr("終了", "Quit"), ":q") {
            self.core.execute_ex("q");
            actions.should_close = true;
        }
    }

    /// Edit メニュー項目を描画します。
    fn render_edit_menu(
        &mut self,
        ui: &mut egui::Ui,
        menu_ctx: &mut MenuRenderCtx,
        is_ja: bool,
        actions: &mut MenuDropdownActions,
    ) {
        let tr = |ja: &'static str, en: &'static str| if is_ja { ja } else { en };
        apply_menu_popup_style(ui, 260.0);
        if menu_ctx.item(ui, tr("元に戻す (Undo)", "Undo"), "u") {
            self.core.execute_ex("undo");
            actions.should_close = true;
        }
        if menu_ctx.item(ui, tr("やり直し (Redo)", "Redo"), "ctrl-r") {
            self.core.execute_ex("redo");
            actions.should_close = true;
        }
        ui.separator();
        let mut keisen = self.core.keisen_mode.is_active;
        if menu_ctx.toggle_item(
            ui,
            &mut keisen,
            tr("罫線モード切替", "Toggle Keisen Mode"),
            "f5",
        ) {
            self.core.keisen_mode.toggle();
            actions.should_close = true;
        }
        let mut csv_mode = self.core.is_csv_active
            && self.core.csv_mode.options.delimiter == vivivi_modes::Delimiter::Comma;
        if menu_ctx.toggle_item(
            ui,
            &mut csv_mode,
            tr("CSV モード切替", "Toggle CSV Mode"),
            ":csv",
        ) {
            self.core.execute_ex("csv");
            actions.should_close = true;
        }
        let mut tsv_mode = self.core.is_csv_active
            && self.core.csv_mode.options.delimiter == vivivi_modes::Delimiter::Tab;
        if menu_ctx.toggle_item(
            ui,
            &mut tsv_mode,
            tr("TSV モード切替", "Toggle TSV Mode"),
            ":tsv",
        ) {
            self.core.execute_ex("tsv");
            actions.should_close = true;
        }
        let mut ro_mode = self.core.is_read_only;
        if menu_ctx.toggle_item(
            ui,
            &mut ro_mode,
            tr("読み取り専用モード", "Read-Only Mode"),
            ":set ro",
        ) {
            self.core.set_read_only(ro_mode);
            actions.should_close = true;
        }
        if menu_ctx.item(ui, tr("クリップボード履歴", "Clipboard History"), "f6") {
            self.core.show_clipboard_hist = !self.core.show_clipboard_hist;
            actions.should_close = true;
        }
        ui.separator();
        if menu_ctx.item(ui, tr("設定...", "Preferences..."), "ctrl-,") {
            self.core.sync_runtime_to_config();
            self.settings_dialog.open(&self.core.config);
            actions.should_close = true;
        }
    }

    /// View メニュー項目を描画します。
    fn render_view_menu(
        &mut self,
        ui: &mut egui::Ui,
        menu_ctx: &mut MenuRenderCtx,
        is_ja: bool,
        actions: &mut MenuDropdownActions,
    ) {
        let tr = |ja: &'static str, en: &'static str| if is_ja { ja } else { en };
        apply_menu_popup_style(ui, 270.0);
        if menu_ctx.toggle_item(
            ui,
            &mut self.sidebar_open,
            tr("サイドバー", "Sidebar"),
            "ctrl-e",
        ) {
            actions.should_close = true;
        }
        let mut zen_active = self.zen_mode;
        if menu_ctx.toggle_item(
            ui,
            &mut zen_active,
            tr("Zen モード（集中執筆）", "Zen Mode"),
            "f11",
        ) {
            self.toggle_zen_mode();
            actions.should_close = true;
        }
        let mut outline_open = self.sidebar_open && self.sidebar_tab == SidebarTab::Outline;
        if menu_ctx.toggle_item(ui, &mut outline_open, tr("アウトライン", "Outline"), "f8") {
            self.core.toggle_outline();
            self.sync_sidebar_requests();
            actions.should_close = true;
        }
        if menu_ctx.toggle_item(
            ui,
            &mut self.core.show_visualize_graph,
            tr("プロジェクト構造グラフ", "Visualize Project Graph"),
            ":graph",
        ) {
            actions.should_close = true;
        }
        let mut hex_mode = self.core.is_hex_mode;
        if menu_ctx.toggle_item(
            ui,
            &mut hex_mode,
            tr("バイナリモード (Hex)", "Binary Mode (Hex Editor)"),
            ":hex",
        ) {
            self.core.toggle_hex_mode();
            actions.should_close = true;
        }
        ui.separator();
        if menu_ctx.toggle_item(
            ui,
            &mut self.core.config.appearance.gui.show_minimap,
            tr("ミニマップ", "Minimap"),
            ":minimap",
        ) {
            self.minimap_open = self.core.config.appearance.gui.show_minimap;
            actions.should_close = true;
        }
        if menu_ctx.toggle_item(
            ui,
            &mut self.core.show_line_numbers,
            tr("行番号表示", "Line Numbers"),
            ":set nu",
        ) {
            self.core.config.appearance.line_number = self.core.show_line_numbers;
            actions.should_close = true;
        }
        if menu_ctx.toggle_item(
            ui,
            &mut self.core.show_ruler,
            tr("桁ルーラー表示", "Column Ruler"),
            ":set ru",
        ) {
            self.core.config.appearance.ruler = self.core.show_ruler;
            actions.should_close = true;
        }
        if menu_ctx.item(
            ui,
            tr("Markdown プレビュー", "Markdown Preview"),
            ":mdpreview",
        ) {
            self.core.open_markdown_preview();
            actions.should_close = true;
        }
        if menu_ctx.toggle_item(
            ui,
            &mut self.core.relative_number,
            tr("相対行番号表示", "Relative Line Numbers"),
            ":set rnu",
        ) {
            self.core.config.appearance.relative_number = self.core.relative_number;
            actions.should_close = true;
        }
        if menu_ctx.toggle_item(
            ui,
            &mut self.core.wrap,
            tr("右端で折り返し", "Word Wrap"),
            ":set wrap",
        ) {
            self.core.config.appearance.wrap = self.core.wrap;
            actions.should_close = true;
        }
        if menu_ctx.toggle_item(
            ui,
            &mut self.core.list_chars_config.enabled,
            tr("不可視文字の表示", "Invisible Chars"),
            ":set list",
        ) {
            self.core.config.invisibles.enabled = self.core.list_chars_config.enabled;
            actions.should_close = true;
        }
        if menu_ctx.toggle_item(
            ui,
            &mut self.core.config.appearance.gui.enable_gravity_drop,
            tr("削除文字パーティクル演出", "Delete Particles"),
            "",
        ) {
            self.particles.enabled = self.core.config.appearance.gui.enable_gravity_drop;
            actions.should_close = true;
        }

        ui.separator();
        let idx_theme = menu_ctx.current_idx;
        let clicked_theme = menu_ctx.item(ui, tr("カラーテーマ", "Color Theme"), "▶");
        let theme_rect = ui.min_rect();
        // 直前ウィジェットの右端にサブメニューの基準位置を設定
        let item_rect = egui::Rect::from_min_max(
            egui::pos2(theme_rect.left(), theme_rect.bottom() - 24.0),
            theme_rect.max,
        );
        actions.color_theme_anchor =
            Some(egui::pos2(item_rect.right() + 4.0, item_rect.top() - 4.0));
        if clicked_theme || menu_ctx.hovered_idx == Some(idx_theme) {
            self.menu_bar.color_theme_submenu_open = true;
        } else if menu_ctx.hovered_idx.is_some() {
            self.menu_bar.color_theme_submenu_open = false;
        }
    }

    /// Window メニュー項目を描画します。
    fn render_window_menu(
        &mut self,
        ui: &mut egui::Ui,
        menu_ctx: &mut MenuRenderCtx,
        is_ja: bool,
        actions: &mut MenuDropdownActions,
    ) {
        let tr = |ja: &'static str, en: &'static str| if is_ja { ja } else { en };
        apply_menu_popup_style(ui, 240.0);
        if menu_ctx.item(ui, tr("上下に分割", "Split Horizontal"), ":sp") {
            self.core.execute_ex("sp");
            actions.should_close = true;
        }
        if menu_ctx.item(ui, tr("左右に分割", "Split Vertical"), ":vsp") {
            self.core.execute_ex("vsp");
            actions.should_close = true;
        }
        ui.separator();
        if menu_ctx.item(ui, tr("ウィンドウを閉じる", "Close Window"), ":close") {
            self.core.execute_ex("close");
            actions.should_close = true;
        }
        if menu_ctx.item(ui, tr("他のウィンドウを閉じる", "Only Window"), ":only") {
            self.core.execute_ex("only");
            actions.should_close = true;
        }
    }

    /// Tools メニュー項目を描画します。
    fn render_tools_menu(
        &mut self,
        ui: &mut egui::Ui,
        menu_ctx: &mut MenuRenderCtx,
        is_ja: bool,
        actions: &mut MenuDropdownActions,
    ) {
        let tr = |ja: &'static str, en: &'static str| if is_ja { ja } else { en };
        apply_menu_popup_style(ui, 270.0);
        if menu_ctx.item(ui, tr("Grep 検索...", "Grep Search..."), "ctrl-shift-f") {
            self.open_grep_search();
            actions.should_close = true;
        }
        if menu_ctx.item(
            ui,
            tr("文書比較 (Diff)...", "Compare Documents (Diff)..."),
            ":diff",
        ) {
            self.open_diff_viewer();
            actions.should_close = true;
        }
        ui.separator();
        if menu_ctx.item(ui, tr("LSP 開始", "LSP Start"), ":lsp start") {
            self.core.start_lsp(None);
            actions.should_close = true;
        }
        if menu_ctx.item(ui, tr("LSP 停止", "LSP Stop"), ":lsp stop") {
            self.core.stop_lsp();
            actions.should_close = true;
        }
        if menu_ctx.item(ui, tr("LSP ホバー情報", "LSP Hover"), "K") {
            self.core.request_lsp_hover();
            actions.should_close = true;
        }
        if menu_ctx.item(ui, tr("定義へジャンプ", "Go to Definition"), "gd") {
            self.core.request_lsp_definition();
            actions.should_close = true;
        }
        if menu_ctx.item(ui, tr("LSP 補完候補", "LSP Completion"), ":lsp comp") {
            self.core.request_lsp_completion();
            actions.should_close = true;
        }
        if menu_ctx.toggle_item(
            ui,
            &mut self.core.lsp_show_diagnostics_panel,
            tr("LSP 診断パネル", "LSP Diagnostics"),
            ":lsp diag",
        ) {
            actions.should_close = true;
        }
        ui.separator();
        if menu_ctx.item(ui, tr("選択範囲を拡大", "Expand Selection"), "alt-up") {
            self.core.expand_smart_selection();
            actions.should_close = true;
        }
        if menu_ctx.item(ui, tr("選択範囲を縮小", "Shrink Selection"), "alt-down") {
            self.core.shrink_smart_selection();
            actions.should_close = true;
        }
        if menu_ctx.item(
            ui,
            tr("構文木 (AST) を表示", "View Syntax Tree (AST)"),
            ":ast",
        ) {
            self.core.execute_ex("ast");
            actions.should_close = true;
        }
        ui.separator();
        if menu_ctx.item(ui, tr("外部コマンド実行...", "External Command..."), ":cmd") {
            self.core.open_cmd_exec_dialog();
            actions.should_close = true;
        }
        if menu_ctx.item(
            ui,
            tr("末尾の空白を削除", "Trim Trailing Whitespace"),
            ":trim",
        ) {
            self.core.execute_ex("trim");
            actions.should_close = true;
        }
    }

    /// Help メニュー項目を描画します。
    fn render_help_menu(
        &mut self,
        ui: &mut egui::Ui,
        menu_ctx: &mut MenuRenderCtx,
        is_ja: bool,
        pal: &crate::theme::GuiPalette,
        actions: &mut MenuDropdownActions,
    ) {
        let tr = |ja: &'static str, en: &'static str| if is_ja { ja } else { en };
        apply_menu_popup_style(ui, 260.0);
        if menu_ctx.item(ui, tr("Vi チートシート", "Vi Cheatsheet"), ":help") {
            self.core.execute_ex("help");
            actions.should_close = true;
        }
        if menu_ctx.item(ui, tr("ワンポイント Tips...", "OnePointTips..."), ":tips") {
            self.core.open_tips_dialog();
            actions.should_close = true;
        }
        ui.separator();
        if menu_ctx.item(
            ui,
            tr("アップデートの確認...", "Check for Updates..."),
            ":checkupdate",
        ) {
            self.core.status_message =
                Some(tr("🔄 アップデートを確認中...", "Checking for updates...").to_string());
            self.core.check_for_updates(true);
            actions.should_close = true;
        }
        if let moult_update::UpdateStatus::ReadyToApply { ref release, .. } =
            self.core.update_status()
            && menu_ctx.item(
                ui,
                &if is_ja {
                    format!("再起動して更新 (v{})", release.version)
                } else {
                    format!("Restart to Update (v{})", release.version)
                },
                ":restart",
            )
        {
            if let Err(e) = self.core.apply_update_and_restart() {
                self.core.status_message = Some(e);
            }
            actions.should_close = true;
        }
        ui.separator();
        ui.label(
            egui::RichText::new("vivivi - Vi-like Editor in Rust")
                .color(pal.fg_dimmed)
                .size(11.5),
        );
    }

    /// `View -> Color Theme` サブメニューを描画し、表示領域の矩形を返します。
    fn render_color_theme_submenu(
        &mut self,
        ctx: &egui::Context,
        sub_pos: egui::Pos2,
        pal: &crate::theme::GuiPalette,
        actions: &mut MenuDropdownActions,
    ) -> egui::Rect {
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
                            let is_active =
                                Self::theme_name_matches(&self.active_theme.meta.name, &theme_name);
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
                                actions.should_close = true;
                            }
                        }
                    });
            });
        sub_resp.response.rect
    }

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
        let is_ja = self.is_menu_japanese();
        let trigger = self.menu_bar.trigger_selected_item;
        self.menu_bar.trigger_selected_item = false;

        let mut menu_ctx = MenuRenderCtx::new(self.menu_bar.selected_item, trigger, pal.bg_hover);
        let mut actions = MenuDropdownActions::default();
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
                        0 => self.render_file_menu(ui, &mut menu_ctx, is_ja, &mut actions),
                        1 => self.render_edit_menu(ui, &mut menu_ctx, is_ja, &mut actions),
                        2 => self.render_view_menu(ui, &mut menu_ctx, is_ja, &mut actions),
                        3 => self.render_window_menu(ui, &mut menu_ctx, is_ja, &mut actions),
                        4 => self.render_tools_menu(ui, &mut menu_ctx, is_ja, &mut actions),
                        _ => self.render_help_menu(ui, &mut menu_ctx, is_ja, &pal, &mut actions),
                    });
            });

        self.menu_bar.last_item_count = menu_ctx.current_idx;
        if let Some(hov) = menu_ctx.hovered_idx {
            self.menu_bar.selected_item = hov;
        }

        let submenu_rect = if selected_top == 2
            && self.menu_bar.color_theme_submenu_open
            && let Some(sub_pos) = actions.color_theme_anchor
        {
            Some(self.render_color_theme_submenu(ctx, sub_pos, &pal, &mut actions))
        } else {
            None
        };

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

        if actions.should_close || clicked_outside {
            self.menu_bar.close();
        }

        // OS ネイティブのファイル/フォルダ選択ダイアログはポップアップ閉鎖後に起動
        if actions.trigger_open_file {
            self.trigger_open_file_dialog();
        } else if actions.trigger_open_folder {
            self.trigger_open_folder_dialog();
        }
    }
}
