//! 設定ダイアログ前半カテゴリ（1. 一般 / 2. 表示・外観 / 3. 不可視文字）描画モジュール。

use eframe::egui;
use vivivi_app::theme::Theme;

use super::super::ViviviGuiApp;

impl ViviviGuiApp {
    /// 1-1. 一般 (General): 基本・エンコーディング
    pub(super) fn render_category_general_basic(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        super::super::panels::ui_icons::ui_icon_heading(
            ui,
            super::super::panels::ui_icons::UiIcon::Gear,
            "1. 一般設定 — 基本・エンコーディング",
        );
        ui.label(
            egui::RichText::new(
                "新規作成時の文字コード・改行コード、クリップボード同期、表示言語、復旧保護を設定します。",
            )
            .color(pal.fg_dimmed),
        );
        ui.separator();

        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new("【文字コード・改行・言語】").strong());
            egui::Grid::new("general_grid")
                .num_columns(2)
                .spacing([24.0, 8.0])
                .show(ui, |ui| {
                    Self::nowrap_label(ui, "デフォルト文字コード (Encoding):");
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

                    Self::nowrap_label(ui, "デフォルト改行形式 (Fileformat):");
                    egui::ComboBox::from_id_salt("general_ff")
                        .selected_text(
                            match self
                                .settings_dialog
                                .draft_config
                                .general
                                .default_fileformat
                                .as_str()
                            {
                                "dos" => "Windows (CRLF / dos)",
                                _ => "Unix / Linux / macOS (LF / unix)",
                            },
                        )
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.settings_dialog.draft_config.general.default_fileformat,
                                "unix".to_string(),
                                "Unix / Linux / macOS (LF / unix)",
                            );
                            ui.selectable_value(
                                &mut self.settings_dialog.draft_config.general.default_fileformat,
                                "dos".to_string(),
                                "Windows (CRLF / dos)",
                            );
                        });
                    ui.end_row();

                    Self::nowrap_label(ui, "メニュー表示言語 (Menu Language):");
                    egui::ComboBox::from_id_salt("general_menu_language")
                        .selected_text(
                            match self
                                .settings_dialog
                                .draft_config
                                .general
                                .menu_language
                                .as_str()
                            {
                                "en" => "English (英語)",
                                _ => "日本語 (Japanese)",
                            },
                        )
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.settings_dialog.draft_config.general.menu_language,
                                "ja".to_string(),
                                "日本語 (Japanese)",
                            );
                            ui.selectable_value(
                                &mut self.settings_dialog.draft_config.general.menu_language,
                                "en".to_string(),
                                "English (英語)",
                            );
                        });
                    ui.end_row();
                });
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(
                    "• 既存ファイルを開く際は文字コード・改行を自動判別し、保存時も元の形式を維持します。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
            ui.label(
                egui::RichText::new(
                    "• 上記の既定値は新規バッファ作成時や判別不能時（空ファイル等）に使用されます。変更は :set fenc=... / :set ff=... でも一時切替可能です。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
        });

        ui.add_space(8.0);
        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new("【クリップボード連携】").strong());
            egui::Grid::new("general_clipboard_grid")
                .num_columns(2)
                .spacing([24.0, 8.0])
                .show(ui, |ui| {
                    Self::nowrap_label(ui, "クリップボード同期 (Clipboard):");
                    egui::ComboBox::from_id_salt("general_clipboard")
                        .selected_text(
                            match self.settings_dialog.draft_config.general.clipboard.as_str() {
                                "unnamed" => "unnamed (* レジスタ同期)",
                                "unnamedplus" => "unnamedplus (+ レジスタ同期)",
                                _ => "none (同期無効 / 内部独立)",
                            },
                        )
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.settings_dialog.draft_config.general.clipboard,
                                "none".to_string(),
                                "none (同期無効 / 内部独立)",
                            );
                            ui.selectable_value(
                                &mut self.settings_dialog.draft_config.general.clipboard,
                                "unnamed".to_string(),
                                "unnamed (* レジスタ同期)",
                            );
                            ui.selectable_value(
                                &mut self.settings_dialog.draft_config.general.clipboard,
                                "unnamedplus".to_string(),
                                "unnamedplus (+ レジスタ同期)",
                            );
                        });
                    ui.end_row();
                });
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(
                    "• none: 通常の y / p は内部レジスタのみで完結し、\"+y / \"*p 等の明示指定時のみ OS クリップボードを使います。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
            ui.label(
                egui::RichText::new(
                    "• unnamed / unnamedplus: 無名レジスタ（通常の y / d / p）を OS クリップボードと双方向同期します（:set cb=unnamed でも切替可）。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
        });

        ui.add_space(8.0);
        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new("【安全保護・クラッシュ復旧】").strong());
            ui.checkbox(
                &mut self.settings_dialog.draft_config.general.crash_recovery,
                "異常終了・クラッシュ時の自動スワップ保存 (:recover 有効化)",
            );
            ui.label(
                egui::RichText::new(
                    "  ※ 20打鍵ごとおよび Normal モード復帰時に .<ファイル名>.swp を自動保存します。次回起動時に未整理スワップを検出すると :recover で未保存データを復旧できます。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
            ui.add_space(2.0);
            ui.label(
                egui::RichText::new(
                    "  ※ 設定ファイルの保存先: %USERPROFILE%\\.vivivi\\config.toml（:mkvivivirc で保存、:source で再読込）",
                )
                .small()
                .color(pal.fg_dimmed),
            );
        });
    }

    /// 1-2. 一般 (General): 更新・OS連携
    pub(super) fn render_category_general_update_os(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        super::super::panels::ui_icons::ui_icon_heading(
            ui,
            super::super::panels::ui_icons::UiIcon::Gear,
            "1. 一般設定 — 更新・OS連携",
        );
        ui.label(
            egui::RichText::new(
                "自動アップデート確認の頻度・対象チャネル、および Windows エクスプローラー連携を設定します。",
            )
            .color(pal.fg_dimmed),
        );
        ui.separator();

        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new("【アップデート確認】").strong());
            ui.checkbox(
                &mut self.settings_dialog.draft_config.general.check_update,
                "起動時の更新確認 (Check for Updates)",
            );
            ui.label(
                egui::RichText::new(
                    "  ※ 起動時にバックグラウンドで GitHub Releases の新版を確認します（オフライン時は静かにスキップ）。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
            ui.checkbox(
                &mut self.settings_dialog.draft_config.general.update_prerelease,
                "プレリリース版 (alpha / beta / rc) も更新対象に含める",
            );

            ui.add_space(4.0);
            egui::Grid::new("general_update_grid")
                .num_columns(2)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    Self::nowrap_label(ui, "自動更新チェック間隔:");
                    let interval = self
                        .settings_dialog
                        .draft_config
                        .general
                        .update_check_interval_hours;
                    let interval_label = match interval {
                        0 => "毎回起動時に確認 (0時間)",
                        24 => "1日1回 (24時間)",
                        168 => "1週間ごと (168時間)",
                        _ => "カスタム間隔",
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
                                "毎回起動時に確認 (0時間)",
                            );
                            ui.selectable_value(
                                &mut self
                                    .settings_dialog
                                    .draft_config
                                    .general
                                    .update_check_interval_hours,
                                24,
                                "1日1回 (24時間)",
                            );
                            ui.selectable_value(
                                &mut self
                                    .settings_dialog
                                    .draft_config
                                    .general
                                    .update_check_interval_hours,
                                168,
                                "1週間ごと (168時間)",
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
                    Self::nowrap_label(
                        ui,
                        egui::RichText::new(format!("スキップ中のバージョン: v{skipped}"))
                            .color(pal.fg_dimmed),
                    );
                    if ui.button("スキップ解除").clicked() {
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
                    "今すぐ更新を確認 (:checkupdate)",
                )
                .clicked()
                {
                    self.core.status_message = Some("🔄 アップデートを確認中...".to_string());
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
                            Self::nowrap_label(
                                ui,
                                egui::RichText::new(format!("v{} が利用可能です", rel.version))
                                    .color(pal.accent_cyan)
                                    .strong(),
                            );
                        });
                        if super::super::panels::ui_icons::ui_icon_button(
                            ui,
                            super::super::panels::ui_icons::UiIcon::Download,
                            "ダウンロード",
                        )
                        .clicked()
                        {
                            self.core.download_update();
                        }
                        if super::super::panels::ui_icons::ui_icon_button(
                            ui,
                            super::super::panels::ui_icons::UiIcon::ExternalLink,
                            "リリースページ",
                        )
                        .clicked()
                            && let Err(e) = self.core.open_release_page()
                        {
                            self.core.status_message = Some(e);
                        }
                        if super::super::panels::ui_icons::ui_icon_button(
                            ui,
                            super::super::panels::ui_icons::UiIcon::SkipForward,
                            "スキップ",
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
                            format!("ダウンロード中... {pct}%")
                        } else {
                            "ダウンロード中...".to_string()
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
                            "キャンセル",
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
                            Self::nowrap_label(
                                ui,
                                egui::RichText::new(format!("v{} 準備完了", release.version))
                                    .color(pal.accent_green)
                                    .strong(),
                            );
                        });
                        if ui.button("反映して再起動").clicked()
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
                                egui::RichText::new("最新バージョンを利用中です")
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
                                egui::RichText::new("照会中...").color(pal.accent_blue),
                            );
                        });
                    }
                    moult_update::UpdateStatus::Failed(_) => {
                        if super::super::panels::ui_icons::ui_icon_button(
                            ui,
                            super::super::panels::ui_icons::UiIcon::ExternalLink,
                            "手動ダウンロード",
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

            // 長いネットワーク/TLS エラー文は別行で確実に折り返し表示し、ウィンドウ幅の拡張を防止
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
                egui::RichText::new(
                    "  ※ チェック結果キャッシュ: %USERPROFILE%\\.vivivi\\cache\\update_check.json",
                )
                .small()
                .color(pal.fg_dimmed),
            );
        });

        ui.add_space(8.0);
        if crate::shell_integration::is_supported() {
            ui.group(|ui| {
                ui.set_min_width(ui.available_width());
                ui.label(egui::RichText::new("【Windows エクスプローラー連携】").strong());
                ui.checkbox(
                    &mut self
                        .settings_dialog
                        .shell_integration_draft
                        .open_file_context_menu,
                    "ファイルの右クリック（「Vivivi で開く」＆「プログラムから開く」）に追加",
                );
                ui.checkbox(
                    &mut self
                        .settings_dialog
                        .shell_integration_draft
                        .open_folder_context_menu,
                    "フォルダの右クリックメニューに「Vivivi で開く」を追加",
                );
                ui.checkbox(
                    &mut self.settings_dialog.shell_integration_draft.send_to_menu,
                    "「送る (SendTo)」メニューに Vivivi を追加（複数ファイル一括対応）",
                );
                ui.add_space(2.0);
                ui.label(
                    egui::RichText::new(
                        "  ※ 管理者権限不要（HKCU ユーザー領域へ登録）。「適用」または「保存して閉じる」で反映されます。",
                    )
                    .color(pal.fg_dimmed)
                    .small(),
                );
            });
        } else {
            ui.label(
                egui::RichText::new("※ Windows エクスプローラー連携は Windows 環境専用機能です。")
                    .small()
                    .color(pal.fg_dimmed),
            );
        }
    }

    /// 2-1. 表示・外観 (Appearance): テーマ・表示オプション
    pub(super) fn render_category_appearance_theme(
        &mut self,
        ui: &mut egui::Ui,
        _ctx: &egui::Context,
    ) {
        let pal = self.palette();
        super::super::panels::ui_icons::ui_icon_heading(
            ui,
            super::super::panels::ui_icons::UiIcon::Sliders,
            "2. 表示・外観 — テーマ・表示オプション",
        );
        ui.label(
            egui::RichText::new(
                "カラーテーマの選択およびエディタ本文の行番号・ルーラー・折り返し・変更マーカーを設定します。",
            )
            .color(pal.fg_dimmed),
        );
        ui.separator();

        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new("【カラーテーマ】").strong());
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
                    Self::nowrap_label(ui, "カラーテーマ (Color Theme):");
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
                                    item_theme.display_description()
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
                    ("背景", preview_theme.ui.bg_editor),
                    ("文字", preview_theme.ui.fg_text),
                    ("予約語", preview_theme.syntax.keyword),
                    ("文字列", preview_theme.syntax.string),
                    ("コメント", preview_theme.syntax.comment),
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
                        preview_theme.display_description()
                    ))
                    .small()
                    .color(pal.fg_dimmed),
                );
            });
            ui.add_space(3.0);
            ui.label(
                egui::RichText::new(
                    "  ※ %USERPROFILE%\\.vivivi\\themes\\<名前>.toml に自作テーマを置くと自動で一覧に追加されます（:colorscheme <名前> で即時切替、詳細は :help theme）。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
        });

        ui.add_space(8.0);
        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new("【本文表示オプション】").strong());
            ui.checkbox(
                &mut self.settings_dialog.draft_config.appearance.line_number,
                "行番号を表示する (Line Numbers / :set number)",
            );
            ui.label(
                egui::RichText::new("  ※ 左ガターに絶対行番号を表示します（:set nonu で非表示）。")
                    .small()
                    .color(pal.fg_dimmed),
            );
            ui.checkbox(
                &mut self.settings_dialog.draft_config.appearance.relative_number,
                "相対行番号を表示する (Relative Numbers / :set relativenumber)",
            );
            ui.label(
                egui::RichText::new(
                    "  ※ カーソル行からの距離を表示し、5j / 12k などの移動量を即座に把握できます。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
            ui.checkbox(
                &mut self.settings_dialog.draft_config.appearance.ruler,
                "上部桁ルーラーを表示する (Ruler / :set ruler)",
            );
            ui.label(
                egui::RichText::new(
                    "  ※ 本文上端に列目盛りを表示し、桁揃えや固定長データの確認に便利です。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
            ui.checkbox(
                &mut self.settings_dialog.draft_config.appearance.wrap,
                "画面端で折り返す (Word Wrap / :set wrap)",
            );
            ui.label(
                egui::RichText::new(
                    "  ※ OFF（:set nowrap）にすると長い行を折り返さず横スクロールで表示します。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
            ui.checkbox(
                &mut self.settings_dialog.draft_config.appearance.gutter_markers,
                "変更行ガター強調を表示する (Change Markers: 黄=未保存, 緑=保存済)",
            );
            ui.label(
                egui::RichText::new(
                    "  ※ 開いてから編集した行をガター左端のカラーバーで一目で判別できます。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
        });
    }

    /// 2-2. 表示・外観 (Appearance): GUI・フォント・アイコン
    pub(super) fn render_category_appearance_gui(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        super::super::panels::ui_icons::ui_icon_heading(
            ui,
            super::super::panels::ui_icons::UiIcon::Sliders,
            "2. 表示・外観 — GUI・フォント・アイコン",
        );
        ui.label(
            egui::RichText::new(
                "カーソル形状・フォントサイズ・行間・ミニマップ・ファイルアイコンテーマ（GUI 版専用）を設定します。",
            )
            .color(pal.fg_dimmed),
        );
        ui.separator();

        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new("【カーソル・タイポグラフィ】").strong());
            ui.spacing_mut().slider_width = 180.0;
            egui::Grid::new("gui_appearance_grid")
                .num_columns(2)
                .spacing([24.0, 8.0])
                .show(ui, |ui| {
                    Self::nowrap_label(ui, "カーソル形状 (Cursor Shape):");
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
                                shape.label(),
                            );
                        }
                    });
                    ui.end_row();

                    Self::nowrap_label(ui, "カーソル角丸 (Corner Radius):");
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
                            egui::RichText::new("（0.0px = 直角）").color(pal.fg_dimmed),
                        );
                    });
                    ui.end_row();

                    Self::nowrap_label(ui, "フォントサイズ (Font Size):");
                    ui.add(
                        egui::Slider::new(
                            &mut self.settings_dialog.draft_config.appearance.gui.font_size,
                            10.0..=28.0,
                        )
                        .text("pt"),
                    );
                    ui.end_row();

                    Self::nowrap_label(ui, "行間倍率 (Line Height):");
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

                    Self::nowrap_label(ui, "ミニマップ幅 (Minimap Width):");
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
                egui::RichText::new(
                    "  ※ Auto は Normal/Visual=ブロック、Insert=縦棒、Replace=下線へ自動切替します。:set cursor_shape=<値> でも変更できます。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
            ui.label(
                egui::RichText::new(
                    "  ※ フォントは PlemolJP 等の等幅フォントを自動検出し、全角・半角を 2:1 で厳密整列します。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
        });

        ui.add_space(8.0);
        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new("【ファイルアイコン・補助パネル】").strong());
            egui::Grid::new("gui_icon_theme_grid")
                .num_columns(2)
                .spacing([24.0, 8.0])
                .show(ui, |ui| {
                    Self::nowrap_label(ui, "ファイルアイコンテーマ:");
                    {
                        let current_icon_theme =
                            &mut self.settings_dialog.draft_config.appearance.gui.icon_theme;
                        egui::ComboBox::from_id_salt("settings_icon_theme_combo")
                            .selected_text(current_icon_theme.label())
                            .width(240.0)
                            .show_ui(ui, |ui| {
                                for theme in vivivi_app::config::IconTheme::ALL {
                                    ui.selectable_value(current_icon_theme, theme, theme.label());
                                }
                            });
                    }
                    ui.end_row();
                });

            // 選択中アイコンテーマの実機ライブプレビュー
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("プレビュー:")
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
                "ミニマップを表示する (Show Minimap)",
            );
            ui.label(
                egui::RichText::new("  ※ 右端にコード全体の縮小図を表示し、クリック・ドラッグで高速ジャンプできます（:set minimap / nominimap）。")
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
                "ファイルツリーのフォルダ配下ファイル数を表示する (Show Folder File Count)",
            );
            ui.label(
                egui::RichText::new("  ※ サイドバーのフォルダ右端に配下の総ファイル数をバッジ表示します（target / .git 等は除外）。")
                    .small()
                    .color(pal.fg_dimmed),
            );
        });
    }

    /// 3. 不可視文字・空白 (Invisibles)
    pub(super) fn render_category_invisibles(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        super::super::panels::ui_icons::ui_icon_heading(
            ui,
            super::super::panels::ui_icons::UiIcon::Eye,
            "3. 不可視文字・空白設定 (Invisibles)",
        );
        ui.label(
            egui::RichText::new(
                "全角スペース、半角スペース、タブ文字、改行記号の可視化と表示記号を設定します。",
            )
            .color(pal.fg_dimmed),
        );
        ui.separator();

        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new("【可視化と表示記号】").strong());
            ui.checkbox(
                &mut self.settings_dialog.draft_config.invisibles.enabled,
                "不可視文字の可視化を有効にする (:set list)",
            );
            ui.label(
                egui::RichText::new(
                    "  ※ セッション中に一時切替したい場合は :set list（表示）/ :set nolist（非表示）を使えます。",
                )
                .small()
                .color(pal.fg_dimmed),
            );

            ui.add_space(8.0);
            egui::Grid::new("invisibles_grid")
                .num_columns(2)
                .spacing([24.0, 10.0])
                .show(ui, |ui| {
                    Self::nowrap_label(ui, "全角スペース記号:");
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(
                                &mut self.settings_dialog.draft_config.invisibles.zenkaku_space,
                            )
                            .desired_width(60.0),
                        );
                        Self::nowrap_label(
                            ui,
                            egui::RichText::new("（例: □ や ␣）").color(pal.fg_dimmed),
                        );
                    });
                    ui.end_row();

                    Self::nowrap_label(ui, "半角スペース記号:");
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
                            egui::RichText::new("（例: · や 空白）").color(pal.fg_dimmed),
                        );
                    });
                    ui.end_row();

                    Self::nowrap_label(ui, "タブ文字記号 (Tab):");
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(
                                &mut self.settings_dialog.draft_config.invisibles.tab,
                            )
                            .desired_width(60.0),
                        );
                        Self::nowrap_label(
                            ui,
                            egui::RichText::new("（例: ▸--- や >---）").color(pal.fg_dimmed),
                        );
                    });
                    ui.end_row();

                    Self::nowrap_label(ui, "改行記号 (EOL):");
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
                            egui::RichText::new("（例: $ や ↵）").color(pal.fg_dimmed),
                        );
                    });
                    ui.end_row();
                });
        });

        ui.add_space(8.0);
        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new("【表示の見分け方と活用ヒント】").strong());
            ui.label(
                egui::RichText::new(
                    "• 全角スペース（U+3000）は誤混入防止のため、2マス幅・ワインレッド背景で強調表示されます。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
            ui.label(
                egui::RichText::new(
                    "• タブ文字は先頭記号＋継続線として描画されるため、タブと半角スペースの混在インデントを容易に判別できます。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
            ui.label(
                egui::RichText::new(
                    "• 半角スペース・改行記号を 1 文字に抑えることで、等幅グリッドの桁位置を崩さず可視化できます。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
            ui.label(
                egui::RichText::new(
                    "• 行末の不要な空白を自動整理したい場合は「4. 入力・編集」の保存時行末空白削除（:set trim）も併用できます。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
        });
    }
}
