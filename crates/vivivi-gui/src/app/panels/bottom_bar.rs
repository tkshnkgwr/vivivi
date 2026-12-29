//! 下部ステータスバー ＆ 最下段コマンドライン描画モジュール。

use eframe::egui;
use egui::{CornerRadius, Frame, Margin};
use vivivi_vi::ViMode;

use super::super::ViviviGuiApp;

impl ViviviGuiApp {
    /// 3. ステータスバー ＆ 最下段コマンドラインの描画（`TextEdit` 不使用）
    pub fn render_bottom_panel(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        egui::Panel::bottom("bottom_status_panel")
            .frame(Frame::NONE.fill(pal.bg_panel))
            .show(ui, |ui| {
                // 上段: ステータスライン
                Frame::NONE
                    .fill(pal.bg_statusline)
                    .inner_margin(Margin::symmetric(8, 3))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            self.render_status_left_badges(ui, &pal);
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    self.render_status_update_badge(ui, &pal);
                                    self.render_status_right_meta(ui, &pal);
                                },
                            );
                        });
                    });

                // 下段: 最下段コマンドライン / メッセージ表示行
                self.render_bottom_cmdline(ui, &pal);
            });
    }

    /// ステータスライン左側のモード・機能バッジ・ファイル名・Git ブランチサマリーを描画します。
    fn render_status_left_badges(&mut self, ui: &mut egui::Ui, pal: &crate::theme::GuiPalette) {
        let mode = self.core.mode();
        let (badge_bg, badge_fg) = self.mode_badge_color(mode);
        let mode_name = format!(" {} ", mode.name());

        Frame::NONE
            .fill(badge_bg)
            .corner_radius(CornerRadius::same(2))
            .inner_margin(Margin::symmetric(6, 2))
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new(mode_name)
                        .color(badge_fg)
                        .strong()
                        .size(11.0),
                );
            });

        if self.core.keisen_mode.is_active {
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("[KEISEN]")
                    .color(pal.accent_cyan)
                    .strong()
                    .size(11.0),
            );
        }

        if self.core.is_read_only {
            ui.add_space(4.0);
            super::ui_icons::ui_icon(ui, super::ui_icons::UiIcon::Lock, 11.0, pal.accent_red);
            ui.label(
                egui::RichText::new("[RO]")
                    .color(pal.accent_red)
                    .strong()
                    .size(11.0),
            );
        }

        if self.core.is_csv_active {
            let badge = if self.core.csv_mode.options.delimiter == vivivi_modes::Delimiter::Tab {
                "[TSV]"
            } else {
                "[CSV]"
            };
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(badge)
                    .color(pal.accent_green)
                    .strong()
                    .size(11.0),
            );
        }

        if self.core.is_large_file_mode {
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("[LargeFile]")
                    .color(pal.accent_yellow)
                    .strong()
                    .size(11.0),
            );
        }

        if self.core.is_hex_mode {
            ui.add_space(4.0);
            let hex_text = if let Some(doc) = &self.core.hex_doc {
                let b = doc.get_byte(self.core.hex_cursor.offset).unwrap_or(0);
                let ch_repr = if (0x20..=0x7E).contains(&b) {
                    (b as char).to_string()
                } else {
                    ".".to_string()
                };
                format!(
                    "[HEX: 0x{:08x}/0x{:08x} 0x{:02x} '{}']",
                    self.core.hex_cursor.offset,
                    doc.len(),
                    b,
                    ch_repr
                )
            } else {
                "[HEX]".to_string()
            };
            ui.label(
                egui::RichText::new(hex_text)
                    .color(pal.accent_yellow)
                    .strong()
                    .size(11.0),
            );
        }

        if let Some(ref mgr) = self.core.lsp_manager
            && mgr.is_running()
        {
            let sname = mgr.server_name().unwrap_or("LSP");
            let (errs, warns) = if let Some(ref path) = self.core.file_path {
                let uri = vivivi_app::tui::app::path_to_file_uri(path);
                let diags = mgr.get_diagnostics(&uri).unwrap_or(&[]);
                let e = diags
                    .iter()
                    .filter(|d| d.severity == Some(vivivi_modes::lsp::DiagnosticSeverity::Error))
                    .count();
                let w = diags
                    .iter()
                    .filter(|d| d.severity == Some(vivivi_modes::lsp::DiagnosticSeverity::Warning))
                    .count();
                (e, w)
            } else {
                (0, 0)
            };
            let lsp_text = if errs > 0 || warns > 0 {
                format!("[{sname} E:{errs} W:{warns}]")
            } else {
                format!("[{sname}]")
            };
            let lsp_color = if errs > 0 {
                pal.accent_red
            } else if warns > 0 {
                pal.accent_yellow
            } else {
                pal.accent_cyan
            };
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(lsp_text)
                    .color(lsp_color)
                    .strong()
                    .size(11.0),
            );
        }

        if self.core.is_recording_macro {
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("[REC]")
                    .color(pal.accent_red)
                    .strong()
                    .size(11.0),
            );
        }

        ui.add_space(6.0);

        let file_name = self
            .core
            .file_path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("[No Name]");

        let dirty_badge = if self.core.buffer.is_modified() {
            " [+]"
        } else {
            ""
        };
        ui.label(
            egui::RichText::new(format!("{}{}", file_name, dirty_badge))
                .color(pal.fg_text)
                .strong(),
        );

        if let Some(ref snap) = self.core.git_snapshot {
            ui.add_space(6.0);
            let sum = self.core.git_diff_summary;
            let git_label = if sum.added > 0 || sum.deleted > 0 {
                format!("{} (+{} -{})", snap.branch, sum.added, sum.deleted)
            } else {
                snap.branch.clone()
            };
            let git_color = if sum.added > 0 || sum.deleted > 0 {
                pal.accent_yellow
            } else {
                pal.accent_purple
            };
            let resp = ui
                .horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    super::ui_icons::ui_icon(
                        ui,
                        super::ui_icons::UiIcon::GitBranch,
                        12.0,
                        git_color,
                    );
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(git_label).color(git_color).size(11.0),
                        )
                        .selectable(false)
                        .sense(egui::Sense::click()),
                    )
                })
                .inner
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(self.tr(
                    "クリックで現在位置の Git Hunk Diff を表示 (:gitdiff)",
                    "Click to show Git Hunk Diff here (:gitdiff)",
                ));
            if resp.clicked() {
                self.core.open_git_hunk_popup();
            }
        }
    }

    /// ステータスライン右側の自動アップデートバッジ (`moult-update`) を描画します。
    fn render_status_update_badge(&mut self, ui: &mut egui::Ui, pal: &crate::theme::GuiPalette) {
        let is_ja = self.is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        // 自動アップデートバッジ (moult-update)
        match self.core.update_status() {
            moult_update::UpdateStatus::Checking => {
                super::ui_icons::ui_icon(ui, super::ui_icons::UiIcon::Sync, 11.0, pal.fg_dimmed);
                ui.label(
                    egui::RichText::new(tr("更新確認中...", "Checking updates..."))
                        .color(pal.fg_dimmed)
                        .size(11.0),
                );
                ui.separator();
            }
            moult_update::UpdateStatus::UpdateAvailable(ref rel) => {
                let label = if is_ja {
                    format!("v{} 利用可能", rel.version)
                } else {
                    format!("v{} available", rel.version)
                };
                let base_hover = tr(
                    "クリック: ダウンロード / 右クリック: メニュー",
                    "Click: download / Right-click: menu",
                );
                let hover_text = if rel.body.trim().is_empty() {
                    base_hover.to_string()
                } else {
                    let preview: String = rel.body.trim().chars().take(180).collect();
                    format!("{base_hover}\n\n{preview}")
                };
                let resp = super::ui_icons::ui_icon_button_colored(
                    ui,
                    super::ui_icons::UiIcon::ArrowUp,
                    &label,
                    Some(pal.accent_cyan),
                    Some(pal.bg_panel),
                )
                .on_hover_text(hover_text);
                if resp.clicked() {
                    self.core.download_update();
                }
                resp.context_menu(|ui| {
                    if super::ui_icons::ui_icon_button(
                        ui,
                        super::ui_icons::UiIcon::Download,
                        tr("ダウンロード開始", "Download Update"),
                    )
                    .clicked()
                    {
                        self.core.download_update();
                        ui.close();
                    }
                    if super::ui_icons::ui_icon_button(
                        ui,
                        super::ui_icons::UiIcon::ExternalLink,
                        tr("リリースページを開く", "Open Release Page"),
                    )
                    .clicked()
                    {
                        if let Err(e) = self.core.open_release_page() {
                            self.core.status_message = Some(e);
                        }
                        ui.close();
                    }
                    if super::ui_icons::ui_icon_button(
                        ui,
                        super::ui_icons::UiIcon::SkipForward,
                        tr("このバージョンをスキップ", "Skip This Version"),
                    )
                    .clicked()
                    {
                        if let Err(e) = self.core.skip_available_update() {
                            self.core.status_message = Some(e);
                        }
                        ui.close();
                    }
                });
                ui.separator();
            }
            moult_update::UpdateStatus::Downloading { downloaded, total } => {
                let text = if let Some(tot) = total {
                    let pct = downloaded.saturating_mul(100).checked_div(tot).unwrap_or(0);
                    if is_ja {
                        format!("DL中... {pct}%")
                    } else {
                        format!("Downloading... {pct}%")
                    }
                } else {
                    tr("DL中...", "Downloading...").to_string()
                };
                if super::ui_icons::ui_icon_button(ui, super::ui_icons::UiIcon::Close, "")
                    .on_hover_text(tr("ダウンロードをキャンセル", "Cancel download"))
                    .clicked()
                {
                    self.core.cancel_update_download();
                }
                super::ui_icons::ui_icon(
                    ui,
                    super::ui_icons::UiIcon::Sync,
                    11.0,
                    pal.accent_yellow,
                );
                ui.label(
                    egui::RichText::new(text)
                        .color(pal.accent_yellow)
                        .size(11.0),
                );
                ui.separator();
            }
            moult_update::UpdateStatus::ReadyToApply { ref release, .. } => {
                let label = if is_ja {
                    format!("v{} 準備完了 [再起動]", release.version)
                } else {
                    format!("v{} ready [Restart]", release.version)
                };
                if super::ui_icons::ui_icon_button_colored(
                    ui,
                    super::ui_icons::UiIcon::CheckCircle,
                    &label,
                    Some(pal.accent_green),
                    Some(pal.bg_panel),
                )
                .on_hover_text(tr(
                    "クリックして新バージョンを反映し再起動",
                    "Click to apply the update and restart",
                ))
                .clicked()
                    && let Err(e) = self.core.apply_update_and_restart()
                {
                    self.core.status_message = Some(e);
                }
                ui.separator();
            }
            moult_update::UpdateStatus::Failed(ref err) => {
                let resp = super::ui_icons::ui_icon_button_colored(
                    ui,
                    super::ui_icons::UiIcon::AlertTriangle,
                    tr("更新エラー", "Update error"),
                    Some(pal.accent_red),
                    Some(pal.bg_panel),
                )
                .on_hover_text(if is_ja {
                    format!("アップデートエラー: {err}\n(右クリックで手動ダウンロードページを開く)")
                } else {
                    format!("Update error: {err}\n(Right-click to open manual download page)")
                });
                if resp.clicked() {
                    self.core.status_message = Some(if is_ja {
                        format!("アップデートエラー: {err}")
                    } else {
                        format!("Update error: {err}")
                    });
                }
                resp.context_menu(|ui| {
                    if super::ui_icons::ui_icon_button(
                        ui,
                        super::ui_icons::UiIcon::ExternalLink,
                        tr("手動ダウンロードページを開く", "Open Download Page"),
                    )
                    .clicked()
                    {
                        if let Err(e) = self.core.open_release_page() {
                            self.core.status_message = Some(e);
                        }
                        ui.close();
                    }
                    if super::ui_icons::ui_icon_button(
                        ui,
                        super::ui_icons::UiIcon::Refresh,
                        tr("再確認 (:checkupdate)", "Retry (:checkupdate)"),
                    )
                    .clicked()
                    {
                        self.core.status_message = Some(
                            self.tr("🔄 アップデートを確認中...", "Checking for updates...")
                                .to_string(),
                        );
                        self.core.check_for_updates(true);
                        ui.close();
                    }
                });
                ui.separator();
            }
            _ => {}
        }
    }

    /// ステータスライン右側の言語・改行・文字コード・カーソル位置を描画します。
    fn render_status_right_meta(&self, ui: &mut egui::Ui, pal: &crate::theme::GuiPalette) {
        let lang_str = match self.core.syntax_lang {
            vivivi_modes::SyntaxLang::PlainText => "Text",
            vivivi_modes::SyntaxLang::Rust => "Rust",
            vivivi_modes::SyntaxLang::Cpp => "C/C++",
            vivivi_modes::SyntaxLang::Python => "Python",
            vivivi_modes::SyntaxLang::JavaScript => "JS/TS",
            vivivi_modes::SyntaxLang::Json => "JSON",
            vivivi_modes::SyntaxLang::Markdown => "Markdown",
            vivivi_modes::SyntaxLang::Sql => "SQL",
            vivivi_modes::SyntaxLang::PlSql => "PL/SQL",
            vivivi_modes::SyntaxLang::Java => "Java",
            vivivi_modes::SyntaxLang::Html => "HTML",
            vivivi_modes::SyntaxLang::Bash => "Bash",
            vivivi_modes::SyntaxLang::Go => "Go",
            vivivi_modes::SyntaxLang::Ruby => "Ruby",
            vivivi_modes::SyntaxLang::Toml => "TOML",
            vivivi_modes::SyntaxLang::PowerShell => "PowerShell",
            vivivi_modes::SyntaxLang::Yaml => "YAML",
            vivivi_modes::SyntaxLang::Xml => "XML",
            vivivi_modes::SyntaxLang::Batch => "Batch",
            vivivi_modes::SyntaxLang::Hosts => "Hosts",
            vivivi_modes::SyntaxLang::Cron => "Cron",
        };
        ui.label(
            egui::RichText::new(lang_str)
                .color(pal.fg_dimmed)
                .size(11.0),
        );
        ui.separator();

        let nl_name = format!("[{}]", self.core.newline.name());
        ui.label(egui::RichText::new(nl_name).color(pal.fg_dimmed).size(11.0));

        let enc_name = format!("[{}]", self.core.encoding.name());
        ui.label(
            egui::RichText::new(enc_name)
                .color(pal.fg_dimmed)
                .size(11.0),
        );
        ui.separator();

        let cursor = self.core.cursor_pos();
        let total_lines = self.core.buffer.line_count();
        let percent = cursor
            .line
            .saturating_add(1)
            .saturating_mul(100)
            .checked_div(total_lines)
            .unwrap_or(100);
        let pos_str = format!(
            "Ln {}, Col {} ({percent}%)",
            cursor.line.saturating_add(1),
            cursor.col.saturating_add(1)
        );
        ui.label(
            egui::RichText::new(pos_str)
                .color(pal.fg_text)
                .strong()
                .size(11.0),
        );
    }

    /// 最下段コマンドライン / メッセージ表示行を描画します（共通 `App` コアのパーサーバッファを直接描画）。
    fn render_bottom_cmdline(&mut self, ui: &mut egui::Ui, pal: &crate::theme::GuiPalette) {
        Frame::NONE
            .fill(pal.bg_panel)
            .inner_margin(Margin::symmetric(8, 3))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if self.core.is_migemo_search {
                        let resp = ui.label(
                            egui::RichText::new(format!(
                                "g/{}{}",
                                self.core.migemo_query, self.ime_preedit
                            ))
                            .color(pal.accent_yellow)
                            .family(egui::FontFamily::Monospace),
                        );
                        let c_rect = egui::Rect::from_min_size(
                            egui::Pos2::new(resp.rect.right() + 1.0, resp.rect.top() + 1.0),
                            egui::Vec2::new(2.0, (resp.rect.height() - 2.0).max(12.0)),
                        );
                        ui.painter().rect_filled(c_rect, 0.0, pal.accent_yellow);
                        self.last_cmdline_cursor_rect = Some(c_rect);
                    } else if self.core.mode() == ViMode::CommandLine {
                        let cmd_str = self
                            .core
                            .vi
                            .parser()
                            .command_line_buffer()
                            .map(|(prefix, buf)| format!("{prefix}{buf}{}", self.ime_preedit))
                            .unwrap_or_else(|| ":".to_string());
                        let resp = ui.label(
                            egui::RichText::new(cmd_str)
                                .color(pal.fg_text)
                                .family(egui::FontFamily::Monospace),
                        );
                        let c_rect = egui::Rect::from_min_size(
                            egui::Pos2::new(resp.rect.right() + 1.0, resp.rect.top() + 1.0),
                            egui::Vec2::new(2.0, (resp.rect.height() - 2.0).max(12.0)),
                        );
                        ui.painter().rect_filled(c_rect, 0.0, pal.fg_text);
                        self.last_cmdline_cursor_rect = Some(c_rect);
                    } else if let Some(ref msg) = self.core.status_message {
                        self.last_cmdline_cursor_rect = None;
                        let is_err = vivivi_app::is_error_status_message(msg);
                        let color = if is_err { pal.accent_red } else { pal.fg_text };
                        let (icon_opt, body) = super::ui_icons::split_status_message_icon(msg);
                        if let Some((icon, tone)) = icon_opt {
                            ui.spacing_mut().item_spacing.x = 5.0;
                            let icon_color = if is_err {
                                pal.accent_red
                            } else {
                                match tone {
                                    super::ui_icons::StatusIconTone::Info => pal.accent_cyan,
                                    super::ui_icons::StatusIconTone::Success => pal.accent_green,
                                    super::ui_icons::StatusIconTone::Warning => pal.accent_yellow,
                                    super::ui_icons::StatusIconTone::Danger => pal.accent_red,
                                }
                            };
                            super::ui_icons::ui_icon(ui, icon, 12.0, icon_color);
                            ui.label(egui::RichText::new(body).color(color));
                        } else {
                            ui.label(egui::RichText::new(msg).color(color));
                        }
                    } else {
                        self.last_cmdline_cursor_rect = None;
                        ui.label(egui::RichText::new("ready").color(pal.fg_dimmed).size(11.0));
                    }
                });
            });
    }
}
