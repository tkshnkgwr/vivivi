//! メニューバー ＆ マルチタブバー描画モジュール。

use eframe::egui;
use egui::{Color32, CornerRadius, Event, Frame, Key, Margin, Modifiers, Sense, Stroke, Vec2};

use super::super::ViviviGuiApp;
use super::TOP_MENU_COUNT;

/// トップメニュー定義 `(日本語ラベル, 英語ラベル, アクセスキー)`
const TOP_MENUS: [(&str, &str, Key); TOP_MENU_COUNT] = [
    ("ファイル(F)", "File", Key::F),
    ("編集(E)", "Edit", Key::E),
    ("表示(V)", "View", Key::V),
    ("ウィンドウ(W)", "Window", Key::W),
    ("ツール(T)", "Tools", Key::T),
    ("ヘルプ(H)", "Help", Key::H),
];

impl ViviviGuiApp {
    /// メニュー表示言語が日本語かどうかを返します。
    pub(crate) fn is_menu_japanese(&self) -> bool {
        self.is_ja()
    }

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
                        && let Some(idx) = TOP_MENUS.iter().position(|(_, _, k)| k == key)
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
                        if let Some(idx) = TOP_MENUS.iter().position(|(_, _, k)| k == other) {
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
                let bar_resp = egui::Frame::NONE
                    .inner_margin(egui::Margin::symmetric(6, 4))
                    .show(ui, |ui| {
                        egui::MenuBar::new().ui(ui, |ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            ui.spacing_mut().button_padding = Vec2::new(8.0, 4.0);
                            ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
                            ui.visuals_mut().widgets.hovered.bg_fill = pal.bg_hover;

                            let is_ja = self.is_menu_japanese();
                            for (idx, (ja_label, en_label, _)) in TOP_MENUS.iter().enumerate() {
                                let label = if is_ja { *ja_label } else { *en_label };
                                let is_selected =
                                    self.menu_bar.active && self.menu_bar.selected_top == idx;
                                let mut job = egui::text::LayoutJob::default();
                                let font_id = egui::TextStyle::Button.resolve(ui.style());
                                let text_color = if is_selected {
                                    ui.visuals().strong_text_color()
                                } else {
                                    ui.visuals().text_color()
                                };
                                if is_ja {
                                    job.append(
                                        label,
                                        0.0,
                                        egui::TextFormat::simple(font_id, text_color),
                                    );
                                } else {
                                    let mut chars = label.chars();
                                    if let Some(first) = chars.next() {
                                        let mut fmt =
                                            egui::TextFormat::simple(font_id.clone(), text_color);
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
                                }

                                let mut btn = egui::Button::new(job);
                                if is_selected {
                                    btn = btn
                                        .fill(pal.bg_hover)
                                        .stroke(Stroke::new(1.0_f32, pal.accent_blue));
                                } else {
                                    // 未選択時も同じ幅の透明枠線を維持し、選択時に右隣項目がズレるのを防ぐ
                                    btn = btn
                                        .fill(Color32::TRANSPARENT)
                                        .stroke(Stroke::new(1.0_f32, Color32::TRANSPARENT));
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

                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if super::ui_icons::ui_icon_selectable(
                                        ui,
                                        self.minimap_open,
                                        super::ui_icons::UiIcon::Minimap {
                                            active: self.minimap_open,
                                        },
                                        "",
                                    )
                                    .on_hover_text(
                                        self.tr("ミニマップ表示切替", "Toggle Minimap"),
                                    )
                                    .clicked()
                                    {
                                        self.minimap_open = !self.minimap_open;
                                        self.core.config.appearance.gui.show_minimap =
                                            self.minimap_open;
                                    }

                                    if super::ui_icons::ui_icon_selectable(
                                        ui,
                                        self.sidebar_open,
                                        super::ui_icons::UiIcon::Sidebar {
                                            active: self.sidebar_open,
                                        },
                                        "",
                                    )
                                    .on_hover_text(
                                        self.tr("サイドバー表示切替", "Toggle Sidebar"),
                                    )
                                    .clicked()
                                    {
                                        self.sidebar_open = !self.sidebar_open;
                                    }
                                },
                            );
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
                                self.core.status_message = Some(if self.is_ja() {
                                    format!(
                                        "E37: 未保存の変更があります (タブ {})。先に保存してください",
                                        idx + 1
                                    )
                                } else {
                                    format!(
                                        "E37: Unsaved changes in tab {}. Save first",
                                        idx + 1
                                    )
                                });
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
                        super::ui_icons::ui_icon(
                            ui,
                            super::ui_icons::UiIcon::Lock,
                            13.0,
                            banner_fg,
                        );
                        ui.label(
                            egui::RichText::new(self.tr(
                                "読み込み専用モード (READ-ONLY) — 編集は保護されています（解除: :set noro / 強制保存: :w!）",
                                "READ-ONLY mode — edits are locked (:set noro to unlock / :w! to force save)",
                            ))
                            .color(banner_fg)
                            .strong()
                            .size(12.0),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if super::ui_icons::ui_icon_button_colored(
                                ui,
                                super::ui_icons::UiIcon::Unlock,
                                self.tr("編集を許可", "Allow Editing"),
                                None,
                                Some(banner_fg),
                            )
                            .clicked()
                            {
                                self.core.set_read_only(false);
                                self.core.status_message = Some(
                                    self.tr(
                                        "読み込み専用モードを解除しました（編集可能）",
                                        "Read-only mode disabled (editable)",
                                    )
                                    .to_string(),
                                );
                            }
                        });
                    });
                });
        }

        // 展開中のトップメニュー・ドロップダウンを最前面レイヤーで描画
        self.render_menu_dropdown(ctx, top_menu_rects, top_bar_rect);
    }

    /// 未保存編集中に外部変更が検知された場合の上部確認バナーを描画します。
    pub(crate) fn render_external_change_banner(&mut self, ui: &mut egui::Ui) {
        if !self.core.external_change_pending {
            return;
        }
        let pal = self.palette();
        let banner_bg = pal.accent_yellow;
        let banner_fg = Color32::from_rgb(20, 20, 24);
        egui::Panel::top("external_change_banner")
            .frame(
                Frame::NONE
                    .fill(banner_bg)
                    .inner_margin(Margin::symmetric(10, 4)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    super::ui_icons::ui_icon(
                        ui,
                        super::ui_icons::UiIcon::AlertTriangle,
                        14.0,
                        banner_fg,
                    );
                    ui.label(
                        egui::RichText::new(self.tr(
                            "このファイルは外部で変更されています（未保存の編集があります）",
                            "This file changed on disk (you have unsaved edits)",
                        ))
                        .color(banner_fg)
                        .strong()
                        .size(12.0),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .button(
                                egui::RichText::new(
                                    self.tr("無視して編集を続ける", "Keep Editing"),
                                )
                                .color(banner_fg)
                                .size(11.5),
                            )
                            .clicked()
                        {
                            self.core.dismiss_external_change();
                        }
                        if super::ui_icons::ui_icon_button_colored(
                            ui,
                            super::ui_icons::UiIcon::Sync,
                            self.tr("ディスクから再読込", "Reload from Disk"),
                            None,
                            Some(banner_fg),
                        )
                        .clicked()
                        {
                            match self.core.reload_active_file() {
                                Ok(()) => {
                                    self.syntax_cache.clear();
                                    self.git_panel.invalidate();
                                    self.core.status_message = Some(
                                        self.tr(
                                            "🔄 ディスクの内容で再読込しました",
                                            "Reloaded file from disk",
                                        )
                                        .to_string(),
                                    );
                                }
                                Err(e) => {
                                    self.core.status_message = Some(if self.is_ja() {
                                        format!("再読込エラー: {e}")
                                    } else {
                                        format!("Reload error: {e}")
                                    });
                                }
                            }
                        }
                    });
                });
            });
    }
}
