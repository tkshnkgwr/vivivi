//! 「名前を付けて保存 (Save As)」モーダルダイアログ描画モジュール。
//!
//! 保存先ファイルパス（OS ネイティブの保存ダイアログ参照対応）に加え、
//! 文字コード（UTF-8 / UTF-8 BOM / Shift_JIS / EUC-JP / UTF-16LE / UTF-16BE）と
//! 改行コード（LF / CRLF / CR）を同時に変更して保存できます。

use std::path::PathBuf;

use eframe::egui;
use egui::{CornerRadius, Frame, Margin, Stroke};
use vivivi_core::{CharEncoding, NewlineType};

use super::super::ViviviGuiApp;
use crate::theme::GuiPalette;

/// サポートする全文字コード一覧（ドロップダウン表示順）。
const ALL_ENCODINGS: [CharEncoding; 6] = [
    CharEncoding::Utf8,
    CharEncoding::Utf8Bom,
    CharEncoding::ShiftJis,
    CharEncoding::EucJp,
    CharEncoding::Utf16Le,
    CharEncoding::Utf16Be,
];

/// 「名前を付けて保存 (Save As)」ダイアログの UI 状態。
#[derive(Debug, Clone)]
pub struct SaveAsDialogState {
    /// ダイアログが表示中かどうか
    pub open: bool,
    /// 保存先ファイルパス入力文字列
    pub path_input: String,
    /// 保存時に適用する文字コード
    pub encoding: CharEncoding,
    /// 保存時に適用する改行コード
    pub newline: NewlineType,
    /// バリデーション／保存エラーメッセージ
    pub error_message: Option<String>,
    /// 次フレームでパス入力欄へフォーカスを当てるフラグ
    pub focus_requested: bool,
}

impl Default for SaveAsDialogState {
    fn default() -> Self {
        Self {
            open: false,
            path_input: String::new(),
            encoding: CharEncoding::Utf8,
            newline: NewlineType::Lf,
            error_message: None,
            focus_requested: false,
        }
    }
}

impl ViviviGuiApp {
    /// 「名前を付けて保存 (Save As)」ダイアログを現在のファイル設定で初期化して開きます。
    pub fn open_save_as_dialog(&mut self) {
        let initial_path = self
            .core
            .file_path
            .as_ref()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| {
                let mut dir = self.current_dir.to_string_lossy().into_owned();
                if !dir.is_empty() && !dir.ends_with(std::path::MAIN_SEPARATOR) {
                    dir.push(std::path::MAIN_SEPARATOR);
                }
                dir
            });

        self.save_as_dialog = SaveAsDialogState {
            open: true,
            path_input: initial_path,
            encoding: self.core.encoding,
            newline: self.core.newline,
            error_message: None,
            focus_requested: true,
        };
    }

    /// 現在の `save_as_dialog` の入力内容（パス・文字コード・改行コード）で別名保存を実行します。
    ///
    /// 保存に成功した場合はダイアログを閉じて `true` を返し、失敗時はダイアログ内にエラーを保持して `false` を返します。
    pub fn execute_save_as_from_dialog(&mut self) -> bool {
        let trimmed = self.save_as_dialog.path_input.trim();
        if trimmed.is_empty() {
            self.save_as_dialog.error_message = Some(
                self.tr(
                    "保存先ファイルパスを入力してください",
                    "Please enter a destination file path",
                )
                .to_string(),
            );
            return false;
        }

        let candidate = PathBuf::from(trimmed);
        let target_path = if candidate.is_absolute() {
            candidate
        } else {
            self.current_dir.join(candidate)
        };

        if target_path.is_dir() {
            self.save_as_dialog.error_message = Some(
                self.tr(
                    "フォルダではなくファイル名まで指定してください",
                    "Please specify a filename, not a directory",
                )
                .to_string(),
            );
            return false;
        }

        let enc = self.save_as_dialog.encoding;
        let nl = self.save_as_dialog.newline;
        match self.core.save_file_as(target_path.clone(), enc, nl) {
            Ok(()) => {
                if let Some(parent) = target_path.parent()
                    && !parent.as_os_str().is_empty()
                {
                    self.current_dir = parent.to_path_buf();
                }
                self.save_as_dialog.open = false;
                self.save_as_dialog.error_message = None;
                true
            }
            Err(e) => {
                self.save_as_dialog.error_message = Some(if self.is_ja() {
                    format!("保存に失敗しました: {e}")
                } else {
                    format!("Failed to save file: {e}")
                });
                false
            }
        }
    }

    /// OS ネイティブのファイル保存ダイアログを開き、選択されたパスを入力欄へ反映します。
    fn browse_save_as_path(&mut self) {
        let mut dialog = rfd::FileDialog::new();
        let current = PathBuf::from(self.save_as_dialog.path_input.trim());
        if current.is_dir() {
            dialog = dialog.set_directory(&current);
        } else if let Some(parent) = current.parent()
            && parent.is_dir()
        {
            dialog = dialog.set_directory(parent);
            if let Some(fname) = current.file_name().and_then(|n| n.to_str()) {
                dialog = dialog.set_file_name(fname);
            }
        } else {
            dialog = dialog.set_directory(&self.current_dir);
        }

        if let Some(selected) = dialog.save_file() {
            self.save_as_dialog.path_input = selected.to_string_lossy().into_owned();
            self.save_as_dialog.error_message = None;
        }
    }

    /// 「名前を付けて保存 (Save As)」モーダルダイアログを描画します。
    pub(super) fn render_save_as_modal(&mut self, ctx: &egui::Context, pal: &GuiPalette) {
        if !self.save_as_dialog.open {
            return;
        }

        let mut open = self.save_as_dialog.open;
        let mut trigger_save = false;
        let mut trigger_browse = false;
        let mut trigger_cancel = false;

        if self.ime_preedit.is_empty() && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            trigger_cancel = true;
        }

        let is_ja = self.is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        egui::Window::new(tr("名前を付けて保存", "Save As"))
            .id(egui::Id::unique("vivivi_save_as_modal"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .fixed_size(egui::vec2(560.0, 220.0))
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .frame(
                Frame::window(&ctx.global_style())
                    .fill(pal.bg_panel)
                    .stroke(Stroke::new(1.0_f32, pal.border))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::same(16)),
            )
            .show(ctx, |ui| {
                // 1. 保存先パス + OS 参照ボタン
                ui.label(
                    egui::RichText::new(tr("保存先ファイルパス:", "Destination path:"))
                        .strong()
                        .color(pal.fg_text),
                );
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let edit = ui.add(
                        egui::TextEdit::singleline(&mut self.save_as_dialog.path_input)
                            .desired_width(420.0)
                            .hint_text(tr(
                                "例: notes.txt またはフルパス",
                                "e.g. notes.txt or full path",
                            )),
                    );
                    if self.save_as_dialog.focus_requested {
                        edit.request_focus();
                        self.save_as_dialog.focus_requested = false;
                    }
                    if edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        trigger_save = true;
                    }
                    if crate::app::panels::ui_icons::ui_icon_button(
                        ui,
                        crate::app::panels::ui_icons::UiIcon::Folder,
                        tr("参照...", "Browse..."),
                    )
                    .clicked()
                    {
                        trigger_browse = true;
                    }
                });

                ui.add_space(12.0);

                // 2. 文字コード・改行コード選択
                egui::Grid::new("save_as_options_grid")
                    .num_columns(2)
                    .spacing([16.0, 10.0])
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(tr("文字コード:", "Encoding:"))
                                .strong()
                                .color(pal.fg_text),
                        );
                        egui::ComboBox::from_id_salt("save_as_encoding_combo")
                            .selected_text(self.save_as_dialog.encoding.name())
                            .width(200.0)
                            .show_ui(ui, |ui| {
                                for enc in ALL_ENCODINGS {
                                    ui.selectable_value(
                                        &mut self.save_as_dialog.encoding,
                                        enc,
                                        enc.name(),
                                    );
                                }
                            });
                        ui.end_row();

                        ui.label(
                            egui::RichText::new(tr("改行コード:", "Line Ending:"))
                                .strong()
                                .color(pal.fg_text),
                        );
                        ui.horizontal(|ui| {
                            for (nl, label) in [
                                (NewlineType::Lf, "LF (\\n)"),
                                (NewlineType::Crlf, "CRLF (\\r\\n)"),
                                (NewlineType::Cr, "CR (\\r)"),
                            ] {
                                if ui
                                    .selectable_label(self.save_as_dialog.newline == nl, label)
                                    .clicked()
                                {
                                    self.save_as_dialog.newline = nl;
                                }
                            }
                        });
                        ui.end_row();
                    });

                // 3. エラー表示
                if let Some(ref err) = self.save_as_dialog.error_message {
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        crate::app::panels::ui_icons::ui_icon(
                            ui,
                            crate::app::panels::ui_icons::UiIcon::AlertTriangle,
                            13.0,
                            pal.accent_red,
                        );
                        ui.label(egui::RichText::new(err).color(pal.accent_red));
                    });
                }

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(6.0);

                // 4. アクションボタン
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::app::panels::ui_icons::ui_icon_button_colored(
                        ui,
                        crate::app::panels::ui_icons::UiIcon::Save,
                        tr("保存", "Save"),
                        None,
                        Some(pal.accent_green),
                    )
                    .clicked()
                    {
                        trigger_save = true;
                    }
                    if ui
                        .add(
                            egui::Button::new(tr("キャンセル", "Cancel"))
                                .min_size(egui::vec2(92.0, 28.0)),
                        )
                        .clicked()
                    {
                        trigger_cancel = true;
                    }
                });
            });

        if trigger_browse {
            self.browse_save_as_path();
        }
        if trigger_save {
            self.execute_save_as_from_dialog();
        } else if trigger_cancel || !open {
            self.save_as_dialog.open = false;
            self.save_as_dialog.error_message = None;
        }
    }
}
