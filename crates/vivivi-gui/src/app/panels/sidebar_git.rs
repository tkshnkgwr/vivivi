//! サイドバーの Git パネル（閲覧専用：変更ファイル一覧＋簡易 Diff プレビュー）モジュール。

use std::path::{Path, PathBuf};

use eframe::egui;
use egui::{Color32, Vec2};
use vivivi_modes::git::{GitFileStatus, compute_git_diff, fetch_head_file_lines};

use super::super::ViviviGuiApp;
use super::ui_icons;
use crate::theme::GuiPalette;

/// 簡易 Diff プレビューで作業ツリーから読み込む最大バイト数（2 MiB）。
const MAX_PREVIEW_BYTES: u64 = 2 * 1024 * 1024;
/// 未追跡・削除ファイルで簡易 Diff として表示する最大行数。
const MAX_UNTRACKED_OR_DELETED_LINES: usize = 200;
/// 変更ブロック（Hunk）の前後に表示するコンテキスト行数。
const DEFAULT_CONTEXT_LINES: usize = 3;

/// 簡易 Diff プレビューの 1 行要素。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum GitQuickDiffLine {
    /// 変更前後の文脈行
    Context(String),
    /// 削除された行（`HEAD` 側）
    Removed(String),
    /// 追加された行（作業ツリー側）
    Added(String),
}

/// 簡易 Diff プレビューの 1 ブロック（Hunk）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GitQuickDiffHunk {
    /// クリック時のジャンプ先（0-indexed 行番号）
    pub start_line: usize,
    /// 見出し文字列（例: `@@ line 42 @@`）
    pub header: String,
    /// 表示行一覧
    pub lines: Vec<GitQuickDiffLine>,
}

/// 簡易 Diff プレビューのキャッシュ済み描画データ。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) enum GitQuickDiffPreview {
    /// 未選択
    #[default]
    Empty,
    /// 通知メッセージ（バイナリ／大容量／差分なし等）
    Notice(String),
    /// 表示可能な Hunk 一覧
    Hunks(Vec<GitQuickDiffHunk>),
}

/// サイドバー Git パネルの UI 状態および簡易 Diff キャッシュ。
#[derive(Debug, Default)]
pub(crate) struct GitPanelState {
    /// 一覧で現在選択中のファイル絶対パス
    pub selected_file: Option<PathBuf>,
    cached_file: Option<PathBuf>,
    cached_status: Option<GitFileStatus>,
    cached_is_ja: Option<bool>,
    cached_generation: u64,
    generation: u64,
    cached_preview: GitQuickDiffPreview,
}

impl GitPanelState {
    /// Git スナップショット更新時などに簡易 Diff キャッシュを無効化します。
    pub fn invalidate(&mut self) {
        self.generation = self.generation.wrapping_add(1);
    }
}

/// バイト列の先頭 8 KiB に NUL バイトが含まれるかで簡易的にバイナリ判定します。
fn is_probably_binary(bytes: &[u8]) -> bool {
    let sample_len = bytes.len().min(8192);
    bytes[..sample_len].contains(&0)
}

/// 選択中ファイルの簡易 Diff プレビューを構築します（テスト用既定・日本語）。
#[cfg(test)]
pub(crate) fn build_quick_diff_preview(
    repo_root: &Path,
    file_path: &Path,
    status: GitFileStatus,
    context_lines: usize,
) -> GitQuickDiffPreview {
    build_quick_diff_preview_for(repo_root, file_path, status, context_lines, true)
}

/// 言語フラグ付きで選択中ファイルの簡易 Diff プレビューを構築します。
pub(crate) fn build_quick_diff_preview_for(
    repo_root: &Path,
    file_path: &Path,
    status: GitFileStatus,
    context_lines: usize,
    is_ja: bool,
) -> GitQuickDiffPreview {
    let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
    if status == GitFileStatus::Deleted {
        return match fetch_head_file_lines(repo_root, file_path) {
            Some(head_lines) => {
                let total = head_lines.len();
                let mut lines: Vec<GitQuickDiffLine> = head_lines
                    .into_iter()
                    .take(MAX_UNTRACKED_OR_DELETED_LINES)
                    .map(GitQuickDiffLine::Removed)
                    .collect();
                if total > MAX_UNTRACKED_OR_DELETED_LINES {
                    let omitted = total - MAX_UNTRACKED_OR_DELETED_LINES;
                    lines.push(GitQuickDiffLine::Context(if is_ja {
                        format!("... 他 {omitted} 行省略")
                    } else {
                        format!("... {omitted} more lines omitted")
                    }));
                }
                GitQuickDiffPreview::Hunks(vec![GitQuickDiffHunk {
                    start_line: 0,
                    header: tr("@@ 削除されたファイル @@", "@@ deleted file @@").to_string(),
                    lines,
                }])
            }
            None => GitQuickDiffPreview::Notice(
                tr(
                    "HEAD の内容を取得できませんでした",
                    "Could not read file from HEAD",
                )
                .to_string(),
            ),
        };
    }

    let meta = match std::fs::metadata(file_path) {
        Ok(m) => m,
        Err(e) => {
            return GitQuickDiffPreview::Notice(if is_ja {
                format!("ファイル情報を取得できません: {e}")
            } else {
                format!("Could not read metadata: {e}")
            });
        }
    };
    if meta.len() > MAX_PREVIEW_BYTES {
        return GitQuickDiffPreview::Notice(
            tr(
                "大容量ファイルのためプレビュー省略",
                "Preview skipped (file too large)",
            )
            .to_string(),
        );
    }

    let bytes = match std::fs::read(file_path) {
        Ok(b) => b,
        Err(e) => {
            return GitQuickDiffPreview::Notice(if is_ja {
                format!("読み込みエラー: {e}")
            } else {
                format!("Read error: {e}")
            });
        }
    };
    if is_probably_binary(&bytes) {
        return GitQuickDiffPreview::Notice(
            tr(
                "バイナリファイルのためプレビュー省略",
                "Preview skipped (binary file)",
            )
            .to_string(),
        );
    }

    let text = String::from_utf8_lossy(&bytes);
    let current_lines: Vec<String> = text.lines().map(ToOwned::to_owned).collect();

    if matches!(status, GitFileStatus::Untracked | GitFileStatus::Added) {
        if current_lines.is_empty() {
            return GitQuickDiffPreview::Notice(tr("空のファイルです", "Empty file").to_string());
        }
        let total = current_lines.len();
        let mut lines: Vec<GitQuickDiffLine> = current_lines
            .into_iter()
            .take(MAX_UNTRACKED_OR_DELETED_LINES)
            .map(GitQuickDiffLine::Added)
            .collect();
        if total > MAX_UNTRACKED_OR_DELETED_LINES {
            let omitted = total - MAX_UNTRACKED_OR_DELETED_LINES;
            lines.push(GitQuickDiffLine::Context(if is_ja {
                format!("... 他 {omitted} 行省略")
            } else {
                format!("... {omitted} more lines omitted")
            }));
        }
        return GitQuickDiffPreview::Hunks(vec![GitQuickDiffHunk {
            start_line: 0,
            header: tr("@@ 新規ファイル @@", "@@ new file @@").to_string(),
            lines,
        }]);
    }

    let head_lines = fetch_head_file_lines(repo_root, file_path).unwrap_or_default();
    let (_changes, hunks, _summary) = compute_git_diff(&head_lines, &current_lines);
    if hunks.is_empty() {
        return GitQuickDiffPreview::Notice(
            tr("HEAD との行差分はありません", "No line diff from HEAD").to_string(),
        );
    }

    let preview_hunks = hunks
        .into_iter()
        .map(|hunk| {
            let mut lines = Vec::new();
            let before_start = hunk.start_line.saturating_sub(context_lines);
            let before_end = hunk.start_line.min(current_lines.len());
            for line in &current_lines[before_start..before_end] {
                lines.push(GitQuickDiffLine::Context(line.clone()));
            }
            for line in hunk.old_lines {
                lines.push(GitQuickDiffLine::Removed(line));
            }
            for line in hunk.new_lines {
                lines.push(GitQuickDiffLine::Added(line));
            }
            let after_start = hunk.end_line.min(current_lines.len());
            let after_end = (hunk.end_line + context_lines).min(current_lines.len());
            for line in &current_lines[after_start..after_end] {
                lines.push(GitQuickDiffLine::Context(line.clone()));
            }
            GitQuickDiffHunk {
                start_line: hunk.start_line,
                header: format!("@@ line {} @@", hunk.start_line + 1),
                lines,
            }
        })
        .collect();

    GitQuickDiffPreview::Hunks(preview_hunks)
}

impl ViviviGuiApp {
    /// サイドバーの Git タブ（閲覧専用：変更ファイル一覧＋簡易 Diff プレビュー）を描画します。
    pub(super) fn render_git_tab(&mut self, ui: &mut egui::Ui, pal: &GuiPalette) {
        let is_ja = self.is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        let mut refresh_clicked = false;
        let snapshot_meta = self.core.git_snapshot.as_ref().map(|s| {
            let count = s
                .file_statuses
                .values()
                .filter(|st| **st != GitFileStatus::Ignored)
                .count();
            (
                s.branch.clone(),
                s.repo_root.clone(),
                count,
                s.total_added_lines,
                s.total_deleted_lines,
            )
        });

        // 1 行目: ブランチ名 + 右寄せ更新ボタン（狭幅でも更新ボタンや増減行数が押し出されないよう2段構成）
        ui.horizontal(|ui| {
            ui_icons::ui_icon(
                ui,
                ui_icons::UiIcon::GitBranch,
                13.0,
                if snapshot_meta.is_some() {
                    pal.accent_cyan
                } else {
                    pal.fg_dimmed
                },
            );
            let branch_text = match &snapshot_meta {
                Some((branch, _, _, _, _)) => branch.as_str(),
                None => "Git",
            };
            let branch_color = if snapshot_meta.is_some() {
                pal.fg_text
            } else {
                pal.fg_dimmed
            };

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.core.is_git_refresh_pending() {
                    ui.add(egui::Spinner::new().size(13.0));
                } else {
                    let (icon_rect, resp) =
                        ui.allocate_exact_size(egui::Vec2::splat(18.0), egui::Sense::click());
                    let btn = resp
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(tr("Git 状態を更新", "Refresh Git status"));
                    if ui.is_rect_visible(icon_rect) {
                        let color = if btn.hovered() {
                            pal.fg_text
                        } else {
                            pal.fg_dimmed
                        };
                        ui_icons::paint_ui_icon(
                            ui.painter(),
                            icon_rect.shrink(2.0),
                            ui_icons::UiIcon::Refresh,
                            color,
                        );
                    }
                    if btn.clicked() {
                        refresh_clicked = true;
                    }
                }

                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(branch_text)
                                .color(branch_color)
                                .size(11.5)
                                .strong(),
                        )
                        .truncate(),
                    );
                });
            });
        });

        // 2 行目: 変更対象件数 + 合計追加／削除行数
        if let Some((_, _, count, total_added, total_deleted)) = &snapshot_meta {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.label(
                    egui::RichText::new(if is_ja {
                        format!("{count}件")
                    } else {
                        format!("{count} files")
                    })
                    .color(pal.fg_dimmed)
                    .size(11.0),
                );
                if *count > 0 || *total_added > 0 || *total_deleted > 0 {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 3.0;
                        ui.label(
                            egui::RichText::new(format!("+{total_added}"))
                                .color(pal.accent_green)
                                .size(11.0),
                        )
                        .on_hover_text(tr("変更全体の合計追加行数", "Total added lines"));
                        ui.label(
                            egui::RichText::new(format!("-{total_deleted}"))
                                .color(pal.accent_red)
                                .size(11.0),
                        )
                        .on_hover_text(tr("変更全体の合計削除行数", "Total deleted lines"));
                    });
                }
            });
        }

        if refresh_clicked {
            self.core
                .request_git_refresh(Some(self.current_dir.clone()));
            self.git_panel.invalidate();
        }

        ui.separator();

        let Some((_branch, repo_root, _count, _total_added, _total_deleted)) = snapshot_meta else {
            ui.label(
                egui::RichText::new(tr("Git リポジトリではありません", "Not a Git repository"))
                    .color(pal.fg_dimmed)
                    .size(11.5),
            );
            return;
        };

        let mut changed_files: Vec<(PathBuf, GitFileStatus, String)> = self
            .core
            .git_snapshot
            .as_ref()
            .map(|snap| {
                snap.file_statuses
                    .iter()
                    .filter(|(_, st)| **st != GitFileStatus::Ignored)
                    .map(|(path, st)| {
                        let rel = path
                            .strip_prefix(&repo_root)
                            .unwrap_or(path)
                            .to_string_lossy()
                            .replace('\\', "/");
                        (path.clone(), *st, rel)
                    })
                    .collect()
            })
            .unwrap_or_default();
        changed_files.sort_by(|a, b| a.2.cmp(&b.2));

        if changed_files.is_empty() {
            ui.label(
                egui::RichText::new(tr("変更ファイルはありません", "No changed files"))
                    .color(pal.fg_dimmed)
                    .size(11.5),
            );
            return;
        }

        // 選択ファイルが未設定または一覧外なら先頭を自動選択
        let selected_valid = self
            .git_panel
            .selected_file
            .as_ref()
            .is_some_and(|sel| changed_files.iter().any(|(p, _, _)| p == sel));
        if !selected_valid {
            self.git_panel.selected_file = Some(changed_files[0].0.clone());
        }

        let selected_entry = self.git_panel.selected_file.as_ref().and_then(|sel| {
            changed_files
                .iter()
                .find(|(p, _, _)| p == sel)
                .map(|(p, st, rel)| (p.clone(), *st, rel.clone()))
        });

        let list_h = (ui.available_height() * 0.42).clamp(80.0, 240.0);
        let mut clicked_file: Option<PathBuf> = None;
        let mut open_request: Option<(PathBuf, Option<usize>)> = None;
        let list_scroll_id = egui::Id::unique("vivivi_git_changed_last_sel");
        let prev_sel_idx: Option<usize> = ui
            .ctx()
            .data(|d| d.get_temp::<Option<usize>>(list_scroll_id).flatten());
        let cur_sel_idx = selected_entry
            .as_ref()
            .and_then(|(sel_p, _, _)| changed_files.iter().position(|(p, _, _)| p == sel_p));

        egui::ScrollArea::vertical()
            .id_salt("git_changed_files_scroll")
            .max_height(list_h)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (idx, (path, status, rel)) in changed_files.iter().enumerate() {
                    let is_selected = cur_sel_idx == Some(idx);
                    let (fg_color, badge) = super::sidebar::git_row_style(pal, Some(*status));
                    let file_name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| rel.clone());
                    let parent_rel = Path::new(rel)
                        .parent()
                        .and_then(|p| p.to_str())
                        .filter(|s| !s.is_empty())
                        .map(|s| s.to_string());

                    let row_height = 22.0;
                    let (row_rect, resp) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), row_height),
                        egui::Sense::click(),
                    );
                    if is_selected {
                        ui.painter().rect_filled(row_rect, 2.0, pal.bg_selection);
                    } else if resp.hovered() {
                        ui.painter().rect_filled(
                            row_rect,
                            2.0,
                            GuiPalette::blend(pal.bg_panel, pal.fg_text, 0.08),
                        );
                    }

                    let mut text_x = row_rect.min.x + 6.0;
                    if let Some((badge_str, badge_color)) = badge {
                        ui.painter().text(
                            egui::pos2(text_x, row_rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            badge_str,
                            egui::FontId::monospace(11.0),
                            badge_color,
                        );
                        text_x += 16.0;
                    }

                    let name_galley = ui.painter().layout_no_wrap(
                        file_name,
                        egui::FontId::proportional(12.0),
                        fg_color,
                    );
                    let name_w = name_galley.size().x;
                    ui.painter().galley(
                        egui::pos2(text_x, row_rect.center().y - name_galley.size().y * 0.5),
                        name_galley,
                        fg_color,
                    );
                    if let Some(parent_dir) = parent_rel {
                        let avail_parent_w = (row_rect.max.x - (text_x + name_w + 8.0)).max(0.0);
                        if avail_parent_w > 24.0 {
                            let parent_galley = ui.painter().layout(
                                parent_dir,
                                egui::FontId::proportional(10.5),
                                pal.fg_dimmed,
                                avail_parent_w,
                            );
                            ui.painter().galley(
                                egui::pos2(
                                    text_x + name_w + 6.0,
                                    row_rect.center().y - parent_galley.size().y * 0.5,
                                ),
                                parent_galley,
                                pal.fg_dimmed,
                            );
                        }
                    }

                    let resp = resp
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(if is_ja {
                            format!("{rel}\n（ダブルクリックで開く）")
                        } else {
                            format!("{rel}\n(Double-click to open)")
                        });

                    if is_selected && prev_sel_idx != cur_sel_idx {
                        resp.scroll_to_me(None);
                    }
                    if resp.double_clicked() {
                        clicked_file = Some(path.clone());
                        if *status != GitFileStatus::Deleted {
                            open_request = Some((path.clone(), None));
                        }
                    } else if resp.clicked() {
                        clicked_file = Some(path.clone());
                    }
                }
            });

        if prev_sel_idx != cur_sel_idx {
            ui.ctx()
                .data_mut(|d| d.insert_temp(list_scroll_id, cur_sel_idx));
        }

        if let Some(sel) = clicked_file {
            self.git_panel.selected_file = Some(sel);
        }

        ui.separator();

        // 下段: 選択ファイルの簡易 Diff プレビュー
        let Some((sel_path, sel_status, sel_rel)) =
            self.git_panel.selected_file.as_ref().and_then(|sel| {
                changed_files
                    .iter()
                    .find(|(p, _, _)| p == sel)
                    .map(|(p, st, rel)| (p.clone(), *st, rel.clone()))
            })
        else {
            return;
        };

        let needs_rebuild = self.git_panel.cached_file.as_ref() != Some(&sel_path)
            || self.git_panel.cached_status != Some(sel_status)
            || self.git_panel.cached_is_ja != Some(is_ja)
            || self.git_panel.cached_generation != self.git_panel.generation;
        if needs_rebuild {
            self.git_panel.cached_preview = build_quick_diff_preview_for(
                &repo_root,
                &sel_path,
                sel_status,
                DEFAULT_CONTEXT_LINES,
                is_ja,
            );
            self.git_panel.cached_file = Some(sel_path.clone());
            self.git_panel.cached_status = Some(sel_status);
            self.git_panel.cached_is_ja = Some(is_ja);
            self.git_panel.cached_generation = self.git_panel.generation;
        }

        ui.label(
            egui::RichText::new(format!("Diff: {sel_rel}"))
                .color(pal.fg_dimmed)
                .size(11.0),
        );
        ui.add_space(2.0);

        let added_bg = GuiPalette::blend(pal.bg_panel, pal.accent_green, 0.16);
        let removed_bg = GuiPalette::blend(pal.bg_panel, pal.accent_red, 0.16);
        let hunk_bg = GuiPalette::blend(pal.bg_panel, pal.accent_blue, 0.14);

        egui::ScrollArea::both()
            .id_salt("git_quick_diff_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| match &self.git_panel.cached_preview {
                GitQuickDiffPreview::Empty => {}
                GitQuickDiffPreview::Notice(msg) => {
                    ui.label(egui::RichText::new(msg).color(pal.fg_dimmed).size(11.0));
                }
                GitQuickDiffPreview::Hunks(hunks) => {
                    for (h_idx, hunk) in hunks.iter().enumerate() {
                        if h_idx > 0 {
                            ui.add_space(4.0);
                        }
                        let header_resp = egui::Frame::NONE
                            .fill(hunk_bg)
                            .inner_margin(egui::Margin::symmetric(6, 2))
                            .show(ui, |ui| {
                                let label = egui::Label::new(
                                    egui::RichText::new(&hunk.header)
                                        .color(pal.accent_blue)
                                        .family(egui::FontFamily::Monospace)
                                        .size(10.5),
                                )
                                .wrap_mode(egui::TextWrapMode::Extend)
                                .sense(egui::Sense::click());
                                ui.add(label)
                            })
                            .inner;
                        if sel_status != GitFileStatus::Deleted {
                            let resp = header_resp
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .on_hover_text(tr(
                                    "クリックして該当行を開く",
                                    "Click to jump to this line",
                                ));
                            if resp.clicked() {
                                open_request = Some((sel_path.clone(), Some(hunk.start_line)));
                            }
                        }

                        for line in &hunk.lines {
                            let (prefix, text, fg, bg) = match line {
                                GitQuickDiffLine::Context(t) => {
                                    ("  ", t.as_str(), pal.fg_dimmed, Color32::TRANSPARENT)
                                }
                                GitQuickDiffLine::Removed(t) => {
                                    ("- ", t.as_str(), pal.accent_red, removed_bg)
                                }
                                GitQuickDiffLine::Added(t) => {
                                    ("+ ", t.as_str(), pal.accent_green, added_bg)
                                }
                            };
                            egui::Frame::NONE
                                .fill(bg)
                                .inner_margin(egui::Margin::symmetric(4, 0))
                                .show(ui, |ui| {
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(format!("{prefix}{text}"))
                                                .color(fg)
                                                .family(egui::FontFamily::Monospace)
                                                .size(11.0),
                                        )
                                        .wrap_mode(egui::TextWrapMode::Extend)
                                        .selectable(false),
                                    );
                                });
                        }
                    }
                }
            });

        if let Some((path, line)) = open_request {
            self.open_file_at_line(&path, line);
        }
    }

    /// 指定ファイルをエディタで開き、必要に応じて対象行（0-indexed）へジャンプします。
    fn open_file_at_line(&mut self, path: &Path, line: Option<usize>) {
        let need_open = self.core.file_path.as_ref().is_none_or(|p| p != path);
        if need_open {
            if self.core.buffer.is_modified() {
                self.core.new_tab(Some(path.to_path_buf()));
            } else if let Err(e) = self.core.open_file(path.to_path_buf()) {
                self.core.status_message = Some(if self.is_ja() {
                    format!("ファイル読込エラー: {e}")
                } else {
                    format!("Failed to open file: {e}")
                });
                return;
            }
        }

        self.core.show_preview = false;
        if let Some(target_line) = line {
            self.core.cursor.pos.line = target_line;
            self.core.cursor.pos.col = 0;
            self.core.clamp_cursor();
            self.core.scroll.0 = self.core.cursor.pos.line.saturating_sub(5);
            if let Some(win) = self.core.windows.get_mut(self.core.active_window) {
                win.cursor = self.core.cursor.clone();
                win.scroll = self.core.scroll;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_quick_diff_preview_untracked_and_binary() {
        let dir =
            std::env::temp_dir().join(format!("vivivi_sidebar_git_unit_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("一時ディレクトリ作成");

        // 1. 未追跡テキストファイル
        let untracked = dir.join("new.txt");
        std::fs::write(&untracked, "alpha\nbeta\n").expect("新規ファイル書込");
        match build_quick_diff_preview(&dir, &untracked, GitFileStatus::Untracked, 3) {
            GitQuickDiffPreview::Hunks(hunks) => {
                assert_eq!(hunks.len(), 1);
                assert_eq!(hunks[0].start_line, 0);
                assert_eq!(
                    hunks[0].lines,
                    vec![
                        GitQuickDiffLine::Added("alpha".to_string()),
                        GitQuickDiffLine::Added("beta".to_string()),
                    ]
                );
            }
            other => panic!("Untracked は Hunks になるべき: {other:?}"),
        }

        // 2. バイナリファイル
        let bin = dir.join("data.bin");
        std::fs::write(&bin, [0x89, 0x50, 0x4E, 0x47, 0x00, 0x01]).expect("バイナリ書込");
        match build_quick_diff_preview(&dir, &bin, GitFileStatus::Modified, 3) {
            GitQuickDiffPreview::Notice(msg) => assert!(msg.contains("バイナリ")),
            other => panic!("Binary は Notice になるべき: {other:?}"),
        }

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_build_quick_diff_preview_modified_hunk_with_context() {
        let dir =
            std::env::temp_dir().join(format!("vivivi_sidebar_git_hunk_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("一時ディレクトリ作成");

        let run_git = |args: &[&str]| {
            let status = std::process::Command::new("git")
                .args(args)
                .current_dir(&dir)
                .env("GIT_AUTHOR_NAME", "Test")
                .env("GIT_AUTHOR_EMAIL", "test@example.com")
                .env("GIT_COMMITTER_NAME", "Test")
                .env("GIT_COMMITTER_EMAIL", "test@example.com")
                .status()
                .expect("git 実行");
            assert!(status.success(), "git {args:?} failed");
        };

        run_git(&["init", "-q"]);
        let file = dir.join("sample.txt");
        let base = (1..=10)
            .map(|i| format!("line{i}"))
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        std::fs::write(&file, &base).expect("元ファイル書込");
        run_git(&["add", "sample.txt"]);
        run_git(&["commit", "-q", "-m", "init"]);

        let modified = base.replace("line5", "line5_changed");
        std::fs::write(&file, modified).expect("変更後ファイル書込");

        match build_quick_diff_preview(&dir, &file, GitFileStatus::Modified, 2) {
            GitQuickDiffPreview::Hunks(hunks) => {
                assert_eq!(hunks.len(), 1);
                assert_eq!(hunks[0].start_line, 4);
                assert_eq!(hunks[0].header, "@@ line 5 @@");
                assert!(
                    hunks[0]
                        .lines
                        .contains(&GitQuickDiffLine::Context("line3".to_string()))
                );
                assert!(
                    hunks[0]
                        .lines
                        .contains(&GitQuickDiffLine::Context("line4".to_string()))
                );
                assert!(
                    hunks[0]
                        .lines
                        .contains(&GitQuickDiffLine::Removed("line5".to_string()))
                );
                assert!(
                    hunks[0]
                        .lines
                        .contains(&GitQuickDiffLine::Added("line5_changed".to_string()))
                );
                assert!(
                    hunks[0]
                        .lines
                        .contains(&GitQuickDiffLine::Context("line6".to_string()))
                );
                assert!(
                    hunks[0]
                        .lines
                        .contains(&GitQuickDiffLine::Context("line7".to_string()))
                );
            }
            other => panic!("Modified は Hunks になるべき: {other:?}"),
        }

        let _ = std::fs::remove_dir_all(&dir);
    }
}
