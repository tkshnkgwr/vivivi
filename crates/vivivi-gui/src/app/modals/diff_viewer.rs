//! 文書比較機能（2ファイル / タブ並列 Diff ビューア）モーダル描画モジュール。

use std::path::PathBuf;

use eframe::egui;
use egui::{Color32, Stroke};
use vivivi_modes::{DiffType, SideBySideLine, create_side_by_side};

use super::super::ViviviGuiApp;
use crate::theme::GuiPalette;

/// 文書比較モーダル（Side-by-Side Diff ビューア）の状態。
#[derive(Debug, Default)]
pub struct DiffViewerState {
    /// モーダルを表示中かどうか
    pub open: bool,
    /// 左ペインの表示タイトル
    pub left_title: String,
    /// 右ペインの表示タイトル
    pub right_title: String,
    /// 左ペインの比較対象テキスト
    pub left_text: String,
    /// 右ペインの比較対象テキスト
    pub right_text: String,
    /// 並列比較行の計算結果
    pub rows: Vec<SideBySideLine>,
    /// 追加行数
    pub added_count: usize,
    /// 削除行数
    pub deleted_count: usize,
    /// エラーメッセージ
    pub error: Option<String>,
}

impl DiffViewerState {
    /// 左・右のテキストから並列差分行を再計算します。
    pub fn recompute(&mut self) {
        let rows = create_side_by_side(&self.left_text, &self.right_text);
        let mut added = 0usize;
        let mut deleted = 0usize;
        for r in &rows {
            if r.left_type == DiffType::Delete {
                deleted += 1;
            }
            if r.right_type == DiffType::Insert {
                added += 1;
            }
        }
        self.rows = rows;
        self.added_count = added;
        self.deleted_count = deleted;
        self.error = None;
    }
}

impl ViviviGuiApp {
    /// 文書比較モーダルを開き、現在のバッファと他タブ（存在する場合）で比較を初期化します。
    pub fn open_diff_viewer(&mut self) {
        self.core.sync_active_tab_state();

        let is_ja = self.is_ja();
        let left_title = self
            .core
            .file_path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .map(ToString::to_string)
            .unwrap_or_else(|| {
                vivivi_app::tr(is_ja, "[現在のバッファ]", "[Current Buffer]").to_string()
            });
        let left_text = self.core.buffer.to_string();

        // 開いている別タブがあれば自動で比較対象に設定
        let other_tab = self
            .core
            .tabs
            .iter()
            .enumerate()
            .find(|(idx, _)| *idx != self.core.active_tab);

        let (right_title, right_text) = if let Some((_, tab)) = other_tab {
            let title = tab
                .file_path
                .as_ref()
                .and_then(|p| p.file_name())
                .and_then(|n| n.to_str())
                .map(ToString::to_string)
                .unwrap_or_else(|| vivivi_app::tr(is_ja, "[別タブ]", "[Other Tab]").to_string());
            (title, tab.buffer.to_string())
        } else {
            (
                vivivi_app::tr(
                    is_ja,
                    "（比較ファイルを選択してください）",
                    "(Select a file to compare)",
                )
                .to_string(),
                String::new(),
            )
        };

        self.diff_viewer.left_title = left_title;
        self.diff_viewer.left_text = left_text;
        self.diff_viewer.right_title = right_title;
        self.diff_viewer.right_text = right_text;
        self.diff_viewer.recompute();
        self.diff_viewer.open = true;
    }

    /// 指定ファイルパスを読み込んで左右いずれかの比較ソースへ反映します。
    fn load_diff_source_from_file(&mut self, path: PathBuf, is_left: bool) {
        match std::fs::read(&path) {
            Ok(bytes) => {
                let (decoded, enc, _) = vivivi_core::decode_bytes(&bytes);
                let title = format!(
                    "{} [{}]",
                    path.file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("unknown"),
                    enc.name()
                );
                if is_left {
                    self.diff_viewer.left_title = title;
                    self.diff_viewer.left_text = decoded;
                } else {
                    self.diff_viewer.right_title = title;
                    self.diff_viewer.right_text = decoded;
                }
                self.diff_viewer.recompute();
            }
            Err(e) => {
                self.diff_viewer.error = Some(if self.is_ja() {
                    format!("ファイル読込エラー: {e}")
                } else {
                    format!("Failed to read file: {e}")
                });
            }
        }
    }

    /// 文書比較（2ファイル並列 Diff）モーダルを描画します。
    pub(super) fn render_diff_viewer_modal(&mut self, ctx: &egui::Context, pal: &GuiPalette) {
        if !self.diff_viewer.open {
            return;
        }

        let mut open = self.diff_viewer.open;
        let screen_rect = ctx.content_rect();
        let width = (screen_rect.width() - 40.0).clamp(720.0, 1320.0);
        let height = (screen_rect.height() - 64.0).clamp(400.0, 920.0);
        let pos = egui::Pos2::new(
            (screen_rect.left() + (screen_rect.width() - width) * 0.5).max(8.0),
            (screen_rect.top() + (screen_rect.height() - height) * 0.5).max(24.0),
        );

        let mut pick_left_file = false;
        let mut pick_right_file = false;
        let mut load_tab_right: Option<(String, String)> = None;
        let mut swap_sides = false;

        let tab_candidates: Vec<(String, String)> = self
            .core
            .tabs
            .iter()
            .enumerate()
            .map(|(idx, tab)| {
                let name = tab
                    .file_path
                    .as_ref()
                    .and_then(|p| p.file_name())
                    .and_then(|n| n.to_str())
                    .map(ToString::to_string)
                    .unwrap_or_else(|| format!("Tab {}", idx + 1));
                (name, tab.buffer.to_string())
            })
            .collect();

        let is_ja = self.is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        egui::Window::new(tr("文書比較 (Side-by-Side Diff)", "Side-by-Side Diff"))
            .id(egui::Id::unique("vivivi_diff_viewer_modal"))
            .open(&mut open)
            .default_pos(pos)
            .default_size([width, height])
            .resizable(true)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let left_label = if is_ja {
                        format!("左: {}", self.diff_viewer.left_title)
                    } else {
                        format!("Left: {}", self.diff_viewer.left_title)
                    };
                    ui.label(egui::RichText::new(left_label).strong().color(pal.fg_text));
                    if super::super::panels::ui_icons::ui_icon_button(
                        ui,
                        super::super::panels::ui_icons::UiIcon::Folder,
                        tr("左ファイル選択...", "Pick Left..."),
                    )
                    .clicked()
                    {
                        pick_left_file = true;
                    }
                    ui.separator();
                    let right_label = if is_ja {
                        format!("右: {}", self.diff_viewer.right_title)
                    } else {
                        format!("Right: {}", self.diff_viewer.right_title)
                    };
                    ui.label(egui::RichText::new(right_label).strong().color(pal.fg_text));
                    if super::super::panels::ui_icons::ui_icon_button(
                        ui,
                        super::super::panels::ui_icons::UiIcon::Folder,
                        tr("右ファイル選択...", "Pick Right..."),
                    )
                    .clicked()
                    {
                        pick_right_file = true;
                    }
                    if tab_candidates.len() > 1 {
                        egui::ComboBox::from_id_salt("diff_right_tab_select")
                            .selected_text(tr("タブから選択", "Select Tab"))
                            .show_ui(ui, |ui| {
                                for (name, content) in &tab_candidates {
                                    if ui.selectable_label(false, name).clicked() {
                                        load_tab_right = Some((name.clone(), content.clone()));
                                    }
                                }
                            });
                    }
                    if super::super::panels::ui_icons::ui_icon_button(
                        ui,
                        super::super::panels::ui_icons::UiIcon::SwapHorizontal,
                        tr("左右入替", "Swap"),
                    )
                    .clicked()
                    {
                        swap_sides = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let del_label = if is_ja {
                            format!("-{} 削除", self.diff_viewer.deleted_count)
                        } else {
                            format!("-{} deleted", self.diff_viewer.deleted_count)
                        };
                        let add_label = if is_ja {
                            format!("+{} 追加", self.diff_viewer.added_count)
                        } else {
                            format!("+{} added", self.diff_viewer.added_count)
                        };
                        ui.label(
                            egui::RichText::new(del_label)
                                .color(pal.accent_red)
                                .strong(),
                        );
                        ui.label(
                            egui::RichText::new(add_label)
                                .color(pal.accent_green)
                                .strong(),
                        );
                    });
                });

                if let Some(ref err) = self.diff_viewer.error {
                    ui.label(egui::RichText::new(err).color(pal.accent_red));
                }

                ui.separator();

                let del_bg = Color32::from_rgba_unmultiplied(
                    pal.accent_red.r(),
                    pal.accent_red.g(),
                    pal.accent_red.b(),
                    42,
                );
                let ins_bg = Color32::from_rgba_unmultiplied(
                    pal.accent_green.r(),
                    pal.accent_green.g(),
                    pal.accent_green.b(),
                    42,
                );
                let empty_bg = Color32::from_rgba_unmultiplied(
                    pal.fg_dimmed.r(),
                    pal.fg_dimmed.g(),
                    pal.fg_dimmed.b(),
                    18,
                );

                let avail_w = ui.available_width();
                let pane_w = ((avail_w - 14.0) * 0.5).max(200.0);

                let cell_style = DiffCellStyle {
                    pane_w,
                    pal,
                    del_bg,
                    ins_bg,
                    empty_bg,
                };

                egui::ScrollArea::both()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for row in &self.diff_viewer.rows {
                            ui.horizontal(|ui| {
                                render_diff_cell(
                                    ui,
                                    &cell_style,
                                    row.left_lineno,
                                    row.left_text.as_deref(),
                                    row.left_type,
                                );
                                ui.separator();
                                render_diff_cell(
                                    ui,
                                    &cell_style,
                                    row.right_lineno,
                                    row.right_text.as_deref(),
                                    row.right_type,
                                );
                            });
                        }
                    });
            });

        self.diff_viewer.open = open;

        if swap_sides {
            std::mem::swap(
                &mut self.diff_viewer.left_title,
                &mut self.diff_viewer.right_title,
            );
            std::mem::swap(
                &mut self.diff_viewer.left_text,
                &mut self.diff_viewer.right_text,
            );
            self.diff_viewer.recompute();
        }
        if let Some((title, text)) = load_tab_right {
            self.diff_viewer.right_title = title;
            self.diff_viewer.right_text = text;
            self.diff_viewer.recompute();
        }
        if pick_left_file
            && let Some(path) = rfd::FileDialog::new()
                .set_directory(&self.current_dir)
                .pick_file()
        {
            self.load_diff_source_from_file(path, true);
        }
        if pick_right_file
            && let Some(path) = rfd::FileDialog::new()
                .set_directory(&self.current_dir)
                .pick_file()
        {
            self.load_diff_source_from_file(path, false);
        }
    }
}

struct DiffCellStyle<'a> {
    pane_w: f32,
    pal: &'a GuiPalette,
    del_bg: Color32,
    ins_bg: Color32,
    empty_bg: Color32,
}

fn render_diff_cell(
    ui: &mut egui::Ui,
    style: &DiffCellStyle<'_>,
    lineno: Option<usize>,
    text: Option<&str>,
    diff_type: DiffType,
) {
    let DiffCellStyle {
        pane_w,
        pal,
        del_bg,
        ins_bg,
        empty_bg,
    } = *style;
    let bg = match (text, diff_type) {
        (None, _) => empty_bg,
        (_, DiffType::Delete) => del_bg,
        (_, DiffType::Insert) => ins_bg,
        (_, DiffType::Equal) => Color32::TRANSPARENT,
    };
    let prefix = match diff_type {
        DiffType::Delete => "-",
        DiffType::Insert => "+",
        DiffType::Equal => " ",
    };
    let ln_str = lineno
        .map(|n| format!("{n:>4}"))
        .unwrap_or_else(|| "    ".to_string());
    let body = text.unwrap_or("");

    egui::Frame::NONE
        .fill(bg)
        .stroke(Stroke::NONE)
        .show(ui, |ui| {
            ui.set_min_width(pane_w);
            ui.set_max_width(pane_w);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!("{ln_str} {prefix}"))
                        .monospace()
                        .color(pal.fg_dimmed)
                        .size(12.0),
                );
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(body)
                            .monospace()
                            .color(pal.fg_text)
                            .size(12.0),
                    )
                    .wrap_mode(egui::TextWrapMode::Truncate),
                );
            });
        });
}
