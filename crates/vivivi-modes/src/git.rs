//! Zed 風 Git 統合（CLI ベース非同期ステータス・HEAD 行差分・Hunk 操作）モジュール。
//!
//! 外部クレート（`git2` 等）を追加せず、`git` CLI を静粛実行してリポジトリ状態を取得し、
//! メモリにキャッシュした `HEAD` テキストと現在バッファの高速 LCS 差分計算を提供します。

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::diff::{DiffType, diff_slices};

/// ファイルの Git ステータス種別（ツリー・タブバー色分け用）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GitFileStatus {
    /// 変更あり（ワークツリーまたはインデックスで変更）
    Modified,
    /// 新規追加（ステージング済み）
    Added,
    /// 未追跡ファイル（Untracked）
    Untracked,
    /// 削除済み
    Deleted,
    /// リネーム済み
    Renamed,
    /// マージ競合
    Conflicted,
    /// `.gitignore` で無視されたファイル／ディレクトリ
    Ignored,
}

impl GitFileStatus {
    /// ファイルツリーやタブのバッジ表示用 1 文字記号を返します。
    pub fn badge(self) -> &'static str {
        match self {
            GitFileStatus::Modified => "M",
            GitFileStatus::Added => "A",
            GitFileStatus::Untracked => "U",
            GitFileStatus::Deleted => "D",
            GitFileStatus::Renamed => "R",
            GitFileStatus::Conflicted => "!",
            GitFileStatus::Ignored => "",
        }
    }
}

/// エディタ左ガターに描画する 1 行分の Git Diff 状態。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitLineChange {
    /// `HEAD` から変更なし
    Unchanged,
    /// 新規追加された行（緑縦バー）
    Added,
    /// 変更された行（青/黄縦バー）
    Modified,
    /// この行の直前で 1 行以上が削除された（赤マーカー）
    DeletedAbove,
    /// この行の直後で 1 行以上が削除された（赤マーカー）
    DeletedBelow,
}

/// Hunk（連続した変更ブロック）の種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitHunkKind {
    /// 純粋な追加ブロック
    Added,
    /// 既存行の置換・変更ブロック
    Modified,
    /// 純粋な削除ブロック
    Deleted,
}

/// バッファ内の 1 つの Git 変更ブロック（Hunk）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitHunk {
    /// 現在バッファにおける開始行（0-indexed）
    pub start_line: usize,
    /// 現在バッファにおける終了行（0-indexed, 排他。純削除時は `start_line == end_line`）
    pub end_line: usize,
    /// `HEAD` 側の旧テキスト行一覧
    pub old_lines: Vec<String>,
    /// 現在バッファ側の新テキスト行一覧
    pub new_lines: Vec<String>,
    /// 変更種別
    pub kind: GitHunkKind,
}

/// アクティブバッファの Git 差分サマリー（ステータスバー表示用）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GitDiffSummary {
    /// 追加された行数
    pub added: usize,
    /// 削除された行数
    pub deleted: usize,
    /// 変更ブロック（Hunk）の総数
    pub hunk_count: usize,
}

/// リポジトリ全体の Git 状態スナップショット。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitRepoSnapshot {
    /// リポジトリルートディレクトリ（正規化済み）
    pub repo_root: PathBuf,
    /// 現在のブランチ名（detached HEAD 時は短縮コミットハッシュ）
    pub branch: String,
    /// 正規化パスごとのファイルステータス
    pub file_statuses: HashMap<PathBuf, GitFileStatus>,
    /// `.gitignore` 対象の正規化パス集合
    pub ignored_paths: HashSet<PathBuf>,
    /// 変更・未追跡ファイルを含む親ディレクトリ集合（折りたたみフォルダの色分け用）
    pub dirty_dirs: HashSet<PathBuf>,
    /// リポジトリ全体の合計追加行数（変更差分＋未追跡テキストファイル）
    pub total_added_lines: usize,
    /// リポジトリ全体の合計削除行数（変更差分）
    pub total_deleted_lines: usize,
}

impl GitRepoSnapshot {
    /// 指定されたパスの Git ステータスを O(1) で照会します。
    pub fn status_for_path(&self, path: &Path) -> Option<GitFileStatus> {
        let key = normalize_git_path(path);
        if let Some(&st) = self.file_statuses.get(&key) {
            return Some(st);
        }
        if self.ignored_paths.contains(&key) {
            return Some(GitFileStatus::Ignored);
        }
        // 親ディレクトリが ignored / untracked の場合も子へ継承する
        let mut cur = key.parent();
        while let Some(parent) = cur {
            if self.ignored_paths.contains(parent) {
                return Some(GitFileStatus::Ignored);
            }
            if matches!(
                self.file_statuses.get(parent),
                Some(GitFileStatus::Untracked)
            ) {
                return Some(GitFileStatus::Untracked);
            }
            if parent == self.repo_root {
                break;
            }
            cur = parent.parent();
        }
        // 変更を含むディレクトリであれば Modified として返す
        if self.dirty_dirs.contains(&key) {
            return Some(GitFileStatus::Modified);
        }
        None
    }
}

/// パスをクロスプラットフォーム比較用に正規化します（Windows の `\\?\` 除去・小文字化）。
pub fn normalize_git_path(path: &Path) -> PathBuf {
    let clean = strip_windows_verbatim_prefix(&canonical_or_original(path));
    #[cfg(windows)]
    {
        PathBuf::from(clean.replace('/', "\\").to_ascii_lowercase())
    }
    #[cfg(not(windows))]
    {
        PathBuf::from(clean)
    }
}

/// パスを可能な限り正規化（`canonicalize`）し、失敗時は元のパスを返します。
fn canonical_or_original(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

/// Windows の拡張長パスプレフィックス `\\?\` を除去した文字列を返します（大文字・小文字は保持）。
fn strip_windows_verbatim_prefix(path: &Path) -> String {
    let s = path.to_string_lossy();
    s.strip_prefix(r"\\?\").unwrap_or(&s).to_string()
}

/// `git` サブプロセスをコンソールウィンドウ非表示（Windows `CREATE_NO_WINDOW`）で生成します。
fn build_git_command(dir: &Path) -> Command {
    let mut cmd = Command::new("git");
    cmd.current_dir(dir);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// `git status --porcelain=v1 -z --ignored=matching` の生出力をパースします。
pub fn parse_porcelain_z(
    repo_root: &Path,
    raw: &[u8],
) -> (
    HashMap<PathBuf, GitFileStatus>,
    HashSet<PathBuf>,
    HashSet<PathBuf>,
) {
    let norm_root = normalize_git_path(repo_root);
    let mut statuses = HashMap::new();
    let mut ignored = HashSet::new();
    let mut dirty_dirs = HashSet::new();

    let mut entries = raw.split(|&b| b == 0).peekable();
    while let Some(entry) = entries.next() {
        if entry.len() < 4 {
            continue;
        }
        let x = entry[0] as char;
        let y = entry[1] as char;
        let rel_str = String::from_utf8_lossy(&entry[3..]);
        let trimmed = rel_str.trim_end_matches('/');
        if trimmed.is_empty() {
            continue;
        }

        // Rename / Copy (R / C) は -z 出力で次の NUL 区切りに元パスが続くため読み飛ばす
        if matches!(x, 'R' | 'C') || matches!(y, 'R' | 'C') {
            let _ = entries.next();
        }

        let full_path = repo_root.join(trimmed);
        let norm_path = normalize_git_path(&full_path);

        if x == '!' && y == '!' {
            ignored.insert(norm_path);
            continue;
        }

        let status = match (x, y) {
            ('?', '?') => GitFileStatus::Untracked,
            ('U', _) | (_, 'U') | ('A', 'A') | ('D', 'D') => GitFileStatus::Conflicted,
            ('R', _) | (_, 'R') => GitFileStatus::Renamed,
            ('A', _) => GitFileStatus::Added,
            ('D', _) | (_, 'D') => GitFileStatus::Deleted,
            _ => GitFileStatus::Modified,
        };

        statuses.insert(norm_path.clone(), status);

        // 親ディレクトリを dirty_dirs に登録
        let mut parent = norm_path.parent();
        while let Some(p) = parent {
            if p == norm_root {
                break;
            }
            dirty_dirs.insert(p.to_path_buf());
            parent = p.parent();
        }
    }

    (statuses, ignored, dirty_dirs)
}

/// `git diff --numstat` の生出力から合計 `(added, deleted)` 行数を集計します。
///
/// バイナリファイル（`-\t-\t<path>`）の行は集計対象外としてスキップします。
///
/// # Examples
/// ```
/// use vivivi_modes::git::parse_git_numstat;
///
/// let raw = b"12\t3\tsrc/main.rs\n-\t-\tassets/icon.png\n5\t0\tREADME.md\n";
/// assert_eq!(parse_git_numstat(raw), (17, 3));
/// ```
pub fn parse_git_numstat(raw: &[u8]) -> (usize, usize) {
    let mut added = 0usize;
    let mut deleted = 0usize;
    for line in String::from_utf8_lossy(raw).lines() {
        let mut parts = line.split('\t');
        let (Some(add_s), Some(del_s), Some(_path)) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        if let (Ok(a), Ok(d)) = (add_s.trim().parse::<usize>(), del_s.trim().parse::<usize>()) {
            added = added.saturating_add(a);
            deleted = deleted.saturating_add(d);
        }
    }
    (added, deleted)
}

/// 未追跡テキストファイル（または未追跡ディレクトリ配下）の行数を安全ガード付きで数えます。
///
/// 1 ファイルあたり 2 MiB 上限・先頭 8 KiB NUL バイナリ判定、
/// ディレクトリ再帰時は最大深さ 16・最大 500 ファイル・シンボリックリンク除外を適用します。
fn count_untracked_text_lines(path: &Path) -> usize {
    const MAX_BYTES: u64 = 2 * 1024 * 1024;
    const MAX_DEPTH: usize = 16;
    const MAX_FILES: usize = 500;

    fn count_single_file(file: &Path) -> usize {
        let Ok(meta) = std::fs::symlink_metadata(file) else {
            return 0;
        };
        if meta.file_type().is_symlink() || !meta.is_file() || meta.len() > MAX_BYTES {
            return 0;
        }
        let Ok(bytes) = std::fs::read(file) else {
            return 0;
        };
        let sample_len = bytes.len().min(8192);
        if bytes[..sample_len].contains(&0) {
            return 0;
        }
        String::from_utf8_lossy(&bytes).lines().count()
    }

    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return 0;
    };
    if meta.file_type().is_symlink() {
        return 0;
    }
    if meta.is_file() {
        return count_single_file(path);
    }
    if !meta.is_dir() {
        return 0;
    }

    let mut total_lines = 0usize;
    let mut visited_files = 0usize;
    let mut stack = vec![(path.to_path_buf(), 0usize)];
    while let Some((dir, depth)) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let child = entry.path();
            let Ok(child_meta) = std::fs::symlink_metadata(&child) else {
                continue;
            };
            if child_meta.file_type().is_symlink() {
                continue;
            }
            if child_meta.is_dir() {
                if depth < MAX_DEPTH {
                    stack.push((child, depth + 1));
                }
            } else if child_meta.is_file() {
                if visited_files >= MAX_FILES {
                    return total_lines;
                }
                visited_files += 1;
                total_lines = total_lines.saturating_add(count_single_file(&child));
            }
        }
    }
    total_lines
}

/// リポジトリ全体の追加／削除行数を集計します。
fn fetch_total_diff_stats(
    repo_root: &Path,
    file_statuses: &HashMap<PathBuf, GitFileStatus>,
) -> (usize, usize) {
    let (mut added, deleted) = match build_git_command(repo_root)
        .args(["diff", "--numstat", "HEAD"])
        .output()
    {
        Ok(out) if out.status.success() => parse_git_numstat(&out.stdout),
        _ => {
            // 初回コミット前等で HEAD が存在しない場合は cached + worktree を合算
            let staged = build_git_command(repo_root)
                .args(["diff", "--numstat", "--cached"])
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|o| parse_git_numstat(&o.stdout))
                .unwrap_or((0, 0));
            let unstaged = build_git_command(repo_root)
                .args(["diff", "--numstat"])
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|o| parse_git_numstat(&o.stdout))
                .unwrap_or((0, 0));
            (
                staged.0.saturating_add(unstaged.0),
                staged.1.saturating_add(unstaged.1),
            )
        }
    };

    for (path, status) in file_statuses {
        if *status == GitFileStatus::Untracked {
            added = added.saturating_add(count_untracked_text_lines(path));
        }
    }

    (added, deleted)
}

/// 指定ディレクトリが属する Git リポジトリのスナップショットを取得します。
///
/// Git 未導入環境やリポジトリ外ディレクトリの場合はエラーにせず `None` を返します。
pub fn fetch_repo_snapshot(dir: &Path) -> Option<GitRepoSnapshot> {
    let target_dir = if dir.is_file() { dir.parent()? } else { dir };
    if !target_dir.exists() {
        return None;
    }

    let root_out = build_git_command(target_dir)
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .ok()?;
    if !root_out.status.success() {
        return None;
    }
    let root_str = String::from_utf8_lossy(&root_out.stdout).trim().to_string();
    if root_str.is_empty() {
        return None;
    }
    let repo_root_raw = PathBuf::from(&root_str);
    let repo_root = normalize_git_path(&repo_root_raw);

    // ブランチ名取得（detached HEAD 時は短縮ハッシュ）
    let branch_out = build_git_command(&repo_root_raw)
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .output()
        .ok();
    let mut branch = branch_out
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "HEAD".to_string());
    if branch == "HEAD"
        && let Ok(hash_out) = build_git_command(&repo_root_raw)
            .args(["rev-parse", "--short", "HEAD"])
            .output()
        && hash_out.status.success()
    {
        let short = String::from_utf8_lossy(&hash_out.stdout).trim().to_string();
        if !short.is_empty() {
            branch = format!("@{short}");
        }
    }

    // ステータス取得
    let status_out = build_git_command(&repo_root_raw)
        .args(["status", "--porcelain=v1", "-z", "--ignored=matching"])
        .output()
        .ok()?;
    let (file_statuses, ignored_paths, dirty_dirs) = if status_out.status.success() {
        parse_porcelain_z(&repo_root_raw, &status_out.stdout)
    } else {
        (HashMap::new(), HashSet::new(), HashSet::new())
    };

    let (total_added_lines, total_deleted_lines) =
        fetch_total_diff_stats(&repo_root_raw, &file_statuses);

    Some(GitRepoSnapshot {
        repo_root,
        branch,
        file_statuses,
        ignored_paths,
        dirty_dirs,
        total_added_lines,
        total_deleted_lines,
    })
}

/// 指定ファイルの `HEAD` 時点の行リストを `git show HEAD:<rel_path>` で取得します。
///
/// 未追跡ファイルや初回コミット前のリポジトリでは `None` を返します。
pub fn fetch_head_file_lines(repo_root: &Path, file_path: &Path) -> Option<Vec<String>> {
    let rel_str = repo_relative_slash_path(repo_root, file_path)?;
    let spec = format!("HEAD:{rel_str}");
    let out = build_git_command(repo_root)
        .args(["show", &spec])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let content = String::from_utf8_lossy(&out.stdout);
    let lines: Vec<String> = content
        .lines()
        .map(|l| l.strip_suffix('\r').unwrap_or(l).to_string())
        .collect();
    Some(lines)
}

/// リポジトリルートからの `/` 区切り相対パスを算出します。
///
/// Git の `HEAD:<path>` 指定は Windows 上でも大文字・小文字を厳密に区別するため、
/// ルート接頭辞の照合のみ大文字・小文字を無視して行い、返却する相対パスには
/// 実ファイルの大文字・小文字をそのまま保持します。
pub fn repo_relative_slash_path(repo_root: &Path, file_path: &Path) -> Option<String> {
    let norm_root = normalize_git_path(repo_root);
    let norm_file = normalize_git_path(file_path);
    // リポジトリ配下であることの検証（Windows ではドライブ文字・大文字小文字差を吸収）
    let rel_norm = norm_file.strip_prefix(&norm_root).ok()?;
    let rel_len = rel_norm.components().count();
    if rel_len == 0 {
        return None;
    }

    // 大文字・小文字を保持した実パスから末尾 rel_len 個のコンポーネントを抽出
    let clean_file = PathBuf::from(strip_windows_verbatim_prefix(&canonical_or_original(
        file_path,
    )));
    let all_parts: Vec<String> = clean_file
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    if all_parts.len() < rel_len {
        return None;
    }
    let rel_parts = &all_parts[all_parts.len() - rel_len..];
    Some(rel_parts.join("/"))
}

/// `HEAD` の行リストと現在のバッファ行リストから、ガター Diff・Hunk 一覧・差分サマリーを計算します。
pub fn compute_git_diff(
    head_lines: &[String],
    current_lines: &[String],
) -> (Vec<GitLineChange>, Vec<GitHunk>, GitDiffSummary) {
    let mut line_changes = vec![GitLineChange::Unchanged; current_lines.len()];
    let mut hunks = Vec::new();
    let mut summary = GitDiffSummary::default();

    let diff_lines = diff_slices(head_lines, current_lines);
    let mut idx = 0;
    let mut cur_line_idx = 0usize;

    while idx < diff_lines.len() {
        if diff_lines[idx].diff_type == DiffType::Equal {
            idx += 1;
            cur_line_idx += 1;
            continue;
        }

        // 連続する Delete / Insert ブロックを 1 つの Hunk としてまとめる
        let hunk_start = cur_line_idx;
        let mut old_lines = Vec::new();
        let mut new_lines = Vec::new();

        while idx < diff_lines.len() && diff_lines[idx].diff_type != DiffType::Equal {
            match diff_lines[idx].diff_type {
                DiffType::Delete => {
                    old_lines.push(diff_lines[idx].text.clone());
                }
                DiffType::Insert => {
                    new_lines.push(diff_lines[idx].text.clone());
                    cur_line_idx += 1;
                }
                DiffType::Equal => unreachable!(),
            }
            idx += 1;
        }

        let hunk_end = cur_line_idx;
        summary.added += new_lines.len();
        summary.deleted += old_lines.len();

        let kind = match (old_lines.is_empty(), new_lines.is_empty()) {
            (true, false) => {
                for l in hunk_start..hunk_end.min(line_changes.len()) {
                    line_changes[l] = GitLineChange::Added;
                }
                GitHunkKind::Added
            }
            (false, true) => {
                if hunk_start < line_changes.len() {
                    line_changes[hunk_start] = GitLineChange::DeletedAbove;
                } else if !line_changes.is_empty() {
                    let last = line_changes.len() - 1;
                    line_changes[last] = GitLineChange::DeletedBelow;
                }
                GitHunkKind::Deleted
            }
            (false, false) => {
                let common = old_lines.len().min(new_lines.len());
                for l in hunk_start..(hunk_start + common).min(line_changes.len()) {
                    line_changes[l] = GitLineChange::Modified;
                }
                for l in (hunk_start + common)..hunk_end.min(line_changes.len()) {
                    line_changes[l] = GitLineChange::Added;
                }
                GitHunkKind::Modified
            }
            (true, true) => continue,
        };

        hunks.push(GitHunk {
            start_line: hunk_start,
            end_line: hunk_end,
            old_lines,
            new_lines,
            kind,
        });
    }

    summary.hunk_count = hunks.len();
    (line_changes, hunks, summary)
}

/// 現在行より後ろにある次の Hunk のインデックスを返します（末尾を超えたら先頭へラップ）。
pub fn find_next_hunk_index(hunks: &[GitHunk], current_line: usize) -> Option<usize> {
    if hunks.is_empty() {
        return None;
    }
    hunks
        .iter()
        .position(|h| h.start_line > current_line)
        .or(Some(0))
}

/// 現在行より前にある前の Hunk のインデックスを返します（先頭を超えたら末尾へラップ）。
pub fn find_prev_hunk_index(hunks: &[GitHunk], current_line: usize) -> Option<usize> {
    if hunks.is_empty() {
        return None;
    }
    hunks
        .iter()
        .rposition(|h| h.start_line < current_line)
        .or(Some(hunks.len() - 1))
}

/// 指定行を含む（または最も近い）Hunk のインデックスを返します。
pub fn find_hunk_at_or_nearest(hunks: &[GitHunk], line: usize) -> Option<usize> {
    if hunks.is_empty() {
        return None;
    }
    // まず範囲内に含まれる Hunk を探索
    if let Some(idx) = hunks.iter().position(|h| {
        if h.start_line == h.end_line {
            line == h.start_line || line.saturating_add(1) == h.start_line
        } else {
            line >= h.start_line && line < h.end_line
        }
    }) {
        return Some(idx);
    }
    // 範囲外なら距離が最小の Hunk を返す
    hunks
        .iter()
        .enumerate()
        .min_by_key(|(_, h)| h.start_line.abs_diff(line))
        .map(|(i, _)| i)
}

/// 指定 Hunk の変更を取り消し、`HEAD` 側の内容へ戻した新しい行リストを生成します。
pub fn apply_revert_hunk(current_lines: &[String], hunk: &GitHunk) -> Vec<String> {
    let start = hunk.start_line.min(current_lines.len());
    let end = hunk.end_line.min(current_lines.len()).max(start);
    let mut result =
        Vec::with_capacity(current_lines.len().saturating_sub(end - start) + hunk.old_lines.len());
    result.extend_from_slice(&current_lines[..start]);
    result.extend_from_slice(&hunk.old_lines);
    result.extend_from_slice(&current_lines[end..]);
    result
}

/// 指定ファイルを `git add -- <path>` でステージングします。
pub fn stage_file(repo_root: &Path, file_path: &Path) -> Result<(), String> {
    let rel = repo_relative_slash_path(repo_root, file_path)
        .ok_or_else(|| "ファイルが Git リポジトリ外にあります".to_string())?;
    let out = build_git_command(repo_root)
        .args(["add", "--", &rel])
        .output()
        .map_err(|e| format!("git add の実行に失敗しました: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(format!("git add エラー: {stderr}"))
    }
}

/// 指定ファイルを `git reset HEAD -- <path>` でアンステージングします。
pub fn unstage_file(repo_root: &Path, file_path: &Path) -> Result<(), String> {
    let rel = repo_relative_slash_path(repo_root, file_path)
        .ok_or_else(|| "ファイルが Git リポジトリ外にあります".to_string())?;
    let out = build_git_command(repo_root)
        .args(["reset", "HEAD", "--", &rel])
        .output()
        .map_err(|e| format!("git reset の実行に失敗しました: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(format!("git reset エラー: {stderr}"))
    }
}
