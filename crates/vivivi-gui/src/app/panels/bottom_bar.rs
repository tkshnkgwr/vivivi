//! 下部ステータスバー ＆ 最下段コマンドライン描画モジュール。

use eframe::egui;
use egui::{CornerRadius, Frame, Margin};
use vivivi_vi::ViMode;

use super::super::ViviviGuiApp;

impl ViviviGuiApp {
    /// 3. ステータスバー ＆ 最下段コマンドラインの描画（`TextEdit` 不使用）
    pub fn render_bottom_panel(&mut self, ctx: &egui::Context) {
        let pal = self.palette();
        egui::TopBottomPanel::bottom("bottom_status_panel")
            .frame(Frame::NONE.fill(pal.bg_panel))
            .show(ctx, |ui| {
                // 上段: ステータスライン
                Frame::NONE
                    .fill(pal.bg_statusline)
                    .inner_margin(Margin::symmetric(8, 3))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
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
                                ui.label(
                                    egui::RichText::new("🔒 [RO]")
                                        .color(pal.accent_red)
                                        .strong()
                                        .size(11.0),
                                );
                            }

                            if self.core.is_csv_active {
                                ui.add_space(4.0);
                                ui.label(
                                    egui::RichText::new("[CSV]")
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
                                        .filter(|d| {
                                            d.severity
                                                == Some(
                                                    vivivi_modes::lsp::DiagnosticSeverity::Error,
                                                )
                                        })
                                        .count();
                                    let w = diags
                                        .iter()
                                        .filter(|d| {
                                            d.severity
                                                == Some(
                                                    vivivi_modes::lsp::DiagnosticSeverity::Warning,
                                                )
                                        })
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

                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    // 自動アップデートバッジ (moult-update)
                                    match self.core.update_status() {
                                        moult_update::UpdateStatus::UpdateAvailable(ref rel) => {
                                            let label = format!("⬆ v{} 利用可能", rel.version);
                                            let btn = egui::Button::new(
                                                egui::RichText::new(label)
                                                    .color(pal.bg_panel)
                                                    .strong()
                                                    .size(11.0),
                                            )
                                            .fill(pal.accent_cyan);
                                            if ui
                                                .add(btn)
                                                .on_hover_text(
                                                    "クリックして新バージョンをダウンロード",
                                                )
                                                .clicked()
                                            {
                                                self.core.download_update();
                                            }
                                            ui.separator();
                                        }
                                        moult_update::UpdateStatus::Downloading {
                                            downloaded,
                                            total,
                                        } => {
                                            let text = if let Some(tot) = total {
                                                let pct = (downloaded * 100)
                                                    .checked_div(tot)
                                                    .unwrap_or(0);
                                                format!("🔄 DL中... {pct}%")
                                            } else {
                                                "🔄 DL中...".to_string()
                                            };
                                            ui.label(
                                                egui::RichText::new(text)
                                                    .color(pal.accent_yellow)
                                                    .size(11.0),
                                            );
                                            ui.separator();
                                        }
                                        moult_update::UpdateStatus::ReadyToApply {
                                            ref release,
                                            ..
                                        } => {
                                            let label = format!(
                                                "✨ v{} 準備完了 [再起動]",
                                                release.version
                                            );
                                            let btn = egui::Button::new(
                                                egui::RichText::new(label)
                                                    .color(pal.bg_panel)
                                                    .strong()
                                                    .size(11.0),
                                            )
                                            .fill(pal.accent_green);
                                            if ui
                                                .add(btn)
                                                .on_hover_text(
                                                    "クリックして新バージョンを反映し再起動",
                                                )
                                                .clicked()
                                            {
                                                let _ = self.core.apply_update_and_restart();
                                            }
                                            ui.separator();
                                        }
                                        _ => {}
                                    }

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
                                    ui.label(
                                        egui::RichText::new(nl_name)
                                            .color(pal.fg_dimmed)
                                            .size(11.0),
                                    );

                                    let enc_name = format!("[{}]", self.core.encoding.name());
                                    ui.label(
                                        egui::RichText::new(enc_name)
                                            .color(pal.fg_dimmed)
                                            .size(11.0),
                                    );
                                    ui.separator();

                                    let cursor = self.core.cursor_pos();
                                    let total_lines = self.core.buffer.line_count();
                                    let percent = ((cursor.line + 1) * 100)
                                        .checked_div(total_lines)
                                        .unwrap_or(100);
                                    let pos_str = format!(
                                        "Ln {}, Col {} ({percent}%)",
                                        cursor.line + 1,
                                        cursor.col + 1
                                    );
                                    ui.label(
                                        egui::RichText::new(pos_str)
                                            .color(pal.fg_text)
                                            .strong()
                                            .size(11.0),
                                    );
                                },
                            );
                        });
                    });

                // 下段: 最下段コマンドライン / メッセージ表示行（共通 App コアのパーサーバッファを直接描画）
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
                                    .map(|(prefix, buf)| {
                                        format!("{prefix}{buf}{}", self.ime_preedit)
                                    })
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
                                let is_err = msg.contains("未保存")
                                    || msg.contains("エラー")
                                    || msg.contains("見つかりません")
                                    || msg.starts_with('E');
                                let color = if is_err { pal.accent_red } else { pal.fg_text };
                                ui.label(egui::RichText::new(msg).color(color));
                            } else {
                                self.last_cmdline_cursor_rect = None;
                                ui.label(
                                    egui::RichText::new("ready").color(pal.fg_dimmed).size(11.0),
                                );
                            }
                        });
                    });
            });
    }
}
