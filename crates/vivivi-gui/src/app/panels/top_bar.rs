//! メニューバー ＆ マルチタブバー描画モジュール。

use eframe::egui;
use egui::{Color32, CornerRadius, Event, Frame, Key, Margin, Modifiers, Sense, Stroke, Vec2};

use super::super::{SidebarTab, ViviviGuiApp};
use super::{MenuRenderCtx, TOP_MENU_COUNT, apply_menu_popup_style};

/// トップメニュー定義 `(表示ラベル, アクセスキー)`
const TOP_MENUS: [(&str, Key); TOP_MENU_COUNT] = [
    ("File", Key::F),
    ("Edit", Key::E),
    ("View", Key::V),
    ("Window", Key::W),
    ("Tools", Key::T),
    ("Help", Key::H),
];

impl ViviviGuiApp {
    /// メニューバーが現在キーボード操作（フォーカス）状態かどうかを返します。
    pub fn is_menu_bar_active(&self) -> bool {
        self.menu_bar.active
    }

    /// メニューバーのドロップダウンが現在展開中かどうかを返します。
    pub fn is_menu_dropdown_open(&self) -> bool {
        self.menu_bar.dropdown_open
    }

    /// 現在選択中のトップメニューインデックス (`0..6`) を返します。
    pub fn menu_bar_selected_top(&self) -> usize {
        self.menu_bar.selected_top
    }

    /// `Alt` キー単押しによるメニューバーのフォーカス起動／解除および、
    /// メニューバー操作中のキーボードナビゲーションを処理します。
    ///
    /// メニューバーがキー入力を消費した場合は `true` を返します。
    pub(crate) fn handle_menu_bar_keyboard_input(
        &mut self,
        events: &[Event],
        current_modifiers: Modifiers,
    ) -> bool {
        if self.is_any_modal_open() {
            self.menu_bar.alt_was_down = current_modifiers.alt;
            self.menu_bar.alt_used_with_other_key = false;
            if self.menu_bar.active {
                self.menu_bar.close();
            }
            return false;
        }

        // 1. Alt キーの押下・解放トラッキング（単押しでメニューバーへフォーカス）
        let alt_now =
            current_modifiers.alt && !current_modifiers.ctrl && !current_modifiers.command;
        if alt_now && !self.menu_bar.alt_was_down {
            self.menu_bar.alt_was_down = true;
            self.menu_bar.alt_used_with_other_key = false;
        }

        // Alt 押下中のアクセスキー (Alt+F/E/V/W/T/H) または他ショートカットの検知
        if alt_now {
            for ev in events {
                if let Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } = ev
                {
                    self.menu_bar.alt_used_with_other_key = true;
                    if modifiers.alt
                        && !modifiers.ctrl
                        && !modifiers.shift
                        && !modifiers.command
                        && let Some(idx) = TOP_MENUS.iter().position(|(_, k)| k == key)
                    {
                        self.menu_bar.active = true;
                        self.menu_bar.selected_top = idx;
                        self.menu_bar.dropdown_open = true;
                        self.menu_bar.selected_item = 0;
                        self.menu_bar.trigger_selected_item = false;
                        return true;
                    }
                }
            }
        }

        // Alt キーが離された瞬間：他キーとの同時押しがなければメニューバーをトグル
        if !current_modifiers.alt && self.menu_bar.alt_was_down {
            self.menu_bar.alt_was_down = false;
            if !self.menu_bar.alt_used_with_other_key {
                if self.menu_bar.active {
                    self.menu_bar.close();
                } else {
                    self.menu_bar.active = true;
                    self.menu_bar.selected_top = 0;
                    self.menu_bar.dropdown_open = false;
                    self.menu_bar.selected_item = 0;
                    self.menu_bar.trigger_selected_item = false;
                }
                return true;
            }
            self.menu_bar.alt_used_with_other_key = false;
        }

        if !self.menu_bar.active {
            return false;
        }

        // 2. メニューバーアクティブ時のキーボード操作
        for ev in events {
            if let Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = ev
            {
                if modifiers.ctrl || modifiers.command {
                    continue;
                }
                match key {
                    Key::Escape => {
                        if self.menu_bar.dropdown_open {
                            self.menu_bar.dropdown_open = false;
                            self.menu_bar.selected_item = 0;
                        } else {
                            self.menu_bar.close();
                        }
                    }
                    Key::ArrowRight | Key::L => {
                        self.menu_bar.selected_top =
                            (self.menu_bar.selected_top + 1) % TOP_MENU_COUNT;
                        self.menu_bar.selected_item = 0;
                    }
                    Key::ArrowLeft | Key::H => {
                        self.menu_bar.selected_top =
                            (self.menu_bar.selected_top + TOP_MENU_COUNT - 1) % TOP_MENU_COUNT;
                        self.menu_bar.selected_item = 0;
                    }
                    Key::ArrowDown | Key::J => {
                        if !self.menu_bar.dropdown_open {
                            self.menu_bar.dropdown_open = true;
                            self.menu_bar.selected_item = 0;
                        } else if self.menu_bar.last_item_count > 0 {
                            self.menu_bar.selected_item =
                                (self.menu_bar.selected_item + 1) % self.menu_bar.last_item_count;
                        }
                    }
                    Key::ArrowUp | Key::K => {
                        if self.menu_bar.dropdown_open && self.menu_bar.last_item_count > 0 {
                            self.menu_bar.selected_item =
                                (self.menu_bar.selected_item + self.menu_bar.last_item_count - 1)
                                    % self.menu_bar.last_item_count;
                        }
                    }
                    Key::Enter | Key::Space => {
                        if !self.menu_bar.dropdown_open {
                            self.menu_bar.dropdown_open = true;
                            self.menu_bar.selected_item = 0;
                        } else {
                            self.menu_bar.trigger_selected_item = true;
                        }
                    }
                    other if !self.menu_bar.dropdown_open => {
                        if let Some(idx) = TOP_MENUS.iter().position(|(_, k)| k == other) {
                            self.menu_bar.selected_top = idx;
                            self.menu_bar.dropdown_open = true;
                            self.menu_bar.selected_item = 0;
                        }
                    }
                    _ => {}
                }
            }
        }

        // メニューバーがアクティブな間はエディタ本体へキー入力を流さない
        true
    }

    /// 1. メニューバー ＆ マルチタブバーの描画
    pub fn render_top_panel(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let ctx = &ctx;
        self.core.sync_active_tab_state();
        let pal = self.palette();
        let mut top_menu_rects: [Option<egui::Rect>; TOP_MENU_COUNT] = [None; TOP_MENU_COUNT];
        let mut top_bar_rect: Option<egui::Rect> = None;

        egui::Panel::top("top_panel")
            .frame(Frame::NONE.fill(pal.bg_panel))
            .show(ui, |ui| {
                let bar_resp = egui::MenuBar::new().ui(ui, |ui| {
                    ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
                    ui.visuals_mut().widgets.hovered.bg_fill = pal.bg_hover;

                    for (idx, (label, _)) in TOP_MENUS.iter().enumerate() {
                        let is_selected = self.menu_bar.active && self.menu_bar.selected_top == idx;
                        let mut job = egui::text::LayoutJob::default();
                        let font_id = egui::TextStyle::Button.resolve(ui.style());
                        let text_color = if is_selected {
                            ui.visuals().strong_text_color()
                        } else {
                            ui.visuals().text_color()
                        };
                        let mut chars = label.chars();
                        if let Some(first) = chars.next() {
                            let mut fmt = egui::TextFormat::simple(font_id.clone(), text_color);
                            if self.menu_bar.active {
                                fmt.underline = Stroke::new(1.0_f32, text_color);
                            }
                            job.append(&first.to_string(), 0.0, fmt);
                            let rest: String = chars.collect();
                            if !rest.is_empty() {
                                job.append(
                                    &rest,
                                    0.0,
                                    egui::TextFormat::simple(font_id, text_color),
                                );
                            }
                        }

                        let mut btn = egui::Button::new(job);
                        if is_selected {
                            btn = btn
                                .fill(pal.bg_hover)
                                .stroke(Stroke::new(1.0_f32, pal.accent_blue));
                        } else {
                            btn = btn.fill(Color32::TRANSPARENT).stroke(Stroke::NONE);
                        }

                        let resp = ui.add(btn);
                        top_menu_rects[idx] = Some(resp.rect);

                        if resp.clicked() {
                            if self.menu_bar.active
                                && self.menu_bar.dropdown_open
                                && self.menu_bar.selected_top == idx
                            {
                                self.menu_bar.close();
                            } else {
                                self.menu_bar.active = true;
                                self.menu_bar.selected_top = idx;
                                self.menu_bar.dropdown_open = true;
                                self.menu_bar.selected_item = 0;
                                self.menu_bar.trigger_selected_item = false;
                            }
                        } else if resp.hovered()
                            && self.menu_bar.dropdown_open
                            && self.menu_bar.selected_top != idx
                        {
                            self.menu_bar.selected_top = idx;
                            self.menu_bar.selected_item = 0;
                        }
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let minimap_label = if self.minimap_open {
                            "🗺 Minimap"
                        } else {
                            "🗺 (Off)"
                        };
                        if ui
                            .selectable_label(self.minimap_open, minimap_label)
                            .clicked()
                        {
                            self.minimap_open = !self.minimap_open;
                            self.core.config.appearance.gui.show_minimap = self.minimap_open;
                        }

                        let sidebar_label = if self.sidebar_open {
                            "📁 Sidebar"
                        } else {
                            "📁 (Off)"
                        };
                        if ui
                            .selectable_label(self.sidebar_open, sidebar_label)
                            .clicked()
                        {
                            self.sidebar_open = !self.sidebar_open;
                        }
                    });
                });
                top_bar_rect = Some(bar_resp.response.rect);

                ui.separator();

                // 下段: マルチタブバー
                ui.horizontal(|ui| {
                    ui.style_mut().interaction.selectable_labels = false;
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);

                    let active_idx = self.core.active_tab;
                    let tab_count = self.core.tabs.len();
                    let mut tab_to_close = None;
                    let mut tab_to_switch = None;

                    for (idx, tab) in self.core.tabs.iter().enumerate() {
                        let is_active = idx == active_idx;

                        let file_name = tab
                            .file_path
                            .as_ref()
                            .and_then(|p| p.file_name())
                            .and_then(|n| n.to_str())
                            .unwrap_or("[No Name]");

                        let icon_theme = self.core.config.appearance.gui.icon_theme;
                        let file_icon = tab
                            .file_path
                            .as_deref()
                            .map(super::file_icon_for_path)
                            .unwrap_or("📄");
                        let file_icon_kind = tab
                            .file_path
                            .as_deref()
                            .map(|p| super::icon_renderer::classify_file_icon(p, false, false))
                            .unwrap_or(super::icon_renderer::FileIconKind::Default);
                        let dirty_badge = if tab.buffer.is_modified() { " •" } else { "" };
                        let tab_label = if icon_theme == vivivi_app::config::IconTheme::Emoji {
                            format!("{} {}{}", file_icon, file_name, dirty_badge)
                        } else {
                            format!("{}{}", file_name, dirty_badge)
                        };

                        let bg_color = if is_active {
                            pal.bg_editor
                        } else {
                            pal.bg_panel
                        };

                        let git_status = tab
                            .file_path
                            .as_deref()
                            .and_then(|p| self.core.git_status_for_path(p));
                        let text_color = match git_status {
                            Some(vivivi_modes::GitFileStatus::Modified) => pal.accent_yellow,
                            Some(
                                vivivi_modes::GitFileStatus::Untracked
                                | vivivi_modes::GitFileStatus::Added,
                            ) => pal.accent_green,
                            Some(
                                vivivi_modes::GitFileStatus::Deleted
                                | vivivi_modes::GitFileStatus::Conflicted,
                            ) => pal.accent_red,
                            Some(vivivi_modes::GitFileStatus::Renamed) => pal.accent_cyan,
                            Some(vivivi_modes::GitFileStatus::Ignored) => pal.fg_dimmed,
                            None => {
                                if is_active {
                                    pal.fg_text
                                } else {
                                    pal.fg_dimmed
                                }
                            }
                        };

                        Frame::NONE
                            .fill(bg_color)
                            .corner_radius(CornerRadius {
                                nw: 2,
                                ne: 2,
                                sw: 0,
                                se: 0,
                            })
                            .inner_margin(Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    if icon_theme != vivivi_app::config::IconTheme::Emoji {
                                        let (icon_rect, icon_resp) = ui
                                            .allocate_exact_size(Vec2::splat(14.0), Sense::click());
                                        super::icon_renderer::paint_file_icon(
                                            ui.painter(),
                                            icon_rect,
                                            file_icon_kind,
                                            icon_theme,
                                            &pal,
                                            Some(file_icon),
                                        );
                                        if icon_resp
                                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                                            .clicked()
                                        {
                                            tab_to_switch = Some(idx);
                                        }
                                    }
                                    let btn = ui
                                        .add(
                                            egui::Label::new(
                                                egui::RichText::new(tab_label)
                                                    .color(text_color)
                                                    .strong(),
                                            )
                                            .selectable(false)
                                            .sense(Sense::click()),
                                        )
                                        .on_hover_cursor(egui::CursorIcon::PointingHand);

                                    if btn.clicked() {
                                        tab_to_switch = Some(idx);
                                    }

                                    if tab_count > 1 {
                                        let close_btn = ui
                                            .add(
                                                egui::Label::new(
                                                    egui::RichText::new("×")
                                                        .color(pal.fg_dimmed)
                                                        .size(12.0),
                                                )
                                                .selectable(false)
                                                .sense(Sense::click()),
                                            )
                                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                                        if close_btn.clicked() {
                                            tab_to_close = Some(idx);
                                        }
                                    }
                                });
                            });
                    }

                    let add_tab_btn = ui.add(
                        egui::Button::new(egui::RichText::new(" + ").color(pal.fg_dimmed))
                            .frame(false),
                    );
                    if add_tab_btn.clicked() {
                        self.core.new_tab(None);
                    }

                    if let Some(idx) = tab_to_switch {
                        self.core.switch_tab_1based(idx + 1);
                    }
                    if let Some(idx) = tab_to_close {
                        if idx == self.core.active_tab {
                            let _ = self.core.close_tab();
                        } else if tab_count > 1 && idx < self.core.tabs.len() {
                            if self.core.tabs[idx].buffer.is_modified() {
                                self.core.status_message = Some(format!(
                                    "E37: 未保存の変更があります (タブ {})。先に保存してください",
                                    idx + 1
                                ));
                            } else {
                                self.core.tabs.remove(idx);
                                if self.core.active_tab > idx {
                                    self.core.active_tab -= 1;
                                }
                                self.core.sync_active_tab_state();
                            }
                        }
                    }
                });
            });

        // 読み込み専用モード時はタブバー直下に一目で分かる READ-ONLY 警告バナーを表示
        if self.core.is_read_only {
            let banner_bg = if pal.is_dark {
                Color32::from_rgb(115, 34, 42)
            } else {
                Color32::from_rgb(255, 232, 232)
            };
            let banner_fg = if pal.is_dark {
                Color32::from_rgb(255, 238, 238)
            } else {
                Color32::from_rgb(155, 24, 32)
            };
            egui::Panel::top("readonly_banner")
                .exact_size(24.0)
                .frame(
                    Frame::NONE
                        .fill(banner_bg)
                        .stroke(egui::Stroke::new(1.0_f32, pal.accent_red))
                        .inner_margin(egui::Margin::symmetric(10, 2)),
                )
                .show(ui, |ui| {
                    ui.horizontal_centered(|ui| {
                        ui.label(
                            egui::RichText::new(
                                "🔒 読み込み専用モード (READ-ONLY) — 編集は保護されています（解除: :set noro / 強制保存: :w!）",
                            )
                            .color(banner_fg)
                            .strong()
                            .size(12.0),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(
                                        egui::RichText::new("🔓 編集を許可")
                                            .color(banner_fg)
                                            .size(11.0),
                                    )
                                    .frame(true),
                                )
                                .clicked()
                            {
                                self.core.set_read_only(false);
                                self.core.status_message = Some(
                                    "読み込み専用モードを解除しました（編集可能）".to_string(),
                                );
                            }
                        });
                    });
                });
        }

        // 展開中のトップメニュー・ドロップダウンを最前面レイヤーで描画
        self.render_menu_dropdown(ctx, top_menu_rects, top_bar_rect);
    }

    /// 選択中トップメニューのドロップダウンを描画し、キーボード／マウス操作を処理します。
    fn render_menu_dropdown(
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
