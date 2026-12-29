//! 設定ダイアログ前半カテゴリ（1. 一般 / 2. 表示・外観 / 3. 不可視文字）描画モジュール。

use eframe::egui;
use vivivi_app::theme::Theme;

use super::super::ViviviGuiApp;

impl ViviviGuiApp {
    /// 1-1. 一般: 基本・エンコーディング
    pub(super) fn render_category_general_basic(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        let is_ja = self.settings_is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        super::super::panels::ui_icons::ui_icon_heading(
            ui,
            super::super::panels::ui_icons::UiIcon::Gear,
            tr(
                "1. 一般設定 — 基本・エンコーディング",
                "1. General — Basic & Encoding",
            ),
        );
        ui.label(
            egui::RichText::new(tr(
                "新規作成時の文字コード・改行コード、クリップボード同期、表示言語、復旧保護を設定します。",
                "Configure default encoding, line endings, clipboard sync, UI language, and crash recovery.",
            ))
            .color(pal.fg_dimmed),
        );
        ui.separator();

        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                egui::RichText::new(tr("【文字コード・改行・言語】", "Encoding, Line Endings & Language"))
                    .strong(),
            );
            egui::Grid::new("general_grid")
                .num_columns(2)
                .spacing([24.0, 8.0])
                .show(ui, |ui| {
                    Self::nowrap_label(ui, tr("デフォルト文字コード:", "Default Encoding:"));
                    egui::ComboBox::from_id_salt("general_encoding")
                        .selected_text(&self.settings_dialog.draft_config.general.default_encoding)
                        .show_ui(ui, |ui| {
                            for enc in &["utf-8", "sjis", "euc-jp"] {
                                ui.selectable_value(
                                    &mut self.settings_dialog.draft_config.general.default_encoding,
                                    enc.to_string(),
                                    *enc,
                                );
                            }
                        });
                    ui.end_row();

                    Self::nowrap_label(ui, tr("デフォルト改行形式:", "Default Line Ending:"));
                    let unix_label = "Unix / Linux / macOS (LF / unix)";
                    let dos_label = "Windows (CRLF / dos)";
                    egui::ComboBox::from_id_salt("general_ff")
                        .selected_text(
                            match self
                                .settings_dialog
                                .draft_config
                                .general
                                .default_fileformat
                                .as_str()
                            {
                                "dos" => dos_label,
                                _ => unix_label,
                            },
                        )
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.settings_dialog.draft_config.general.default_fileformat,
                                "unix".to_string(),
                                unix_label,
                            );
                            ui.selectable_value(
                                &mut self.settings_dialog.draft_config.general.default_fileformat,
                                "dos".to_string(),
                                dos_label,
                            );
                        });
                    ui.end_row();

                    Self::nowrap_label(ui, tr("表示言語:", "Display Language:"));
                    let ja_choice = tr("日本語", "Japanese");
                    let en_choice = "English";
                    egui::ComboBox::from_id_salt("general_menu_language")
                        .selected_text(if is_ja { "日本語" } else { "English" })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.settings_dialog.draft_config.general.menu_language,
                                "ja".to_string(),
                                ja_choice,
                            );
                            ui.selectable_value(
                                &mut self.settings_dialog.draft_config.general.menu_language,
                                "en".to_string(),
                                en_choice,
                            );
                        });
                    ui.end_row();
                });
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(tr(
                    "• 既存ファイルを開く際は文字コード・改行を自動判別し、保存時も元の形式を維持します。",
                    "• Existing files auto-detect encoding and line endings and preserve them on save.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
            ui.label(
                egui::RichText::new(tr(
                    "• 上記の既定値は新規バッファ作成時や判別不能時（空ファイル等）に使用されます。:set fenc=... / :set ff=... で一時切替可能です。",
                    "• Defaults apply to new or empty buffers. Override per session with :set fenc=... or :set ff=....",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
        });

        ui.add_space(8.0);
        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new(tr("【クリップボード連携】", "Clipboard Integration")).strong());
            let cb_none = tr("none（同期無効 / 内部独立）", "none (internal registers only)");
            let cb_unnamed = tr("unnamed（* レジスタ同期）", "unnamed (sync * register)");
            let cb_unnamedplus = tr("unnamedplus（+ レジスタ同期）", "unnamedplus (sync + register)");
            egui::Grid::new("general_clipboard_grid")
                .num_columns(2)
                .spacing([24.0, 8.0])
                .show(ui, |ui| {
                    Self::nowrap_label(ui, tr("クリップボード同期:", "Clipboard Sync:"));
                    egui::ComboBox::from_id_salt("general_clipboard")
                        .selected_text(
                            match self.settings_dialog.draft_config.general.clipboard.as_str() {
                                "unnamed" => cb_unnamed,
                                "unnamedplus" => cb_unnamedplus,
                                _ => cb_none,
                            },
                        )
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.settings_dialog.draft_config.general.clipboard,
                                "none".to_string(),
                                cb_none,
                            );
                            ui.selectable_value(
                                &mut self.settings_dialog.draft_config.general.clipboard,
                                "unnamed".to_string(),
                                cb_unnamed,
                            );
                            ui.selectable_value(
                                &mut self.settings_dialog.draft_config.general.clipboard,
                                "unnamedplus".to_string(),
                                cb_unnamedplus,
                            );
                        });
                    ui.end_row();
                });
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(tr(
                    "• none: 通常の y / p は内部レジスタのみで完結し、\"+y / \"*p 等の明示指定時のみ OS クリップボードを使います。",
                    "• none: y / p stay internal; use \"+y / \"*p explicitly for the OS clipboard.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
            ui.label(
                egui::RichText::new(tr(
                    "• unnamed / unnamedplus: 無名レジスタ（通常の y / d / p）を OS クリップボードと双方向同期します（:set cb=unnamed でも切替可）。",
                    "• unnamed / unnamedplus: sync y / d / p directly with the OS clipboard (:set cb=unnamed).",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
        });

        ui.add_space(8.0);
        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new(tr("【安全保護・クラッシュ復旧】", "Safety & Crash Recovery")).strong());
            ui.checkbox(
                &mut self.settings_dialog.draft_config.general.crash_recovery,
                tr(
                    "異常終了・クラッシュ時の自動スワップ保存（:recover 有効化）",
                    "Auto-save swap files for crash recovery (:recover)",
                ),
            );
            ui.label(
                egui::RichText::new(tr(
                    "  ※ 20打鍵ごとおよび Normal モード復帰時に .<ファイル名>.swp を自動保存し、次回起動時に :recover で復旧できます。",
                    "  * Saves .<filename>.swp every 20 keystrokes and on Normal mode exit for recovery via :recover.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
            ui.add_space(2.0);
            ui.label(
                egui::RichText::new(tr(
                    "  ※ 設定ファイルの保存先: %USERPROFILE%\\.vivivi\\config.toml（:mkvivivirc で保存、:source で再読込）",
                    "  * Config file path: %USERPROFILE%\\.vivivi\\config.toml (save with :mkvivivirc, reload with :source).",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
        });
    }

    /// 1-2. 一般: 更新・OS連携
    pub(super) fn render_category_general_update_os(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        let is_ja = self.settings_is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        super::super::panels::ui_icons::ui_icon_heading(
            ui,
            super::super::panels::ui_icons::UiIcon::Gear,
            tr("1. 一般設定 — 更新・OS連携", "1. General — Updates & OS"),
        );
        ui.label(
            egui::RichText::new(tr(
                "自動アップデート確認の頻度・対象チャネル、および Windows エクスプローラー連携を設定します。",
                "Configure update check frequency, release channel, and Windows Explorer integration.",
            ))
            .color(pal.fg_dimmed),
        );
        ui.separator();

        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new(tr("【アップデート確認】", "Updates")).strong());
            ui.checkbox(
                &mut self.settings_dialog.draft_config.general.check_update,
                tr("起動時に更新を確認する", "Check for updates on startup"),
            );
            ui.label(
                egui::RichText::new(tr(
                    "  ※ 起動時にバックグラウンドで GitHub Releases の新版を確認します（オフライン時は静かにスキップ）。",
                    "  * Checks GitHub Releases in the background on startup (silently skipped when offline).",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
            ui.checkbox(
                &mut self.settings_dialog.draft_config.general.update_prerelease,
                tr(
                    "プレリリース版（alpha / beta / rc）も更新対象に含める",
                    "Include pre-release versions (alpha / beta / rc)",
                ),
            );

            ui.add_space(4.0);
            egui::Grid::new("general_update_grid")
                .num_columns(2)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    Self::nowrap_label(ui, tr("自動更新チェック間隔:", "Check Interval:"));
                    let interval = self
                        .settings_dialog
                        .draft_config
                        .general
                        .update_check_interval_hours;
                    let interval_0 = tr("毎回起動時に確認 (0時間)", "Every startup (0h)");
                    let interval_24 = tr("1日1回 (24時間)", "Daily (24h)");
                    let interval_168 = tr("1週間ごと (168時間)", "Weekly (168h)");
                    let interval_custom = tr("カスタム間隔", "Custom");
                    let interval_label = match interval {
                        0 => interval_0,
                        24 => interval_24,
                        168 => interval_168,
                        _ => interval_custom,
                    };
                    egui::ComboBox::from_id_salt("general_update_interval")
                        .selected_text(interval_label)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self
                                    .settings_dialog
                                    .draft_config
                                    .general
                                    .update_check_interval_hours,
                                0,
                                interval_0,
                            );
                            ui.selectable_value(
                                &mut self
                                    .settings_dialog
                                    .draft_config
                                    .general
                                    .update_check_interval_hours,
                                24,
                                interval_24,
                            );
                            ui.selectable_value(
                                &mut self
                                    .settings_dialog
                                    .draft_config
                                    .general
                                    .update_check_interval_hours,
                                168,
                                interval_168,
                            );
                        });
                    ui.end_row();
                });

            if let Some(skipped) = self
                .settings_dialog
                .draft_config
                .general
                .skipped_update_version
                .clone()
            {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let msg = if is_ja {
                        format!("スキップ中のバージョン: v{skipped}")
                    } else {
                        format!("Skipped version: v{skipped}")
                    };
                    Self::nowrap_label(ui, egui::RichText::new(msg).color(pal.fg_dimmed));
                    if ui.button(tr("スキップ解除", "Clear Skip")).clicked() {
                        self.settings_dialog
                            .draft_config
                            .general
                            .skipped_update_version = None;
                    }
                });
            }

            ui.add_space(6.0);
            let status = self.core.update_status();
            ui.horizontal_wrapped(|ui| {
                if super::super::panels::ui_icons::ui_icon_button(
                    ui,
                    super::super::panels::ui_icons::UiIcon::Refresh,
                    tr(
                        "今すぐ更新を確認 (:checkupdate)",
                        "Check Now (:checkupdate)",
                    ),
                )
                .clicked()
                {
                    self.core.status_message = Some(
                        self.tr("🔄 アップデートを確認中...", "Checking for updates...")
                            .to_string(),
                    );
                    self.core.check_for_updates(true);
                }

                match status {
                    moult_update::UpdateStatus::UpdateAvailable(ref rel) => {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            super::super::panels::ui_icons::ui_icon(
                                ui,
                                super::super::panels::ui_icons::UiIcon::ArrowUp,
                                14.0,
                                pal.accent_cyan,
                            );
                            let avail_msg = if is_ja {
                                format!("v{} が利用可能です", rel.version)
                            } else {
                                format!("v{} is available", rel.version)
                            };
                            Self::nowrap_label(
                                ui,
                                egui::RichText::new(avail_msg)
                                    .color(pal.accent_cyan)
                                    .strong(),
                            );
                        });
                        if super::super::panels::ui_icons::ui_icon_button(
                            ui,
                            super::super::panels::ui_icons::UiIcon::Download,
                            tr("ダウンロード", "Download"),
                        )
                        .clicked()
                        {
                            self.core.download_update();
                        }
                        if super::super::panels::ui_icons::ui_icon_button(
                            ui,
                            super::super::panels::ui_icons::UiIcon::ExternalLink,
                            tr("リリースページ", "Release Page"),
                        )
                        .clicked()
                            && let Err(e) = self.core.open_release_page()
                        {
                            self.core.status_message = Some(e);
                        }
                        if super::super::panels::ui_icons::ui_icon_button(
                            ui,
                            super::super::panels::ui_icons::UiIcon::SkipForward,
                            tr("スキップ", "Skip"),
                        )
                        .clicked()
                        {
                            match self.core.skip_available_update() {
                                Ok(_) => {
                                    self.settings_dialog
                                        .draft_config
                                        .general
                                        .skipped_update_version =
                                        self.core.config.general.skipped_update_version.clone();
                                }
                                Err(e) => self.core.status_message = Some(e),
                            }
                        }
                    }
                    moult_update::UpdateStatus::Downloading { downloaded, total } => {
                        let text = if let Some(tot) = total {
                            let pct = (downloaded * 100).checked_div(tot).unwrap_or(0);
                            if is_ja {
                                format!("ダウンロード中... {pct}%")
                            } else {
                                format!("Downloading... {pct}%")
                            }
                        } else {
                            tr("ダウンロード中...", "Downloading...").to_string()
                        };
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            super::super::panels::ui_icons::ui_icon(
                                ui,
                                super::super::panels::ui_icons::UiIcon::Sync,
                                14.0,
                                pal.accent_yellow,
                            );
                            Self::nowrap_label(
                                ui,
                                egui::RichText::new(text).color(pal.accent_yellow),
                            );
                        });
                        if super::super::panels::ui_icons::ui_icon_button(
                            ui,
                            super::super::panels::ui_icons::UiIcon::Close,
                            tr("キャンセル", "Cancel"),
                        )
                        .clicked()
                        {
                            self.core.cancel_update_download();
                        }
                    }
                    moult_update::UpdateStatus::ReadyToApply { ref release, .. } => {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            super::super::panels::ui_icons::ui_icon(
                                ui,
                                super::super::panels::ui_icons::UiIcon::CheckCircle,
                                14.0,
                                pal.accent_green,
                            );
                            let ready_msg = if is_ja {
                                format!("v{} 準備完了", release.version)
                            } else {
                                format!("v{} ready", release.version)
                            };
                            Self::nowrap_label(
                                ui,
                                egui::RichText::new(ready_msg)
                                    .color(pal.accent_green)
                                    .strong(),
                            );
                        });
                        if ui
                            .button(tr("反映して再起動", "Apply & Restart"))
                            .clicked()
                            && let Err(e) = self.core.apply_update_and_restart()
                        {
                            self.core.status_message = Some(e);
                        }
                    }
                    moult_update::UpdateStatus::UpToDate => {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            super::super::panels::ui_icons::ui_icon(
                                ui,
                                super::super::panels::ui_icons::UiIcon::CheckCircle,
                                14.0,
                                pal.accent_green,
                            );
                            Self::nowrap_label(
                                ui,
                                egui::RichText::new(tr(
                                    "最新バージョンを利用中です",
                                    "You are up to date",
                                ))
                                .color(pal.fg_dimmed),
                            );
                        });
                    }
                    moult_update::UpdateStatus::Checking => {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            super::super::panels::ui_icons::ui_icon(
                                ui,
                                super::super::panels::ui_icons::UiIcon::Sync,
                                14.0,
                                pal.accent_blue,
                            );
                            Self::nowrap_label(
                                ui,
                                egui::RichText::new(tr("照会中...", "Checking..."))
                                    .color(pal.accent_blue),
                            );
                        });
                    }
                    moult_update::UpdateStatus::Failed(_) => {
                        if super::super::panels::ui_icons::ui_icon_button(
                            ui,
                            super::super::panels::ui_icons::UiIcon::ExternalLink,
                            tr("手動ダウンロード", "Manual Download"),
                        )
                        .clicked()
                            && let Err(e) = self.core.open_release_page()
                        {
                            self.core.status_message = Some(e);
                        }
                    }
                    _ => {}
                }
            });

            if let moult_update::UpdateStatus::Failed(ref err) = status {
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    super::super::panels::ui_icons::ui_icon(
                        ui,
                        super::super::panels::ui_icons::UiIcon::AlertTriangle,
                        14.0,
                        pal.accent_red,
                    );
                    ui.add(
                        egui::Label::new(egui::RichText::new(err).color(pal.accent_red))
                            .wrap_mode(egui::TextWrapMode::Wrap),
                    );
                });
            }
            ui.add_space(2.0);
            ui.label(
                egui::RichText::new(tr(
                    "  ※ チェック結果キャッシュ: %USERPROFILE%\\.vivivi\\cache\\update_check.json",
                    "  * Check cache: %USERPROFILE%\\.vivivi\\cache\\update_check.json",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
        });

        ui.add_space(8.0);
        if crate::shell_integration::is_supported() {
            ui.group(|ui| {
                ui.set_min_width(ui.available_width());
                ui.label(
                    egui::RichText::new(tr(
                        "【Windows エクスプローラー連携】",
                        "Windows Explorer Integration",
                    ))
                    .strong(),
                );
                ui.checkbox(
                    &mut self
                        .settings_dialog
                        .shell_integration_draft
                        .open_file_context_menu,
                    tr(
                        "ファイルの右クリック（「Vivivi で開く」＆「プログラムから開く」）に追加",
                        "Add to file context menu (\"Open with Vivivi\" & Open With)",
                    ),
                );
                ui.checkbox(
                    &mut self
                        .settings_dialog
                        .shell_integration_draft
                        .open_folder_context_menu,
                    tr(
                        "フォルダの右クリックメニューに「Vivivi で開く」を追加",
                        "Add \"Open with Vivivi\" to folder context menu",
                    ),
                );
                ui.checkbox(
                    &mut self.settings_dialog.shell_integration_draft.send_to_menu,
                    tr(
                        "「送る (SendTo)」メニューに Vivivi を追加（複数ファイル一括対応）",
                        "Add Vivivi to the SendTo menu (supports multiple files)",
                    ),
                );
                ui.add_space(2.0);
                ui.label(
                    egui::RichText::new(tr(
                        "  ※ 管理者権限不要（HKCU ユーザー領域へ登録）。「適用」または「保存して閉じる」で反映されます。",
                        "  * No admin rights required (registered under HKCU). Applied on Apply or Save & Close.",
                    ))
                    .color(pal.fg_dimmed)
                    .small(),
                );
            });
        } else {
            ui.label(
                egui::RichText::new(tr(
                    "※ Windows エクスプローラー連携は Windows 環境専用機能です。",
                    "* Explorer integration is available on Windows only.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
        }
    }

    /// 2-1. 表示・外観: テーマ・表示オプション
    pub(super) fn render_category_appearance_theme(
        &mut self,
        ui: &mut egui::Ui,
        _ctx: &egui::Context,
    ) {
        let pal = self.palette();
        let is_ja = self.settings_is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        super::super::panels::ui_icons::ui_icon_heading(
            ui,
            super::super::panels::ui_icons::UiIcon::Sliders,
            tr(
                "2. 表示・外観 — テーマ・表示オプション",
                "2. Appearance — Theme & Display",
            ),
        );
        ui.label(
            egui::RichText::new(tr(
                "カラーテーマの選択およびエディタ本文の行番号・ルーラー・折り返し・変更マーカーを設定します。",
                "Select a color theme and toggle line numbers, ruler, wrap, and gutter change markers.",
            ))
            .color(pal.fg_dimmed),
        );
        ui.separator();

        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new(tr("【カラーテーマ】", "Color Theme")).strong());
            let current_theme = self.settings_dialog.draft_config.appearance.theme.clone();
            let preview_theme = match &self.settings_dialog.theme_preview_cache {
                Some((cached_name, cached_theme)) if cached_name == &current_theme => {
                    cached_theme.clone()
                }
                _ => {
                    let loaded = Theme::load_by_name(&current_theme);
                    self.settings_dialog.theme_preview_cache =
                        Some((current_theme.clone(), loaded.clone()));
                    loaded
                }
            };
            egui::Grid::new("appearance_grid")
                .num_columns(2)
                .spacing([24.0, 8.0])
                .show(ui, |ui| {
                    Self::nowrap_label(ui, tr("カラーテーマ:", "Color Theme:"));
                    let selected_label =
                        format!("[{}] {}", preview_theme.variant_label(), current_theme);
                    egui::ComboBox::from_id_salt("appearance_theme_combo")
                        .selected_text(selected_label)
                        .width(240.0)
                        .show_ui(ui, |ui| {
                            if self.settings_dialog.available_themes_cache.is_empty() {
                                self.settings_dialog.available_themes_cache =
                                    Theme::list_available_themes()
                                        .into_iter()
                                        .map(|name| {
                                            let loaded = Theme::load_by_name(&name);
                                            (name, loaded)
                                        })
                                        .collect();
                            }
                            for (t, item_theme) in &self.settings_dialog.available_themes_cache {
                                let item_label = format!("[{}] {}", item_theme.variant_label(), t);
                                let resp = ui.selectable_value(
                                    &mut self.settings_dialog.draft_config.appearance.theme,
                                    t.clone(),
                                    item_label,
                                );
                                resp.on_hover_text(format!(
                                    "{} ({})\n{}",
                                    item_theme.meta.name,
                                    item_theme.variant_label(),
                                    item_theme.display_description_for(is_ja)
                                ));
                            }
                        });
                    ui.end_row();
                });

            // 選択中カラーテーマの 5 色スウォッチ＋説明文バー
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let swatches = [
                    (tr("背景", "Background"), preview_theme.ui.bg_editor),
                    (tr("文字", "Text"), preview_theme.ui.fg_text),
                    (tr("予約語", "Keyword"), preview_theme.syntax.keyword),
                    (tr("文字列", "String"), preview_theme.syntax.string),
                    (tr("コメント", "Comment"), preview_theme.syntax.comment),
                ];
                for (swatch_label, tc) in swatches {
                    let (rect, resp) =
                        ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
                    let color = egui::Color32::from_rgb(tc.r, tc.g, tc.b);
                    ui.painter().rect_filled(rect, 2.0, color);
                    ui.painter().rect_stroke(
                        rect,
                        2.0,
                        egui::Stroke::new(1.0, pal.border),
                        egui::StrokeKind::Inside,
                    );
                    resp.on_hover_text(format!("{swatch_label}: {}", tc.to_hex()));
                }
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(format!(
                        "{} — {}",
                        preview_theme.variant_label(),
                        preview_theme.display_description_for(is_ja)
                    ))
                    .small()
                    .color(pal.fg_dimmed),
                );
            });
            ui.add_space(3.0);
            ui.label(
                egui::RichText::new(tr(
                    "  ※ %USERPROFILE%\\.vivivi\\themes\\<名前>.toml に自作テーマを置くと一覧に追加されます（:colorscheme <名前>、詳細: :help theme）。",
                    "  * Place custom themes in %USERPROFILE%\\.vivivi\\themes\\<name>.toml to list them here (:colorscheme <name>, :help theme).",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
        });

        ui.add_space(8.0);
        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new(tr("【本文表示オプション】", "Editor Display")).strong());
            ui.checkbox(
                &mut self.settings_dialog.draft_config.appearance.line_number,
                tr(
                    "行番号を表示する（:set number）",
                    "Show line numbers (:set number)",
                ),
            );
            ui.label(
                egui::RichText::new(tr(
                    "  ※ 左ガターに絶対行番号を表示します（:set nonu で非表示）。",
                    "  * Shows absolute line numbers in the left gutter (:set nonu to hide).",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
            ui.checkbox(
                &mut self.settings_dialog.draft_config.appearance.relative_number,
                tr(
                    "相対行番号を表示する（:set relativenumber）",
                    "Show relative line numbers (:set relativenumber)",
                ),
            );
            ui.label(
                egui::RichText::new(tr(
                    "  ※ カーソル行からの距離を表示し、5j / 12k などの移動量を即座に把握できます。",
                    "  * Displays distance from the cursor line for quick 5j / 12k motions.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
            ui.checkbox(
                &mut self.settings_dialog.draft_config.appearance.ruler,
                tr(
                    "上部桁ルーラーを表示する（:set ruler）",
                    "Show top column ruler (:set ruler)",
                ),
            );
            ui.label(
                egui::RichText::new(tr(
                    "  ※ 本文上端に列目盛りを表示し、桁揃えや固定長データの確認に便利です。",
                    "  * Shows column ticks above the editor for alignment checks.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
            ui.checkbox(
                &mut self.settings_dialog.draft_config.appearance.wrap,
                tr(
                    "画面端で折り返す（:set wrap）",
                    "Wrap long lines (:set wrap)",
                ),
            );
            ui.label(
                egui::RichText::new(tr(
                    "  ※ OFF（:set nowrap）にすると長い行を折り返さず横スクロールで表示します。",
                    "  * When off (:set nowrap), long lines scroll horizontally.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
            ui.checkbox(
                &mut self.settings_dialog.draft_config.appearance.gutter_markers,
                tr(
                    "変更行ガター強調を表示する（黄=未保存, 緑=保存済）",
                    "Show change gutter markers (yellow=unsaved, green=saved)",
                ),
            );
            ui.label(
                egui::RichText::new(tr(
                    "  ※ 開いてから編集した行をガター左端のカラーバーで一目で判別できます。",
                    "  * Highlights edited lines with a slim colored bar in the gutter.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
        });
    }

    /// 2-2. 表示・外観: GUI・フォント・アイコン
    pub(super) fn render_category_appearance_gui(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        let is_ja = self.settings_is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        super::super::panels::ui_icons::ui_icon_heading(
            ui,
            super::super::panels::ui_icons::UiIcon::Sliders,
            tr(
                "2. 表示・外観 — GUI・フォント・アイコン",
                "2. Appearance — GUI, Font & Icons",
            ),
        );
        ui.label(
            egui::RichText::new(tr(
                "カーソル形状・フォントサイズ・行間・ミニマップ・ファイルアイコンテーマ（GUI 版専用）を設定します。",
                "Configure cursor shape, font size, line height, minimap, and file icons (GUI only).",
            ))
            .color(pal.fg_dimmed),
        );
        ui.separator();

        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                egui::RichText::new(tr("【カーソル・タイポグラフィ】", "Cursor & Typography")).strong(),
            );
            ui.spacing_mut().slider_width = 180.0;
            egui::Grid::new("gui_appearance_grid")
                .num_columns(2)
                .spacing([24.0, 8.0])
                .show(ui, |ui| {
                    Self::nowrap_label(ui, tr("カーソル形状:", "Cursor Shape:"));
                    ui.horizontal_wrapped(|ui| {
                        for shape in [
                            vivivi_app::CursorShape::Auto,
                            vivivi_app::CursorShape::Block,
                            vivivi_app::CursorShape::Beam,
                            vivivi_app::CursorShape::Underline,
                        ] {
                            ui.selectable_value(
                                &mut self
                                    .settings_dialog
                                    .draft_config
                                    .appearance
                                    .gui
                                    .cursor_shape,
                                shape,
                                shape.label_for(is_ja),
                            );
                        }
                    });
                    ui.end_row();

                    Self::nowrap_label(ui, tr("カーソル角丸:", "Corner Radius:"));
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::Slider::new(
                                &mut self
                                    .settings_dialog
                                    .draft_config
                                    .appearance
                                    .gui
                                    .cursor_corner_radius,
                                0.0..=6.0,
                            )
                            .step_by(0.5)
                            .text("px"),
                        );
                        Self::nowrap_label(
                            ui,
                            egui::RichText::new(tr("（0.0px = 直角）", "(0.0px = sharp)"))
                                .color(pal.fg_dimmed),
                        );
                    });
                    ui.end_row();

                    Self::nowrap_label(ui, tr("フォントサイズ:", "Font Size:"));
                    ui.add(
                        egui::Slider::new(
                            &mut self.settings_dialog.draft_config.appearance.gui.font_size,
                            10.0..=28.0,
                        )
                        .text("pt"),
                    );
                    ui.end_row();

                    Self::nowrap_label(ui, tr("行間倍率:", "Line Height:"));
                    ui.add(
                        egui::Slider::new(
                            &mut self
                                .settings_dialog
                                .draft_config
                                .appearance
                                .gui
                                .line_height_multiplier,
                            1.0..=2.0,
                        )
                        .text("x"),
                    );
                    ui.end_row();

                    Self::nowrap_label(ui, tr("ミニマップ幅:", "Minimap Width:"));
                    ui.add(
                        egui::Slider::new(
                            &mut self
                                .settings_dialog
                                .draft_config
                                .appearance
                                .gui
                                .minimap_width,
                            40.0..=140.0,
                        )
                        .text("px"),
                    );
                    ui.end_row();
                });
            ui.add_space(3.0);
            ui.label(
                egui::RichText::new(tr(
                    "  ※ 自動は Normal/Visual=ブロック、Insert=縦線、Replace=下線へ自動切替します。:set cursor_shape=<値> でも変更できます。",
                    "  * Auto switches between Block (Normal/Visual), Beam (Insert), and Underline (Replace). Override via :set cursor_shape=<val>.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
            ui.label(
                egui::RichText::new(tr(
                    "  ※ フォントは PlemolJP 等の等幅フォントを自動検出し、全角・半角を 2:1 で厳密整列します。",
                    "  * Auto-detects monospace fonts like PlemolJP with strict 2:1 wide/narrow grid alignment.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
        });

        ui.add_space(8.0);
        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                egui::RichText::new(tr("【ファイルアイコン・補助パネル】", "File Icons & Panels")).strong(),
            );
            egui::Grid::new("gui_icon_theme_grid")
                .num_columns(2)
                .spacing([24.0, 8.0])
                .show(ui, |ui| {
                    Self::nowrap_label(ui, tr("ファイルアイコンテーマ:", "Icon Theme:"));
                    {
                        let current_icon_theme =
                            &mut self.settings_dialog.draft_config.appearance.gui.icon_theme;
                        egui::ComboBox::from_id_salt("settings_icon_theme_combo")
                            .selected_text(current_icon_theme.label_for(is_ja))
                            .width(240.0)
                            .show_ui(ui, |ui| {
                                for theme in vivivi_app::config::IconTheme::ALL {
                                    ui.selectable_value(
                                        current_icon_theme,
                                        theme,
                                        theme.label_for(is_ja),
                                    );
                                }
                            });
                    }
                    ui.end_row();
                });

            // 選択中アイコンテーマの実機ライブプレビュー
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(tr("プレビュー:", "Preview:"))
                        .small()
                        .color(pal.fg_dimmed),
                );
                let preview_theme = self.settings_dialog.draft_config.appearance.gui.icon_theme;
                for (kind, label, emoji) in [
                    (
                        crate::app::panels::icon_renderer::FileIconKind::FolderOpen,
                        "src/",
                        "📂",
                    ),
                    (
                        crate::app::panels::icon_renderer::FileIconKind::Rust,
                        "main.rs",
                        "🦀",
                    ),
                    (
                        crate::app::panels::icon_renderer::FileIconKind::Toml,
                        "Cargo.toml",
                        "📦",
                    ),
                    (
                        crate::app::panels::icon_renderer::FileIconKind::Markdown,
                        "README.md",
                        "📝",
                    ),
                    (
                        crate::app::panels::icon_renderer::FileIconKind::Json,
                        "config.json",
                        "📋",
                    ),
                    (
                        crate::app::panels::icon_renderer::FileIconKind::Git,
                        ".gitignore",
                        "🔀",
                    ),
                ] {
                    let (icon_rect, _) =
                        ui.allocate_exact_size(egui::Vec2::splat(15.0), egui::Sense::hover());
                    crate::app::panels::icon_renderer::paint_file_icon(
                        ui.painter(),
                        icon_rect,
                        kind,
                        preview_theme,
                        &pal,
                        Some(emoji),
                    );
                    ui.label(egui::RichText::new(label).small().color(pal.fg_text));
                    ui.add_space(4.0);
                }
            });

            ui.add_space(4.0);
            ui.checkbox(
                &mut self
                    .settings_dialog
                    .draft_config
                    .appearance
                    .gui
                    .show_minimap,
                tr("ミニマップを表示する", "Show minimap"),
            );
            ui.label(
                egui::RichText::new(tr(
                    "  ※ 右端にコード全体の縮小図を表示し、クリック・ドラッグで高速ジャンプできます（:set minimap / nominimap）。",
                    "  * Displays a code overview on the right edge for fast jumping (:set minimap / nominimap).",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
            ui.checkbox(
                &mut self
                    .settings_dialog
                    .draft_config
                    .appearance
                    .gui
                    .show_tree_file_count,
                tr(
                    "ファイルツリーのフォルダ配下ファイル数を表示する",
                    "Show file count badges in folder tree",
                ),
            );
            ui.label(
                egui::RichText::new(tr(
                    "  ※ サイドバーのフォルダ右端に配下の総ファイル数をバッジ表示します（target / .git 等は除外）。",
                    "  * Displays total files per folder in the sidebar (excluding target, .git, etc.).",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
        });
    }

    /// 3. 不可視文字・空白
    pub(super) fn render_category_invisibles(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        let is_ja = self.settings_is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        super::super::panels::ui_icons::ui_icon_heading(
            ui,
            super::super::panels::ui_icons::UiIcon::Eye,
            tr("3. 不可視文字・空白設定", "3. Invisibles & Whitespace"),
        );
        ui.label(
            egui::RichText::new(tr(
                "全角スペース、半角スペース、タブ文字、改行記号の可視化と表示記号を設定します。",
                "Configure visibility and glyphs for full-width spaces, spaces, tabs, and line endings.",
            ))
            .color(pal.fg_dimmed),
        );
        ui.separator();

        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new(tr("【可視化と表示記号】", "Visibility & Symbols")).strong());
            ui.checkbox(
                &mut self.settings_dialog.draft_config.invisibles.enabled,
                tr(
                    "不可視文字の可視化を有効にする（:set list）",
                    "Show invisible characters (:set list)",
                ),
            );
            ui.label(
                egui::RichText::new(tr(
                    "  ※ セッション中に一時切替したい場合は :set list（表示）/ :set nolist（非表示）を使えます。",
                    "  * Toggle temporarily anytime with :set list or :set nolist.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );

            ui.add_space(8.0);
            egui::Grid::new("invisibles_grid")
                .num_columns(2)
                .spacing([24.0, 10.0])
                .show(ui, |ui| {
                    Self::nowrap_label(ui, tr("全角スペース記号:", "Full-width Space:"));
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(
                                &mut self.settings_dialog.draft_config.invisibles.zenkaku_space,
                            )
                            .desired_width(60.0),
                        );
                        Self::nowrap_label(
                            ui,
                            egui::RichText::new(tr("（例: □ や ␣）", "(e.g. □ or ␣)"))
                                .color(pal.fg_dimmed),
                        );
                    });
                    ui.end_row();

                    Self::nowrap_label(ui, tr("半角スペース記号:", "Space Glyph:"));
                    ui.horizontal(|ui| {
                        if ui
                            .add(
                                egui::TextEdit::singleline(&mut self.settings_dialog.space_char_buf)
                                    .desired_width(40.0),
                            )
                            .changed()
                            && let Some(ch) = self.settings_dialog.space_char_buf.chars().next()
                        {
                            self.settings_dialog.draft_config.invisibles.space = ch;
                        }
                        Self::nowrap_label(
                            ui,
                            egui::RichText::new(tr("（例: · や 空白）", "(e.g. · or space)"))
                                .color(pal.fg_dimmed),
                        );
                    });
                    ui.end_row();

                    Self::nowrap_label(ui, tr("タブ文字記号:", "Tab Glyph:"));
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(
                                &mut self.settings_dialog.draft_config.invisibles.tab,
                            )
                            .desired_width(60.0),
                        );
                        Self::nowrap_label(
                            ui,
                            egui::RichText::new(tr("（例: ▸--- や >---）", "(e.g. ▸--- or >---)"))
                                .color(pal.fg_dimmed),
                        );
                    });
                    ui.end_row();

                    Self::nowrap_label(ui, tr("改行記号:", "EOL Glyph:"));
                    ui.horizontal(|ui| {
                        if ui
                            .add(
                                egui::TextEdit::singleline(&mut self.settings_dialog.eol_char_buf)
                                    .desired_width(40.0),
                            )
                            .changed()
                            && let Some(ch) = self.settings_dialog.eol_char_buf.chars().next()
                        {
                            self.settings_dialog.draft_config.invisibles.eol = ch;
                        }
                        Self::nowrap_label(
                            ui,
                            egui::RichText::new(tr("（例: $ や ↵）", "(e.g. $ or ↵)"))
                                .color(pal.fg_dimmed),
                        );
                    });
                    ui.end_row();
                });
        });

        ui.add_space(8.0);
        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new(tr("【表示の見分け方と活用ヒント】", "Tips & Highlights")).strong());
            ui.label(
                egui::RichText::new(tr(
                    "• 全角スペース（U+3000）は誤混入防止のため、2マス幅・ワインレッド背景で強調表示されます。",
                    "• Full-width spaces (U+3000) are highlighted across 2 cells to prevent accidental insertion.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
            ui.label(
                egui::RichText::new(tr(
                    "• タブ文字は先頭記号＋継続線として描画されるため、タブと半角スペースの混在インデントを容易に判別できます。",
                    "• Tabs render with a leader glyph and dashes so mixed indentation stands out immediately.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
            ui.label(
                egui::RichText::new(tr(
                    "• 半角スペース・改行記号を 1 文字に抑えることで、等幅グリッドの桁位置を崩さず可視化できます。",
                    "• Keep space and EOL markers to a single character to preserve strict monospace alignment.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
            ui.label(
                egui::RichText::new(tr(
                    "• 行末の不要な空白を自動整理したい場合は「4. 入力・編集」の保存時行末空白削除（:set trim）も併用できます。",
                    "• Pair with \"Trim trailing whitespace on save\" (:set trim) under 4. Editing.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
        });
    }
}
