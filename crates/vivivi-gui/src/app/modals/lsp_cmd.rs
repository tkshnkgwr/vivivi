//! LSP ホバー / 診断情報パネルおよび外部コマンド実行ダイアログ (:cmd / :cmdexec) モーダル描画モジュール。

use eframe::egui;

use super::super::ViviviGuiApp;
use crate::theme::GuiPalette;

impl ViviviGuiApp {
    /// 5.6 LSP ホバーポップアップ (K / :lsp hover) モーダルを描画します。
    pub(super) fn render_lsp_hover_modal(&mut self, ctx: &egui::Context, pal: &GuiPalette) {
        if let Some(hover_text) = self.core.lsp_hover_text.clone() {
            let mut open = true;
            egui::Window::new("LSP Hover (K)")
                .open(&mut open)
                .default_size([480.0, 220.0])
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&hover_text)
                                    .color(pal.fg_text)
                                    .family(egui::FontFamily::Monospace),
                            )
                            .selectable(true),
                        );
                    });
                });
            if !open {
                self.core.lsp_hover_text = None;
                self.core.lsp_show_hover = false;
            }
        }
    }

    /// 5.7 LSP 診断情報パネル (:lsp diag) モーダルを描画します。
    pub(super) fn render_lsp_diagnostics_modal(&mut self, ctx: &egui::Context, pal: &GuiPalette) {
        if !self.core.lsp_show_diagnostics_panel {
            return;
        }
        let mut open = self.core.lsp_show_diagnostics_panel;
        egui::Window::new("LSP Diagnostics (:lsp diag)")
            .open(&mut open)
            .default_size([560.0, 240.0])
            .show(ctx, |ui| {
                let mut jump_to: Option<(usize, usize)> = None;
                {
                    let diags = if let (Some(mgr), Some(path)) =
                        (&self.core.lsp_manager, &self.core.file_path)
                    {
                        let uri = vivivi_app::tui::app::path_to_file_uri(path);
                        mgr.get_diagnostics(&uri).unwrap_or(&[])
                    } else {
                        &[]
                    };

                    if diags.is_empty() {
                        ui.label(
                            egui::RichText::new("(診断エラー・警告はありません)")
                                .color(pal.fg_dimmed),
                        );
                    } else {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            for diag in diags {
                                let (prefix, col) = match diag.severity {
                                    Some(vivivi_modes::lsp::DiagnosticSeverity::Error) => {
                                        ("[ERR]", pal.accent_red)
                                    }
                                    Some(vivivi_modes::lsp::DiagnosticSeverity::Warning) => {
                                        ("[WRN]", pal.accent_yellow)
                                    }
                                    _ => ("[INF]", pal.accent_cyan),
                                };
                                let line_no = diag.range.start.line as usize;
                                let char_no = diag.range.start.character as usize;
                                let label = format!(
                                    "{} Ln {}, Col {}: {}",
                                    prefix,
                                    line_no + 1,
                                    char_no + 1,
                                    diag.message
                                );
                                if ui
                                    .add(
                                        egui::Label::new(
                                            egui::RichText::new(label)
                                                .color(col)
                                                .family(egui::FontFamily::Monospace),
                                        )
                                        .sense(egui::Sense::click()),
                                    )
                                    .on_hover_text("クリックして該当行へジャンプ")
                                    .clicked()
                                {
                                    jump_to = Some((line_no, char_no));
                                }
                            }
                        });
                    }
                }
                if let Some((l, c)) = jump_to {
                    self.core.cursor.pos.line = l;
                    self.core.cursor.pos.col = c;
                    self.core.clamp_cursor();
                }
            });
        self.core.lsp_show_diagnostics_panel = open;
    }

    /// 5.8 外部コマンド実行ダイアログ (:cmd / :cmdexec) モーダルを描画します。
    pub(super) fn render_cmd_exec_modal(&mut self, ctx: &egui::Context, pal: &GuiPalette) {
        if !self.core.show_cmd_exec_dialog {
            return;
        }
        let mut open = self.core.show_cmd_exec_dialog;
        let mut should_execute = false;
        let mut should_close = false;
        egui::Window::new("外部コマンド実行 (cmdExecDlg)")
            .id(egui::Id::unique("vivivi_cmd_exec_dialog"))
            .open(&mut open)
            .default_size([620.0, 420.0])
            .resizable(true)
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new("実行モード")
                        .color(pal.fg_dimmed)
                        .strong(),
                );
                ui.horizontal_wrapped(|ui| {
                    let modes = [
                        (0usize, "1. 実行のみ (結果確認)"),
                        (1usize, "2. バッファ挿入 (:r!)"),
                        (2usize, "3. 選択行置換 (:[range]!)"),
                    ];
                    for (idx, label) in modes {
                        ui.selectable_value(&mut self.core.cmd_exec_mode, idx, label);
                    }
                });

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("コマンド:").color(pal.fg_text));
                    let edit_resp = ui.add_sized(
                        [ui.available_width() - 140.0, 24.0],
                        egui::TextEdit::singleline(&mut self.core.cmd_exec_input)
                            .font(egui::FontId::monospace(13.0))
                            .hint_text("例: git status, date, sort"),
                    );
                    if edit_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        should_execute = true;
                    }
                    if ui.button("▶ 実行 (Enter)").clicked() {
                        should_execute = true;
                    }
                    if ui.button("閉じる").clicked() {
                        should_close = true;
                    }
                });

                ui.add_space(8.0);
                ui.separator();
                ui.label(
                    egui::RichText::new("実行結果 / プレビュー")
                        .color(pal.fg_dimmed)
                        .size(12.0),
                );
                egui::ScrollArea::both()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let preview = self.core.cmd_exec_output_preview.as_deref().unwrap_or(
                            "(まだ実行されていません - コマンドを入力して Enter または「実行」を押してください)",
                        );
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(preview)
                                    .color(pal.fg_text)
                                    .family(egui::FontFamily::Monospace),
                            )
                            .wrap_mode(egui::TextWrapMode::Extend),
                        );
                    });
            });

        if should_execute {
            self.core.execute_cmd_exec_dialog();
        }
        if should_close || !open {
            self.core.close_cmd_exec_dialog();
        }
    }
}
