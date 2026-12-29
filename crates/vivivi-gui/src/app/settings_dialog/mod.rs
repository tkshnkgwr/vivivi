//! GUI 設定パネル（Preferences Dialog: 左右2ペイン・モーダルダイアログ）モジュール。
//!
//! ViVi 3/4 の多機能プロパティシートを踏襲・洗練させ、6大カテゴリの設定項目を
//! リアルタイムプレビューおよび TOML 永続化可能なモーダルウィンドウとして提供します。

mod tabs_advanced;
mod tabs_basic;

use eframe::egui;
use vivivi_app::config::AppConfig;
use vivivi_app::theme::Theme;

use super::ViviviGuiApp;

/// 設定ダイアログの 6 大カテゴリ定義
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsCategory {
    /// 1. 一般 (General: 文字コード、改行、クリップボード、スワップ、更新)
    General,
    /// 2. 表示・外観 (Appearance: カラーテーマ、行番号、折り返し、フォント、ミニマップ)
    Appearance,
    /// 3. 不可視文字・空白 (Invisibles: 全角スペース、タブ、改行記号)
    Invisibles,
    /// 4. 入力・編集 (Editing: タブ幅、展開、自動インデント、検索オプション)
    Editing,
    /// 5. 独自ツール (Tools: 重力落下アニメーション、省電力制御、Migemo、マクロ)
    Tools,
    /// 6. キーマップ (Keymap: 主要キーバインド確認リファレンス)
    Keymap,
}

impl SettingsCategory {
    /// 全カテゴリ一覧
    pub fn all() -> &'static [SettingsCategory] {
        &[
            SettingsCategory::General,
            SettingsCategory::Appearance,
            SettingsCategory::Invisibles,
            SettingsCategory::Editing,
            SettingsCategory::Tools,
            SettingsCategory::Keymap,
        ]
    }

    /// 日本語表示ラベル（後方互換・`display_name_for(true)` のエイリアス）
    pub fn display_name(&self) -> &'static str {
        self.display_name_for(true)
    }

    /// 言語フラグに応じたカテゴリ表示ラベルを返します（日英単体表示）。
    pub fn display_name_for(&self, is_ja: bool) -> &'static str {
        match (is_ja, self) {
            (true, SettingsCategory::General) => "1. 一般",
            (true, SettingsCategory::Appearance) => "2. 表示・外観",
            (true, SettingsCategory::Invisibles) => "3. 不可視文字",
            (true, SettingsCategory::Editing) => "4. 入力・編集",
            (true, SettingsCategory::Tools) => "5. 独自ツール",
            (true, SettingsCategory::Keymap) => "6. キーマップ",
            (false, SettingsCategory::General) => "1. General",
            (false, SettingsCategory::Appearance) => "2. Appearance",
            (false, SettingsCategory::Invisibles) => "3. Invisibles",
            (false, SettingsCategory::Editing) => "4. Editing",
            (false, SettingsCategory::Tools) => "5. Tools",
            (false, SettingsCategory::Keymap) => "6. Keymap",
        }
    }

    /// 旧絵文字アイコン（公開 API 互換維持）
    pub fn icon(&self) -> &'static str {
        match self {
            SettingsCategory::General => "⚙",
            SettingsCategory::Appearance => "🎨",
            SettingsCategory::Invisibles => "👁",
            SettingsCategory::Editing => "✏",
            SettingsCategory::Tools => "⚒",
            SettingsCategory::Keymap => "⌨",
        }
    }

    /// 単色線画アイコン種別
    pub(crate) fn ui_icon(&self) -> super::panels::ui_icons::UiIcon {
        use super::panels::ui_icons::UiIcon;
        match self {
            SettingsCategory::General => UiIcon::Gear,
            SettingsCategory::Appearance => UiIcon::Sliders,
            SettingsCategory::Invisibles => UiIcon::Eye,
            SettingsCategory::Editing => UiIcon::Pencil,
            SettingsCategory::Tools => UiIcon::Wrench,
            SettingsCategory::Keymap => UiIcon::Keyboard,
        }
    }

    /// このカテゴリ配下のサブカテゴリ一覧を返します（分割不要なカテゴリは 1 件のみ）。
    pub fn sub_categories(&self) -> &'static [SettingsSubCategory] {
        match self {
            SettingsCategory::General => &[
                SettingsSubCategory::GeneralBasic,
                SettingsSubCategory::GeneralUpdateAndOs,
            ],
            SettingsCategory::Appearance => &[
                SettingsSubCategory::AppearanceTheme,
                SettingsSubCategory::AppearanceGui,
            ],
            SettingsCategory::Invisibles => &[SettingsSubCategory::InvisiblesMain],
            SettingsCategory::Editing => &[SettingsSubCategory::EditingMain],
            SettingsCategory::Tools => &[
                SettingsSubCategory::ToolsGeneral,
                SettingsSubCategory::ToolsMigemo,
                SettingsSubCategory::ToolsAssist,
            ],
            SettingsCategory::Keymap => &[
                SettingsSubCategory::KeymapBasic,
                SettingsSubCategory::KeymapTools,
            ],
        }
    }

    /// このカテゴリの既定（先頭）サブカテゴリを返します。
    pub fn default_sub_category(&self) -> SettingsSubCategory {
        self.sub_categories()[0]
    }
}

/// 設定ダイアログ右ペインのサブカテゴリ（固定サイズ内でスクロールせずに一望できるよう分割）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSubCategory {
    /// 1-1. 一般: 基本・エンコーディング
    GeneralBasic,
    /// 1-2. 一般: 更新・OS連携
    GeneralUpdateAndOs,
    /// 2-1. 表示・外観: テーマ・表示オプション
    AppearanceTheme,
    /// 2-2. 表示・外観: GUI・フォント・アイコン
    AppearanceGui,
    /// 3. 不可視文字（単一ページ）
    InvisiblesMain,
    /// 4. 入力・編集（単一ページ）
    EditingMain,
    /// 5-1. 独自ツール: 演出・省電力・Grep
    ToolsGeneral,
    /// 5-2. 独自ツール: ローマ字検索 (Migemo)
    ToolsMigemo,
    /// 5-3. 独自ツール: 入力支援・マクロ
    ToolsAssist,
    /// 6-1. キーマップ: プリセット・基本操作
    KeymapBasic,
    /// 6-2. キーマップ: 検索・ツール・入力支援
    KeymapTools,
}

impl SettingsSubCategory {
    /// 所属する親カテゴリを返します。
    pub fn parent(&self) -> SettingsCategory {
        match self {
            Self::GeneralBasic | Self::GeneralUpdateAndOs => SettingsCategory::General,
            Self::AppearanceTheme | Self::AppearanceGui => SettingsCategory::Appearance,
            Self::InvisiblesMain => SettingsCategory::Invisibles,
            Self::EditingMain => SettingsCategory::Editing,
            Self::ToolsGeneral | Self::ToolsMigemo | Self::ToolsAssist => SettingsCategory::Tools,
            Self::KeymapBasic | Self::KeymapTools => SettingsCategory::Keymap,
        }
    }

    /// 左ペインのインデント項目に表示する日本語ラベルを返します（後方互換）。
    pub fn display_name(&self) -> &'static str {
        self.display_name_for(true)
    }

    /// 言語フラグに応じたサブカテゴリ表示ラベルを返します。
    pub fn display_name_for(&self, is_ja: bool) -> &'static str {
        match (is_ja, self) {
            (true, Self::GeneralBasic) => "基本・エンコーディング",
            (true, Self::GeneralUpdateAndOs) => "更新・OS連携",
            (true, Self::AppearanceTheme) => "テーマ・表示オプション",
            (true, Self::AppearanceGui) => "GUI・フォント・アイコン",
            (true, Self::InvisiblesMain) => "不可視文字・空白",
            (true, Self::EditingMain) => "入力・編集・検索",
            (true, Self::ToolsGeneral) => "演出・省電力・Grep",
            (true, Self::ToolsMigemo) => "ローマ字検索 (Migemo)",
            (true, Self::ToolsAssist) => "入力支援・マクロ",
            (true, Self::KeymapBasic) => "プリセット・基本操作",
            (true, Self::KeymapTools) => "検索・ツール・入力支援",
            (false, Self::GeneralBasic) => "Basic & Encoding",
            (false, Self::GeneralUpdateAndOs) => "Updates & OS",
            (false, Self::AppearanceTheme) => "Theme & Display",
            (false, Self::AppearanceGui) => "GUI, Font & Icons",
            (false, Self::InvisiblesMain) => "Invisibles & Spaces",
            (false, Self::EditingMain) => "Editing & Search",
            (false, Self::ToolsGeneral) => "Effects, Power & Grep",
            (false, Self::ToolsMigemo) => "Migemo Search",
            (false, Self::ToolsAssist) => "Input Assist & Macros",
            (false, Self::KeymapBasic) => "Presets & Basics",
            (false, Self::KeymapTools) => "Search, Tools & Assist",
        }
    }
}

/// 設定ダイアログの状態管理
#[derive(Debug, Clone)]
pub struct SettingsDialogState {
    /// ダイアログが開いているかどうか
    pub is_open: bool,
    /// 現在選択中のカテゴリ
    pub active_category: SettingsCategory,
    /// 現在選択中のサブカテゴリ
    pub active_sub_category: SettingsSubCategory,
    /// 直近フレームで右ペインの中身高さがビューポート高さを超過したかどうか（検証・診断用）
    pub last_right_pane_overflow: bool,
    /// 検索フィルタ文字列
    pub search_query: String,
    /// ダイアログ内で編集中の一時ドラフト設定
    pub draft_config: AppConfig,
    /// ダイアログを開いた時点のバックアップ設定（キャンセル復元用）
    pub backup_config: AppConfig,
    /// 不可視文字記号編集用バッファ (char / String)
    pub space_char_buf: String,
    pub eol_char_buf: String,
    /// Grep 検索除外パターン編集用バッファ（カンマ区切り）
    pub grep_exclude_buf: String,
    /// Windows エクスプローラー連携のドラフト状態
    pub shell_integration_draft: crate::shell_integration::ShellIntegrationState,
    /// ダイアログを開いた時点の OS 側エクスプローラー連携状態
    pub shell_integration_initial: crate::shell_integration::ShellIntegrationState,
    /// 選択中カラーテーマのプレビュー表示キャッシュ `(テーマ名, Theme)`
    pub(crate) theme_preview_cache: Option<(String, vivivi_app::theme::Theme)>,
    /// プルダウン用の利用可能カラーテーマ一覧キャッシュ `(識別名, Theme)`
    pub(crate) available_themes_cache: Vec<(String, vivivi_app::theme::Theme)>,
}

impl SettingsDialogState {
    /// 初期状態を生成します。
    pub fn new(current_config: &AppConfig) -> Self {
        let shell_state = crate::shell_integration::ShellIntegrationState::default();
        Self {
            is_open: false,
            active_category: SettingsCategory::General,
            active_sub_category: SettingsSubCategory::GeneralBasic,
            last_right_pane_overflow: false,
            search_query: String::new(),
            draft_config: current_config.clone(),
            backup_config: current_config.clone(),
            space_char_buf: current_config.invisibles.space.to_string(),
            eol_char_buf: current_config.invisibles.eol.to_string(),
            grep_exclude_buf: current_config.tools.grep_exclude_patterns.join(", "),
            shell_integration_draft: shell_state,
            shell_integration_initial: shell_state,
            theme_preview_cache: None,
            available_themes_cache: Vec::new(),
        }
    }

    /// 設定ダイアログを開きます。
    pub fn open(&mut self, current_config: &AppConfig) {
        self.draft_config = current_config.clone();
        self.backup_config = current_config.clone();
        self.space_char_buf = current_config.invisibles.space.to_string();
        self.eol_char_buf = current_config.invisibles.eol.to_string();
        self.grep_exclude_buf = current_config.tools.grep_exclude_patterns.join(", ");
        let shell_state = crate::shell_integration::detect_current_state();
        self.shell_integration_draft = shell_state;
        self.shell_integration_initial = shell_state;
        self.theme_preview_cache = None;
        self.available_themes_cache.clear();
        self.last_right_pane_overflow = false;
        self.is_open = true;
    }

    /// 指定したサブカテゴリ（およびその親カテゴリ）をアクティブにします。
    pub fn select_sub_category(&mut self, sub: SettingsSubCategory) {
        self.active_category = sub.parent();
        self.active_sub_category = sub;
    }

    /// 設定ダイアログを閉じます。
    pub fn close(&mut self) {
        self.is_open = false;
    }
}

impl ViviviGuiApp {
    /// 設定モーダルダイアログを描画します。
    pub fn render_settings_dialog(&mut self, ctx: &egui::Context) {
        if !self.settings_dialog.is_open {
            return;
        }
        // 外部から active_category が直接変更された場合も整合する先頭サブカテゴリへ自動同期
        if self.settings_dialog.active_sub_category.parent() != self.settings_dialog.active_category
        {
            self.settings_dialog.active_sub_category =
                self.settings_dialog.active_category.default_sub_category();
        }

        let screen_rect = ctx.content_rect();
        let pal = self.palette();

        // 1. エディタ全体を暗転（Dim）し、背後へのマウス操作を遮断するモーダルバックドロップ（Order::Middle）
        let backdrop_alpha = if pal.is_dark { 150 } else { 110 };
        egui::Area::new(egui::Id::unique("settings_modal_backdrop_area"))
            .order(egui::Order::Middle)
            .fixed_pos(screen_rect.min)
            .show(ctx, |ui| {
                ui.painter().rect_filled(
                    screen_rect,
                    0.0,
                    egui::Color32::from_black_alpha(backdrop_alpha),
                );
                ui.allocate_response(screen_rect.size(), egui::Sense::click_and_drag());
            });

        let mut is_open = self.settings_dialog.is_open;
        let is_ja = self.settings_is_ja();
        let active_theme_name = self.active_theme.meta.name.clone();

        let mut should_cancel = false;
        let mut should_save = false;

        const SETTINGS_DIALOG_WIDTH: f32 = 920.0;
        const SETTINGS_DIALOG_HEIGHT: f32 = 640.0;
        const SETTINGS_LEFT_PANE_WIDTH: f32 = 236.0;
        let dialog_width = (screen_rect.width() - 32.0).clamp(480.0, SETTINGS_DIALOG_WIDTH);
        let dialog_height = (screen_rect.height() - 32.0).clamp(420.0, SETTINGS_DIALOG_HEIGHT);

        let default_pos = egui::pos2(
            (screen_rect.center().x - dialog_width * 0.5).max(16.0),
            (screen_rect.center().y - dialog_height * 0.5).max(16.0),
        );

        let window_title = if is_ja {
            format!("設定 - [{active_theme_name}]")
        } else {
            format!("Preferences - [{active_theme_name}]")
        };

        egui::Window::new(window_title)
            .id(egui::Id::unique("vivivi_preferences_modal_v2"))
            .order(egui::Order::Foreground)
            .default_pos(default_pos)
            .open(&mut is_open)
            .fixed_size([dialog_width, dialog_height])
            .min_width(dialog_width)
            .max_width(dialog_width)
            .min_height(dialog_height)
            .max_height(dialog_height)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    // --- 上部・中央: 左右 2 ペイン領域 ---
                    let available_height = (ui.available_height() - 44.0).max(300.0);
                    ui.allocate_ui_with_layout(
                        egui::Vec2::new(ui.available_width(), available_height),
                        egui::Layout::left_to_right(egui::Align::TOP),
                        |ui| {
                            // [左ペイン: カテゴリツリー] (幅固定・単一行表示)
                            ui.allocate_ui_with_layout(
                                egui::Vec2::new(SETTINGS_LEFT_PANE_WIDTH, available_height),
                                egui::Layout::top_down_justified(egui::Align::LEFT),
                                |ui| {
                                    ui.set_width(SETTINGS_LEFT_PANE_WIDTH);
                                    self.render_settings_left_pane(ui);
                                },
                            );

                            ui.separator();

                            // [右ペイン: カテゴリ別詳細設定] (固定残余幅、長文は右ペイン幅で折り返し)
                            let right_pane_width =
                                (dialog_width - SETTINGS_LEFT_PANE_WIDTH - 44.0).max(280.0);
                            ui.allocate_ui_with_layout(
                                egui::Vec2::new(right_pane_width, available_height),
                                egui::Layout::top_down(egui::Align::LEFT),
                                |ui| {
                                    ui.set_width(right_pane_width);
                                    ui.set_max_width(right_pane_width);
                                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                                    let scroll_out = egui::ScrollArea::vertical()
                                        .id_salt("settings_right_pane_scroll")
                                        .auto_shrink([false, false])
                                        .show(ui, |ui| {
                                            let inner_w = (right_pane_width - 14.0).max(260.0);
                                            ui.set_width(inner_w);
                                            ui.set_max_width(inner_w);
                                            ui.vertical(|ui| {
                                                self.render_settings_right_pane(ui, ctx);
                                            });
                                        });
                                    self.settings_dialog.last_right_pane_overflow =
                                        scroll_out.content_size.y
                                            > scroll_out.inner_rect.height() + 1.0;
                                },
                            );
                        },
                    );

                    ui.separator();

                    // --- 最下部: 4 大アクションボタンバー ---
                    self.render_settings_bottom_bar(ui, ctx, &mut should_save, &mut should_cancel);
                });
            });

        // 右上の「×」ボタンで閉じられた場合、またはキャンセルが押された場合
        if !is_open || should_cancel {
            self.cancel_settings_dialog(Some(ctx));
        } else if should_save {
            self.save_and_close_settings(ctx);
        }
    }

    /// 折り返しを禁止した単一行ラベル（項目名・コマンド列の文字途切れ防止用）
    pub(super) fn nowrap_label(
        ui: &mut egui::Ui,
        text: impl Into<egui::WidgetText>,
    ) -> egui::Response {
        ui.add(egui::Label::new(text).wrap_mode(egui::TextWrapMode::Extend))
    }

    /// 左ペイン: カテゴリ＆サブカテゴリ選択ツリー
    fn render_settings_left_pane(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        let is_ja = self.settings_is_ja();
        ui.add_space(4.0);
        egui::ScrollArea::vertical()
            .id_salt("settings_category_list")
            .show(ui, |ui| {
                // 左ペインのカテゴリ項目名は途中改行させず均一幅の選択行として表示
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT), |ui| {
                    for cat in SettingsCategory::all() {
                        let name = cat.display_name_for(is_ja);
                        let is_active = self.settings_dialog.active_category == *cat;
                        let resp = super::panels::ui_icons::ui_icon_selectable(
                            ui,
                            is_active,
                            cat.ui_icon(),
                            name,
                        )
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                        if resp.clicked() {
                            self.settings_dialog.active_category = *cat;
                            self.settings_dialog.active_sub_category = cat.default_sub_category();
                        }

                        // 複数サブカテゴリを持つ親カテゴリが選択中の場合、配下のサブ項目をインデント展開
                        let subs = cat.sub_categories();
                        if is_active && subs.len() > 1 {
                            for &sub in subs {
                                let sub_active = self.settings_dialog.active_sub_category == sub;
                                let prefix = if sub_active { "  ▸ " } else { "  · " };
                                let label_text = format!("{prefix}{}", sub.display_name_for(is_ja));
                                let rich = if sub_active {
                                    egui::RichText::new(label_text)
                                        .small()
                                        .strong()
                                        .color(pal.accent_blue)
                                } else {
                                    egui::RichText::new(label_text).small().color(pal.fg_dimmed)
                                };
                                let sub_btn = egui::Button::new(rich)
                                    .selected(sub_active)
                                    .frame(sub_active);
                                if ui
                                    .add(sub_btn)
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .clicked()
                                {
                                    self.settings_dialog.select_sub_category(sub);
                                }
                            }
                            ui.add_space(2.0);
                        }
                    }
                });
            });
    }

    /// 右ペイン: 選択中サブカテゴリの設定コントロール群
    fn render_settings_right_pane(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.vertical(|ui| match self.settings_dialog.active_sub_category {
            SettingsSubCategory::GeneralBasic => self.render_category_general_basic(ui),
            SettingsSubCategory::GeneralUpdateAndOs => self.render_category_general_update_os(ui),
            SettingsSubCategory::AppearanceTheme => self.render_category_appearance_theme(ui, ctx),
            SettingsSubCategory::AppearanceGui => self.render_category_appearance_gui(ui),
            SettingsSubCategory::InvisiblesMain => self.render_category_invisibles(ui),
            SettingsSubCategory::EditingMain => self.render_category_editing(ui),
            SettingsSubCategory::ToolsGeneral => self.render_category_tools_general(ui),
            SettingsSubCategory::ToolsMigemo => self.render_category_tools_migemo(ui),
            SettingsSubCategory::ToolsAssist => self.render_category_tools_assist(ui),
            SettingsSubCategory::KeymapBasic => self.render_category_keymap_basic(ui),
            SettingsSubCategory::KeymapTools => self.render_category_keymap_tools(ui),
        });
    }

    /// 最下部: 4 大アクションボタンバー
    fn render_settings_bottom_bar(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        should_save: &mut bool,
        should_cancel: &mut bool,
    ) {
        let pal = self.palette();
        let is_ja = self.settings_is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        ui.horizontal(|ui| {
            // [デフォルトに戻す]
            let reset_btn = super::panels::ui_icons::ui_icon_button(
                ui,
                super::panels::ui_icons::UiIcon::Refresh,
                tr("デフォルトに戻す", "Reset Defaults"),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand);
            if reset_btn.clicked() {
                self.settings_dialog.draft_config = AppConfig::default();
                self.settings_dialog.space_char_buf = self
                    .settings_dialog
                    .draft_config
                    .invisibles
                    .space
                    .to_string();
                self.settings_dialog.eol_char_buf =
                    self.settings_dialog.draft_config.invisibles.eol.to_string();
                self.settings_dialog.grep_exclude_buf = self
                    .settings_dialog
                    .draft_config
                    .tools
                    .grep_exclude_patterns
                    .join(", ");
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // [保存して閉じる]
                let save_fg = if pal.is_dark {
                    pal.bg_panel
                } else {
                    egui::Color32::WHITE
                };
                let save_btn = crate::app::panels::ui_icons::ui_icon_button_colored(
                    ui,
                    crate::app::panels::ui_icons::UiIcon::Save,
                    tr("保存して閉じる", "Save & Close"),
                    Some(pal.accent_blue),
                    Some(save_fg),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand);
                if save_btn.clicked() {
                    *should_save = true;
                }

                // [適用] (即時プレビュー)
                let apply_btn = crate::app::panels::ui_icons::ui_icon_button(
                    ui,
                    crate::app::panels::ui_icons::UiIcon::Zap,
                    tr("適用", "Apply"),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand);
                if apply_btn.clicked() {
                    self.apply_dialog_config(ctx);
                    self.core.status_message = Some(
                        self.tr("設定を一時適用しました", "Settings applied (preview)")
                            .to_string(),
                    );
                }

                // [キャンセル]
                let cancel_btn = crate::app::panels::ui_icons::ui_icon_button(
                    ui,
                    crate::app::panels::ui_icons::UiIcon::Close,
                    tr("キャンセル", "Cancel"),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand);
                if cancel_btn.clicked() {
                    *should_cancel = true;
                }
            });
        });
    }

    /// 設定ダイアログの変更をキャンセルし、開いた時点のバックアップ設定に復元して閉じます。
    pub fn cancel_settings_dialog(&mut self, ctx: Option<&egui::Context>) {
        let backup = self.settings_dialog.backup_config.clone();
        self.core.apply_config(&backup);
        self.minimap_open = backup.appearance.gui.show_minimap;
        self.minimap_width = backup.appearance.gui.minimap_width;
        self.particles.enabled = backup.appearance.gui.enable_gravity_drop;
        if !Self::theme_name_matches(&self.active_theme.meta.name, &backup.appearance.theme) {
            self.active_theme = Theme::load_by_name(&backup.appearance.theme);
            if let Some(ctx) = ctx {
                crate::theme::apply_theme(ctx, &self.active_theme);
                self.needs_theme_reapply = false;
            } else {
                self.needs_theme_reapply = true;
            }
            self.syntax_cache.clear();
        }
        self.settings_dialog.close();
    }

    /// 設定ダイアログの内容を適用してディスクへ永続化し、閉じます。
    pub fn save_and_close_settings(&mut self, ctx: &egui::Context) {
        self.apply_dialog_config(ctx);
        let path = AppConfig::default_config_path();
        match self.core.config.save_to(&path) {
            Ok(()) => {
                self.core.status_message = Some(if self.is_ja() {
                    format!("設定を保存しました: {}", path.display())
                } else {
                    format!("Settings saved: {}", path.display())
                });
            }
            Err(e) => {
                self.core.status_message = Some(if self.is_ja() {
                    format!("設定の保存に失敗しました: {e}")
                } else {
                    format!("Failed to save settings: {e}")
                });
            }
        }
        self.settings_dialog.close();
    }

    /// ダイアログのドラフト設定を現在の実行時エディタ（core および GUI）へ適用します。
    pub fn apply_dialog_config(&mut self, ctx: &egui::Context) {
        let draft = self.settings_dialog.draft_config.clone();
        self.core.apply_config(&draft);
        self.minimap_open = draft.appearance.gui.show_minimap;
        self.minimap_width = draft.appearance.gui.minimap_width;
        self.particles.enabled = draft.appearance.gui.enable_gravity_drop;
        self.grep_exclude_filter = draft.tools.grep_exclude_patterns.join(", ");
        if !Self::theme_name_matches(&self.active_theme.meta.name, &draft.appearance.theme) {
            self.active_theme = Theme::load_by_name(&draft.appearance.theme);
            crate::theme::apply_theme(ctx, &self.active_theme);
            self.syntax_cache.clear();
        }
        if crate::shell_integration::is_supported()
            && self.settings_dialog.shell_integration_draft
                != self.settings_dialog.shell_integration_initial
        {
            let target = self.settings_dialog.shell_integration_draft;
            match crate::shell_integration::apply_state(&target) {
                Ok(()) => {
                    self.settings_dialog.shell_integration_initial = target;
                }
                Err(e) => {
                    self.core.status_message = Some(if self.is_ja() {
                        format!("エクスプローラー連携の更新に失敗しました: {e}")
                    } else {
                        format!("Failed to update Explorer integration: {e}")
                    });
                }
            }
        }
    }
}
