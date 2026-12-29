//! Zed 風 Git 統合（非同期リポジトリ状態取得・リアルタイム HEAD Diff・Hunk ナビゲーション・Revert/Stage）モジュール。

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};

use vivivi_modes::git::{
    GitDiffSummary, GitFileStatus, GitHunk, GitLineChange, GitRepoSnapshot, apply_revert_hunk,
    compute_git_diff, fetch_head_file_lines, fetch_repo_snapshot, find_hunk_at_or_nearest,
    find_next_hunk_index, find_prev_hunk_index, stage_file, unstage_file,
};

use super::App;

/// バックグラウンド Git 走査スレッドからメインスレッドへ返す結果ペイロード。
#[derive(Debug)]
pub(crate) struct GitAsyncResult {
    pub snapshot: Option<GitRepoSnapshot>,
    pub head_lines: Option<Vec<String>>,
    pub target_file: Option<PathBuf>,
}

/// 非同期 Git 結果受信チャネル型。
pub(crate) type GitResultReceiver = Receiver<GitAsyncResult>;

impl App {
    /// バックグラウンドスレッドで Git リポジトリ状態およびアクティブファイルの `HEAD` 内容を取得します。
    ///
    /// テストビルドでは外部プロセス起動を避けるため、同期呼び出し（`refresh_git_sync`）を利用できます。
    pub fn request_git_refresh(&mut self, dir_override: Option<PathBuf>) {
        let target_file = self.file_path.clone();
        let search_dir = dir_override
            .or_else(|| {
                target_file
                    .as_ref()
                    .and_then(|p| p.parent().map(PathBuf::from))
            })
            .or_else(|| std::env::current_dir().ok());

        let Some(dir) = search_dir else {
            return;
        };

        let (tx, rx) = channel();
        self.git_rx = Some(rx);

        let _ = std::thread::Builder::new()
            .name("vivivi-git-refresh".to_string())
            .spawn(move || {
                let snapshot = fetch_repo_snapshot(&dir);
                let head_lines = match (&snapshot, &target_file) {
                    (Some(snap), Some(file)) => fetch_head_file_lines(&snap.repo_root, file),
                    _ => None,
                };
                let _ = tx.send(GitAsyncResult {
                    snapshot,
                    head_lines,
                    target_file,
                });
            });
    }

    /// 同期的に Git リポジトリ状態と現在ファイルの `HEAD` 内容を取得・反映します（テスト・即時確認用）。
    pub fn refresh_git_sync(&mut self, dir_override: Option<PathBuf>) {
        let target_file = self.file_path.clone();
        let search_dir = dir_override
            .or_else(|| {
                target_file
                    .as_ref()
                    .and_then(|p| p.parent().map(PathBuf::from))
            })
            .or_else(|| std::env::current_dir().ok());
        let Some(dir) = search_dir else {
            return;
        };

        let snapshot = fetch_repo_snapshot(&dir);
        let head_lines = match (&snapshot, &target_file) {
            (Some(snap), Some(file)) => fetch_head_file_lines(&snap.repo_root, file),
            _ => None,
        };
        self.apply_git_payload(GitAsyncResult {
            snapshot,
            head_lines,
            target_file,
        });
    }

    /// バックグラウンドの Git 走査が進行中かどうかを返します。
    pub fn is_git_refresh_pending(&self) -> bool {
        self.git_rx.is_some()
    }

    /// バックグラウンド Git 走査の完了結果をポーリングして反映します。
    ///
    /// 状態が更新された場合は `true` を返します。
    pub fn poll_git(&mut self) -> bool {
        let Some(ref rx) = self.git_rx else {
            return false;
        };
        match rx.try_recv() {
            Ok(payload) => {
                self.git_rx = None;
                self.apply_git_payload(payload);
                true
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.git_rx = None;
                false
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => false,
        }
    }

    fn apply_git_payload(&mut self, payload: GitAsyncResult) {
        self.git_snapshot = payload.snapshot;
        if payload.target_file == self.file_path {
            self.git_head_lines = payload.head_lines;
            self.git_last_revision = None;
            self.recompute_git_diff();
        }
    }

    /// バッファ変更時（リビジョン変化時）のみキャッシュ済み `HEAD` テキストとの差分を再計算します。
    pub fn sync_git_diff_if_dirty(&mut self) {
        let rev = self.buffer.revision();
        if self.git_last_revision == Some(rev) {
            return;
        }
        self.recompute_git_diff();
    }

    /// `GapBuffer::all_lines()` から末尾改行由来の終端ダミー空行を除いた実質行一覧を返します。
    fn effective_buffer_lines(&self) -> (Vec<String>, bool) {
        let mut lines = self.buffer.all_lines();
        let has_trailing_newline = self.buffer.to_string().ends_with('\n');
        if has_trailing_newline && lines.last().is_some_and(|l| l.is_empty()) {
            lines.pop();
        }
        (lines, has_trailing_newline)
    }

    /// キャッシュ済み `HEAD` テキストと現在バッファから行単位 Git Diff・Hunk・サマリーを再計算します。
    pub fn recompute_git_diff(&mut self) {
        self.git_last_revision = Some(self.buffer.revision());
        if self.is_large_file_mode {
            self.git_line_changes.clear();
            self.git_hunks.clear();
            self.git_diff_summary = GitDiffSummary::default();
            return;
        }

        let Some(ref head_lines) = self.git_head_lines else {
            self.git_line_changes.clear();
            self.git_hunks.clear();
            self.git_diff_summary = GitDiffSummary::default();
            return;
        };

        let (current_lines, _) = self.effective_buffer_lines();
        let (changes, hunks, summary) = compute_git_diff(head_lines, &current_lines);
        self.git_line_changes = changes;
        self.git_hunks = hunks;
        self.git_diff_summary = summary;

        // ポップアップ表示中の Hunk インデックスを安全な範囲へクランプ
        if self.git_hunks.is_empty() {
            self.active_git_hunk_idx = None;
        } else if let Some(idx) = self.active_git_hunk_idx
            && idx >= self.git_hunks.len()
        {
            self.active_git_hunk_idx = Some(self.git_hunks.len() - 1);
        }
    }

    /// 指定されたファイルまたはディレクトリの Git ステータスを返します。
    pub fn git_status_for_path(&self, path: &Path) -> Option<GitFileStatus> {
        self.git_snapshot
            .as_ref()
            .and_then(|snap| snap.status_for_path(path))
    }

    /// 指定行（0-indexed）の Git ガター差分状態を返します。
    pub fn git_line_change_at(&self, line_idx: usize) -> GitLineChange {
        self.git_line_changes
            .get(line_idx)
            .copied()
            .unwrap_or(GitLineChange::Unchanged)
    }

    /// 次の Git Hunk へカーソルを移動します（`]c` / `:gitnext`）。
    pub fn jump_next_git_hunk(&mut self) -> bool {
        self.sync_git_diff_if_dirty();
        let Some(next_idx) = find_next_hunk_index(&self.git_hunks, self.cursor.pos.line) else {
            self.status_message = Some(
                self.tr("Git の変更箇所 (Hunk) はありません", "No Git hunks")
                    .to_string(),
            );
            return false;
        };
        self.jump_to_git_hunk_index(next_idx);
        true
    }

    /// 前の Git Hunk へカーソルを移動します（`[c` / `:gitprev`）。
    pub fn jump_prev_git_hunk(&mut self) -> bool {
        self.sync_git_diff_if_dirty();
        let Some(prev_idx) = find_prev_hunk_index(&self.git_hunks, self.cursor.pos.line) else {
            self.status_message = Some(
                self.tr("Git の変更箇所 (Hunk) はありません", "No Git hunks")
                    .to_string(),
            );
            return false;
        };
        self.jump_to_git_hunk_index(prev_idx);
        true
    }

    /// 指定インデックスの Hunk 先頭行へジャンプし、スクロール位置を中央付近へ合わせます。
    pub fn jump_to_git_hunk_index(&mut self, hunk_idx: usize) {
        let Some((start_line, added_len, deleted_len)) = self
            .git_hunks
            .get(hunk_idx)
            .map(|h| (h.start_line, h.new_lines.len(), h.old_lines.len()))
        else {
            return;
        };
        let max_line = self.buffer.line_count().saturating_sub(1);
        let target_line = start_line.min(max_line);
        self.cursor.pos.line = target_line;
        self.cursor.pos.col = 0;
        self.clamp_cursor();
        self.scroll.0 = target_line.saturating_sub(10);
        if let Some(win) = self.windows.get_mut(self.active_window) {
            win.cursor = self.cursor.clone();
            win.scroll = self.scroll;
        }
        self.active_git_hunk_idx = Some(hunk_idx);
        self.status_message = Some(format!(
            "Git Hunk {}/{} (L{}: +{} -{})",
            hunk_idx + 1,
            self.git_hunks.len(),
            target_line + 1,
            added_len,
            deleted_len
        ));
    }

    /// カーソル位置（または最寄り）の Hunk Diff プレビューポップアップを開きます（`:gitdiff` / `:hunk`）。
    pub fn open_git_hunk_popup(&mut self) {
        self.open_git_hunk_popup_at(self.cursor.pos.line);
    }

    /// 指定行を含む（または最寄りの）Hunk Diff プレビューポップアップを開きます（ガタークリック等）。
    pub fn open_git_hunk_popup_at(&mut self, line: usize) {
        self.sync_git_diff_if_dirty();
        let Some(idx) = find_hunk_at_or_nearest(&self.git_hunks, line) else {
            self.status_message = Some(
                self.tr(
                    "表示できる Git 差分 (Hunk) がありません",
                    "No Git hunk to display",
                )
                .to_string(),
            );
            self.show_git_hunk_popup = false;
            self.active_git_hunk_idx = None;
            return;
        };
        self.active_git_hunk_idx = Some(idx);
        self.show_git_hunk_popup = true;
    }

    /// 現在表示中またはカーソル位置の Hunk を取得します。
    pub fn current_git_hunk(&self) -> Option<(usize, &GitHunk)> {
        let idx = self
            .active_git_hunk_idx
            .filter(|&i| i < self.git_hunks.len())
            .or_else(|| find_hunk_at_or_nearest(&self.git_hunks, self.cursor.pos.line))?;
        self.git_hunks.get(idx).map(|h| (idx, h))
    }

    /// 指定（または現在カーソル位置）の Hunk の変更を取り消し、`HEAD` 側の内容へ戻します（`:gitrevert`）。
    pub fn revert_git_hunk(&mut self, hunk_idx: Option<usize>) -> Result<(), String> {
        if self.guard_read_only() {
            return Err(self
                .tr(
                    "読み込み専用バッファのため Hunk を取り消せません",
                    "Cannot revert hunk in read-only buffer",
                )
                .to_string());
        }
        self.sync_git_diff_if_dirty();
        let idx = hunk_idx
            .or(self.active_git_hunk_idx)
            .or_else(|| find_hunk_at_or_nearest(&self.git_hunks, self.cursor.pos.line))
            .ok_or_else(|| {
                self.tr(
                    "取り消す Git 差分 (Hunk) がありません",
                    "No Git hunk to revert",
                )
                .to_string()
            })?;
        let hunk = self.git_hunks.get(idx).cloned().ok_or_else(|| {
            self.tr("指定された Hunk が見つかりません", "Hunk not found")
                .to_string()
        })?;

        let (current_lines, had_trailing_newline) = self.effective_buffer_lines();
        let reverted_lines = apply_revert_hunk(&current_lines, &hunk);
        let mut new_text = reverted_lines.join("\n");
        if had_trailing_newline && !new_text.is_empty() {
            new_text.push('\n');
        }

        let total_chars = self.buffer.len();
        if total_chars > 0 {
            self.buffer.delete_range(0, total_chars);
        }
        if !new_text.is_empty() {
            self.buffer.insert_text(0, &new_text);
        }

        let max_line = self.buffer.line_count().saturating_sub(1);
        self.cursor.pos.line = hunk.start_line.min(max_line);
        self.cursor.pos.col = 0;
        self.clamp_cursor();
        if let Some(win) = self.windows.get_mut(self.active_window) {
            win.cursor = self.cursor.clone();
            win.scroll = self.scroll;
        }
        self.recompute_git_diff();
        if self.git_hunks.is_empty() {
            self.show_git_hunk_popup = false;
            self.active_git_hunk_idx = None;
        }
        let hunk_no = idx + 1;
        self.status_message = Some(if self.is_ja() {
            format!("↩ Hunk #{hunk_no} を HEAD の内容へ取り消しました（u で元に戻せます）")
        } else {
            format!("Reverted Hunk #{hunk_no} to HEAD (u to undo)")
        });
        Ok(())
    }

    /// 現在開いているファイルを `git add` でステージングします（`:gitadd`）。
    pub fn stage_current_file(&mut self) -> Result<(), String> {
        let Some(path) = self.file_path.clone() else {
            return Err(self
                .tr("ファイルが保存されていません", "File is not saved")
                .to_string());
        };
        self.stage_file_path(&path)
    }

    /// 指定パスのファイルを `git add` でステージングします（サイドバー右クリック等）。
    pub fn stage_file_path(&mut self, path: &Path) -> Result<(), String> {
        let repo_root = self
            .git_snapshot
            .as_ref()
            .map(|s| s.repo_root.clone())
            .ok_or_else(|| {
                self.tr("Git リポジトリ内ではありません", "Not in a Git repository")
                    .to_string()
            })?;
        stage_file(&repo_root, path)?;
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
        self.status_message = Some(if self.is_ja() {
            format!("➕ Git ステージング完了: {name}")
        } else {
            format!("Staged: {name}")
        });
        self.request_git_refresh(Some(repo_root));
        Ok(())
    }

    /// 現在開いているファイルを `git reset HEAD` でアンステージングします（`:gitunstage`）。
    pub fn unstage_current_file(&mut self) -> Result<(), String> {
        let Some(path) = self.file_path.clone() else {
            return Err(self
                .tr("ファイルが保存されていません", "File is not saved")
                .to_string());
        };
        let repo_root = self
            .git_snapshot
            .as_ref()
            .map(|s| s.repo_root.clone())
            .ok_or_else(|| {
                self.tr("Git リポジトリ内ではありません", "Not in a Git repository")
                    .to_string()
            })?;
        unstage_file(&repo_root, &path)?;
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
        self.status_message = Some(if self.is_ja() {
            format!("➖ Git アンステージング完了: {name}")
        } else {
            format!("Unstaged: {name}")
        });
        self.request_git_refresh(Some(repo_root));
        Ok(())
    }
}
