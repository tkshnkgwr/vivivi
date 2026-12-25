//! プロジェクト内高速 Grep 検索モジュール。
//!
//! ViVi / OpenViVi の `:grep` コマンドに対応し、
//! 指定ディレクトリ配下のソースファイルを走査して正規表現マッチングを行い、
//! 該当行・列・マッチテキストの抽出および QuickFix 型ジャンプリストを提供します。

use regex::Regex;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// Grep 検索で既定除外されるフォルダ名一覧。
pub const DEFAULT_GREP_EXCLUDES: &[&str] = &["target", "node_modules", "build", "dist"];

/// 並列ファイル検索へ切り替える対象ファイル数の閾値。
const PARALLEL_SEARCH_THRESHOLD: usize = 16;

/// Grep 検索の安全ガード・実行オプション。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrepOptions {
    /// 読み込む 1 ファイルあたりの最大バイトサイズ
    pub max_file_size_bytes: u64,
    /// 収集する最大マッチ件数
    pub max_matches: usize,
    /// 走査する最大ファイル数
    pub max_files: usize,
    /// 再帰走査の最大ディレクトリ階層深さ
    pub max_depth: usize,
    /// 除外するフォルダ名・ワイルドカードパターン一覧（`*` / `?` 対応）
    pub exclude_patterns: Vec<String>,
    /// `.` で始まる隠しファイル・ディレクトリを除外するか
    pub exclude_hidden: bool,
}

impl Default for GrepOptions {
    fn default() -> Self {
        Self {
            max_file_size_bytes: 10 * 1024 * 1024, // 10 MB
            max_matches: 2_000,
            max_files: 50_000,
            max_depth: 32,
            exclude_patterns: DEFAULT_GREP_EXCLUDES
                .iter()
                .map(|s| (*s).to_string())
                .collect(),
            exclude_hidden: true,
        }
    }
}

/// キャンセル・上限情報付きの Grep 実行結果。
#[derive(Debug, Clone)]
pub struct GrepRunResult {
    /// マッチ結果セッション
    pub session: GrepSession,
    /// マッチ数または走査ファイル数の上限に達して打ち切ったか
    pub truncated: bool,
    /// キャンセル要求により中断したか
    pub cancelled: bool,
    /// 実際に内容を走査したファイル数
    pub scanned_files: usize,
}

/// 単一のマッチ結果。
///
/// ファイルパス、1-indexed の行番号および列番号、該当行テキスト、マッチ長を保持します。
///
/// # Examples
///
/// ```
/// use std::path::PathBuf;
/// use vivivi_modes::grep::GrepMatch;
///
/// let m = GrepMatch {
///     file_path: PathBuf::from("src/main.rs"),
///     lineno: 10,
///     col: 5,
///     line_text: "    println!(\"hello\");".to_string(),
///     match_len: 7,
/// };
/// assert_eq!(m.lineno, 10);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrepMatch {
    /// 一致したファイルのパス
    pub file_path: PathBuf,
    /// 1-indexed の行番号
    pub lineno: usize,
    /// 1-indexed の列番号（文字単位）
    pub col: usize,
    /// 該当行の文字列
    pub line_text: String,
    /// マッチした文字列の長さ（文字単位）
    pub match_len: usize,
}

/// Grep 検索結果セッション（QuickFix リスト）。
///
/// マッチ一覧を保持し、`:cnext` / `:cprev` のような順方向・逆方向の循環ナビゲーションを提供します。
///
/// # Examples
///
/// ```
/// use std::path::PathBuf;
/// use vivivi_modes::grep::{GrepMatch, GrepSession};
///
/// let mut session = GrepSession {
///     pattern: "fn".to_string(),
///     matches: vec![
///         GrepMatch {
///             file_path: PathBuf::from("a.rs"),
///             lineno: 1,
///             col: 1,
///             line_text: "fn main() {}".to_string(),
///             match_len: 2,
///         },
///     ],
///     current_idx: 0,
/// };
/// assert!(session.current_match().is_some());
/// ```
#[derive(Debug, Clone, Default)]
pub struct GrepSession {
    /// 検索に用いた正規表現パターン
    pub pattern: String,
    /// マッチ結果リスト
    pub matches: Vec<GrepMatch>,
    /// 現在選択されているマッチのインデックス（0-indexed）
    pub current_idx: usize,
}

impl GrepSession {
    /// 空の `GrepSession` を生成します。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_modes::grep::GrepSession;
    ///
    /// let session = GrepSession::new();
    /// assert!(session.matches.is_empty());
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// 現在選択されているマッチの参照を返します。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_modes::grep::GrepSession;
    ///
    /// let session = GrepSession::new();
    /// assert!(session.current_match().is_none());
    /// ```
    pub fn current_match(&self) -> Option<&GrepMatch> {
        self.matches.get(self.current_idx)
    }

    /// 次のマッチへ進めます（`:cnext` / `:cn`）。末尾に達した場合は先頭へループします。
    ///
    /// # Examples
    ///
    /// ```
    /// use std::path::PathBuf;
    /// use vivivi_modes::grep::{GrepMatch, GrepSession};
    ///
    /// let mut session = GrepSession {
    ///     pattern: "a".into(),
    ///     matches: vec![
    ///         GrepMatch {
    ///             file_path: PathBuf::from("a.rs"),
    ///             lineno: 1,
    ///             col: 1,
    ///             line_text: "a".into(),
    ///             match_len: 1,
    ///         },
    ///         GrepMatch {
    ///             file_path: PathBuf::from("b.rs"),
    ///             lineno: 2,
    ///             col: 1,
    ///             line_text: "a".into(),
    ///             match_len: 1,
    ///         },
    ///     ],
    ///     current_idx: 0,
    /// };
    /// assert_eq!(session.next().unwrap().lineno, 2);
    /// assert_eq!(session.next().unwrap().lineno, 1); // ループ
    /// ```
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&GrepMatch> {
        if self.matches.is_empty() {
            return None;
        }
        if self.current_idx + 1 < self.matches.len() {
            self.current_idx += 1;
        } else {
            self.current_idx = 0; // ループ
        }
        self.current_match()
    }

    /// 前のマッチへ戻します（`:cprev` / `:cp`）。先頭に達した場合は末尾へループします。
    ///
    /// # Examples
    ///
    /// ```
    /// use std::path::PathBuf;
    /// use vivivi_modes::grep::{GrepMatch, GrepSession};
    ///
    /// let mut session = GrepSession {
    ///     pattern: "a".into(),
    ///     matches: vec![
    ///         GrepMatch {
    ///             file_path: PathBuf::from("a.rs"),
    ///             lineno: 1,
    ///             col: 1,
    ///             line_text: "a".into(),
    ///             match_len: 1,
    ///         },
    ///         GrepMatch {
    ///             file_path: PathBuf::from("b.rs"),
    ///             lineno: 2,
    ///             col: 1,
    ///             line_text: "a".into(),
    ///             match_len: 1,
    ///         },
    ///     ],
    ///     current_idx: 0,
    /// };
    /// assert_eq!(session.prev().unwrap().lineno, 2); // 先頭から末尾へループ
    /// ```
    pub fn prev(&mut self) -> Option<&GrepMatch> {
        if self.matches.is_empty() {
            return None;
        }
        if self.current_idx > 0 {
            self.current_idx -= 1;
        } else {
            self.current_idx = self.matches.len() - 1; // ループ
        }
        self.current_match()
    }

    /// 指定インデックスのマッチを選択します。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_modes::grep::GrepSession;
    ///
    /// let mut session = GrepSession::new();
    /// assert!(session.select(5).is_none());
    /// ```
    pub fn select(&mut self, idx: usize) -> Option<&GrepMatch> {
        if idx < self.matches.len() {
            self.current_idx = idx;
            self.current_match()
        } else {
            None
        }
    }
}

/// バイナリバイト列（先頭 1 KiB に NUL 文字が含まれる）かを判定します。
fn is_binary_bytes(bytes: &[u8]) -> bool {
    let sample_len = bytes.len().min(1024);
    bytes[..sample_len].contains(&0)
}

/// 簡易ワイルドカード（`*` / `?`）マッチングを大文字小文字無視で行います。
fn wildcard_match(text: &str, pattern: &str) -> bool {
    let t: Vec<char> = text.chars().flat_map(|c| c.to_lowercase()).collect();
    let p: Vec<char> = pattern.chars().flat_map(|c| c.to_lowercase()).collect();
    let (mut ti, mut pi) = (0usize, 0usize);
    let mut star_idx: Option<usize> = None;
    let mut match_idx = 0usize;

    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            ti += 1;
            pi += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star_idx = Some(pi);
            match_idx = ti;
            pi += 1;
        } else if let Some(s) = star_idx {
            pi = s + 1;
            match_idx += 1;
            ti = match_idx;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

/// エントリ名またはルート相対パス（`/` 区切り）が除外パターンに一致するか判定します。
fn matches_exclude_pattern(name: &str, rel_path: &str, raw_pattern: &str) -> bool {
    let pat = raw_pattern
        .trim()
        .replace('\\', "/")
        .trim_start_matches("./")
        .trim_start_matches('/')
        .trim_end_matches('/')
        .to_string();
    if pat.is_empty() {
        return false;
    }
    if pat.contains('/') {
        let rel_norm = rel_path.replace('\\', "/");
        if rel_norm.eq_ignore_ascii_case(&pat) {
            return true;
        }
        let prefix = format!("{pat}/");
        if rel_norm
            .as_bytes()
            .get(..prefix.len())
            .is_some_and(|b| b.eq_ignore_ascii_case(prefix.as_bytes()))
        {
            return true;
        }
        wildcard_match(&rel_norm, &pat)
    } else {
        wildcard_match(name, &pat)
    }
}

/// 1 ファイルを 1 回だけ読み込み、バイナリ判定と正規表現検索を実行します。
///
/// バイナリファイルや UTF-8 として解釈できないファイルはスキップします。
fn search_single_file(
    path: &Path,
    re: &Regex,
    remaining_budget: usize,
    out: &mut Vec<GrepMatch>,
) -> (bool, bool) {
    let Ok(bytes) = fs::read(path) else {
        return (false, false);
    };
    if is_binary_bytes(&bytes) {
        return (false, false);
    }
    let Ok(content) = String::from_utf8(bytes) else {
        return (false, false);
    };

    let mut added = 0usize;
    let mut hit_limit = false;
    for (lineno, line) in content.lines().enumerate() {
        for mat in re.find_iter(line) {
            if added >= remaining_budget {
                hit_limit = true;
                return (true, hit_limit);
            }
            let col = line[..mat.start()].chars().count() + 1;
            out.push(GrepMatch {
                file_path: path.to_path_buf(),
                lineno: lineno + 1,
                col,
                line_text: line.to_string(),
                match_len: mat.as_str().chars().count(),
            });
            added += 1;
        }
    }
    (true, hit_limit)
}

/// バイナリファイル（先頭1KBに NUL 文字が含まれる等）かを判定します。
///
/// # Examples
///
/// ```rust,no_run
/// use vivivi_modes::grep::is_binary_file;
///
/// let is_bin = is_binary_file("path/to/binary.png");
/// ```
pub fn is_binary_file<P: AsRef<Path>>(path: P) -> bool {
    if let Ok(mut f) = fs::File::open(path) {
        use std::io::Read;
        let mut buf = [0u8; 1024];
        if let Ok(n) = f.read(&mut buf) {
            return is_binary_bytes(&buf[..n]);
        }
    }
    false
}

/// プロジェクトディレクトリ配下を安全ガード・キャンセル対応付きで走査し、正規表現に一致する行を抽出します。
///
/// 隠しディレクトリ（`.` 始まり）、除外パターンに一致するフォルダ／ファイル、
/// シンボリックリンク、Windows のリパースポイント／クラウドプレースホルダー、
/// サイズ上限超過ファイル、およびバイナリファイルは自動的に除外されます。
pub fn execute_grep_cancellable<P: AsRef<Path>>(
    root_dir: P,
    pattern: &str,
    ignore_case: bool,
    target_exts: &[&str],
    options: &GrepOptions,
    cancel: Option<&AtomicBool>,
) -> Result<GrepRunResult, String> {
    let root = root_dir.as_ref();
    if !root.is_dir() {
        return Err("指定されたパスはディレクトリではありません".into());
    }

    let regex_pattern = if ignore_case {
        format!("(?i){}", pattern)
    } else {
        pattern.to_string()
    };
    let re = Regex::new(&regex_pattern).map_err(|e| format!("無効な正規表現: {}", e))?;

    let active_excludes: Vec<&str> = options
        .exclude_patterns
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();

    let mut target_files = Vec::new();
    let mut stack = vec![(root.to_path_buf(), 0usize)];
    let mut truncated = false;
    let mut cancelled = false;

    'walk: while let Some((current, depth)) = stack.pop() {
        if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            cancelled = true;
            break;
        }
        if depth > options.max_depth {
            continue;
        }

        let entries = match fs::read_dir(&current) {
            Ok(e) => e,
            Err(_) => continue,
        };

        for entry in entries.flatten() {
            if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
                cancelled = true;
                break 'walk;
            }

            let path = entry.path();
            let file_name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default();

            if options.exclude_hidden && file_name.starts_with('.') {
                continue;
            }

            let rel_path = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            if active_excludes
                .iter()
                .any(|pat| matches_exclude_pattern(file_name, &rel_path, pat))
            {
                continue;
            }

            let ft = match entry.file_type() {
                Ok(ft) => ft,
                Err(_) => continue,
            };
            if ft.is_symlink() {
                continue;
            }

            let meta = match entry.metadata() {
                Ok(m) => m,
                Err(_) => continue,
            };
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0000_0400;
                const FILE_ATTRIBUTE_OFFLINE: u32 = 0x0000_1000;
                const FILE_ATTRIBUTE_RECALL_ON_OPEN: u32 = 0x0004_0000;
                const FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS: u32 = 0x0040_0000;
                let attrs = meta.file_attributes();
                if (attrs
                    & (FILE_ATTRIBUTE_REPARSE_POINT
                        | FILE_ATTRIBUTE_OFFLINE
                        | FILE_ATTRIBUTE_RECALL_ON_OPEN
                        | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS))
                    != 0
                {
                    continue;
                }
            }

            if ft.is_dir() {
                if depth < options.max_depth {
                    stack.push((path, depth + 1));
                }
            } else if ft.is_file() {
                if target_files.len() >= options.max_files {
                    truncated = true;
                    break 'walk;
                }

                let ext = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or_default()
                    .to_lowercase();

                if !target_exts.is_empty()
                    && !target_exts.iter().any(|&e| e.eq_ignore_ascii_case(&ext))
                {
                    continue;
                }

                if meta.len() > options.max_file_size_bytes {
                    continue;
                }

                target_files.push(path);
            }
        }
    }

    // 並列検索時にも結果セットを決定的にするため走査前にパス順へ整列
    target_files.sort();

    let mut matches = Vec::new();
    let mut scanned_files = 0usize;

    if !cancelled {
        if target_files.len() >= PARALLEL_SEARCH_THRESHOLD {
            let workers = std::thread::available_parallelism()
                .map(|n| n.get().min(4))
                .unwrap_or(2)
                .min(target_files.len());
            let next_idx = AtomicUsize::new(0);
            let total_matches = AtomicUsize::new(0);
            let hit_limit_flag = AtomicBool::new(false);
            let cancelled_flag = AtomicBool::new(false);
            let scanned_counter = AtomicUsize::new(0);

            let worker_results: Vec<Vec<GrepMatch>> = std::thread::scope(|scope| {
                let mut handles = Vec::with_capacity(workers);
                for _ in 0..workers {
                    let files_ref = &target_files;
                    let re_ref = &re;
                    let next_ref = &next_idx;
                    let total_ref = &total_matches;
                    let limit_ref = &hit_limit_flag;
                    let cancel_local_ref = &cancelled_flag;
                    let scanned_ref = &scanned_counter;
                    let max_matches = options.max_matches;

                    handles.push(scope.spawn(move || {
                        let mut local = Vec::new();
                        loop {
                            if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
                                cancel_local_ref.store(true, Ordering::Relaxed);
                                break;
                            }
                            if limit_ref.load(Ordering::Relaxed) {
                                break;
                            }
                            let idx = next_ref.fetch_add(1, Ordering::Relaxed);
                            let Some(path) = files_ref.get(idx) else {
                                break;
                            };
                            let current = total_ref.load(Ordering::Relaxed);
                            let budget = max_matches.saturating_sub(current);
                            let mut file_hits = Vec::new();
                            let (scanned, hit_limit) =
                                search_single_file(path, re_ref, budget, &mut file_hits);
                            if scanned {
                                scanned_ref.fetch_add(1, Ordering::Relaxed);
                            }
                            if hit_limit {
                                limit_ref.store(true, Ordering::Relaxed);
                            }
                            if !file_hits.is_empty() {
                                let prev = total_ref.fetch_add(file_hits.len(), Ordering::Relaxed);
                                if prev.saturating_add(file_hits.len()) > max_matches {
                                    limit_ref.store(true, Ordering::Relaxed);
                                }
                                local.extend(file_hits);
                            }
                        }
                        local
                    }));
                }
                handles.into_iter().filter_map(|h| h.join().ok()).collect()
            });

            scanned_files = scanned_counter.load(Ordering::Relaxed);
            if cancelled_flag.load(Ordering::Relaxed) {
                cancelled = true;
            }
            if hit_limit_flag.load(Ordering::Relaxed) {
                truncated = true;
            }
            for chunk in worker_results {
                matches.extend(chunk);
            }
        } else {
            for path in &target_files {
                if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
                    cancelled = true;
                    break;
                }
                let budget = options.max_matches.saturating_sub(matches.len());
                let (scanned, hit_limit) = search_single_file(path, &re, budget, &mut matches);
                if scanned {
                    scanned_files += 1;
                }
                if hit_limit {
                    truncated = true;
                    break;
                }
            }
        }
    }

    // ファイルパス・行番号・列順に整列し、並列実行で超過した分を切り詰める
    matches.sort_by(|a, b| {
        a.file_path
            .cmp(&b.file_path)
            .then_with(|| a.lineno.cmp(&b.lineno))
            .then_with(|| a.col.cmp(&b.col))
    });
    if matches.len() > options.max_matches {
        matches.truncate(options.max_matches);
        truncated = true;
    }

    Ok(GrepRunResult {
        session: GrepSession {
            pattern: pattern.to_string(),
            matches,
            current_idx: 0,
        },
        truncated,
        cancelled,
        scanned_files,
    })
}

/// プロジェクトディレクトリ配下を高速走査し、正規表現に一致する行を抽出します。
///
/// 隠しディレクトリ（`.` 始まり）やビルド成果物（`target/`, `node_modules/` など）、
/// シンボリックリンク、クラウドプレースホルダー、およびバイナリファイルは自動的に除外されます。
///
/// # Parameters
/// - `root_dir`: 検索起点となるルートディレクトリパス。
/// - `pattern`: 検索する正規表現パターン文字列。
/// - `ignore_case`: 大文字小文字を区別しないか (`true`)。
/// - `target_exts`: 対象拡張子スライス（空の場合は全テキストファイルを走査）。
///
/// # Errors
/// ルートパスがディレクトリでない場合、または正規表現パターンが無効な場合にエラーメッセージを返します。
///
/// # Examples
///
/// ```rust,no_run
/// use vivivi_modes::grep::execute_grep;
///
/// let session = execute_grep(".", "fn main", false, &["rs"]).unwrap();
/// println!("Found {} matches", session.matches.len());
/// ```
pub fn execute_grep<P: AsRef<Path>>(
    root_dir: P,
    pattern: &str,
    ignore_case: bool,
    target_exts: &[&str],
) -> Result<GrepSession, String> {
    execute_grep_cancellable(
        root_dir,
        pattern,
        ignore_case,
        target_exts,
        &GrepOptions::default(),
        None,
    )
    .map(|r| r.session)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn make_temp_dir(prefix: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "vivivi_grep_test_{prefix}_{}_{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn test_grep_session_nav() {
        let mut session = GrepSession {
            pattern: "test".into(),
            matches: vec![
                GrepMatch {
                    file_path: PathBuf::from("a.rs"),
                    lineno: 10,
                    col: 5,
                    line_text: "test 1".into(),
                    match_len: 4,
                },
                GrepMatch {
                    file_path: PathBuf::from("b.rs"),
                    lineno: 20,
                    col: 1,
                    line_text: "test 2".into(),
                    match_len: 4,
                },
            ],
            current_idx: 0,
        };

        assert_eq!(session.current_match().unwrap().lineno, 10);
        session.next();
        assert_eq!(session.current_match().unwrap().lineno, 20);
        session.next();
        assert_eq!(session.current_match().unwrap().lineno, 10); // ループ
        session.prev();
        assert_eq!(session.current_match().unwrap().lineno, 20);
    }

    #[test]
    fn test_grep_max_matches_truncates() {
        let dir = make_temp_dir("max_matches");
        fs::write(dir.join("a.txt"), "hit\nhit\nhit\nhit\nhit\n").unwrap();

        let opts = GrepOptions {
            max_matches: 3,
            ..GrepOptions::default()
        };
        let res = execute_grep_cancellable(&dir, "hit", false, &["txt"], &opts, None).unwrap();
        let _ = fs::remove_dir_all(&dir);

        assert!(res.truncated);
        assert!(!res.cancelled);
        assert_eq!(res.session.matches.len(), 3);
    }

    #[test]
    fn test_grep_skips_oversized_file() {
        let dir = make_temp_dir("oversized");
        fs::write(dir.join("small.txt"), "needle\n").unwrap();
        fs::write(dir.join("large.txt"), "needle ".repeat(50)).unwrap();

        let opts = GrepOptions {
            max_file_size_bytes: 32,
            ..GrepOptions::default()
        };
        let res = execute_grep_cancellable(&dir, "needle", false, &["txt"], &opts, None).unwrap();
        let _ = fs::remove_dir_all(&dir);

        assert!(!res.truncated);
        assert_eq!(res.session.matches.len(), 1);
        assert_eq!(res.scanned_files, 1);
    }

    #[test]
    fn test_grep_respects_cancel_flag() {
        let dir = make_temp_dir("cancel");
        fs::write(dir.join("a.md"), "hello\n").unwrap();

        let cancel = AtomicBool::new(true);
        let res = execute_grep_cancellable(
            &dir,
            "hello",
            false,
            &["md"],
            &GrepOptions::default(),
            Some(&cancel),
        )
        .unwrap();
        let _ = fs::remove_dir_all(&dir);

        assert!(res.cancelled);
        assert!(res.session.matches.is_empty());
    }

    #[test]
    fn test_grep_custom_exclude_patterns() {
        let dir = make_temp_dir("excludes");
        fs::create_dir_all(dir.join("generated")).unwrap();
        fs::create_dir_all(dir.join("sub/skip")).unwrap();
        fs::create_dir_all(dir.join("sub/keep")).unwrap();

        fs::write(dir.join("keep.js"), "needle\n").unwrap();
        fs::write(dir.join("bundle.min.js"), "needle\n").unwrap();
        fs::write(dir.join("generated/out.js"), "needle\n").unwrap();
        fs::write(dir.join("sub/skip/ignored.js"), "needle\n").unwrap();
        fs::write(dir.join("sub/keep/ok.js"), "needle\n").unwrap();

        let opts = GrepOptions {
            exclude_patterns: vec![
                "generated".to_string(),
                "*.min.js".to_string(),
                "sub/skip".to_string(),
            ],
            ..GrepOptions::default()
        };
        let res = execute_grep_cancellable(&dir, "needle", false, &[], &opts, None).unwrap();
        let _ = fs::remove_dir_all(&dir);

        let matched_names: Vec<String> = res
            .session
            .matches
            .iter()
            .map(|m| {
                m.file_path
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        assert_eq!(matched_names, vec!["keep.js", "ok.js"]);
    }

    #[test]
    fn test_grep_skips_binary_in_single_read() {
        let dir = make_temp_dir("binary_single_read");
        fs::write(dir.join("text.txt"), "token\n").unwrap();
        fs::write(dir.join("bin.txt"), b"token\x00binary_payload").unwrap();

        let res = execute_grep_cancellable(
            &dir,
            "token",
            false,
            &["txt"],
            &GrepOptions::default(),
            None,
        )
        .unwrap();
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(res.scanned_files, 1);
        assert_eq!(res.session.matches.len(), 1);
        assert_eq!(
            res.session.matches[0].file_path.file_name().unwrap(),
            "text.txt"
        );
    }

    #[test]
    fn test_grep_parallel_search_sorts_and_truncates() {
        let dir = make_temp_dir("parallel");
        for i in 0..24 {
            fs::write(dir.join(format!("file_{i:02}.txt")), "hit\nhit\n").unwrap();
        }

        let all =
            execute_grep_cancellable(&dir, "hit", false, &["txt"], &GrepOptions::default(), None)
                .unwrap();
        assert_eq!(all.scanned_files, 24);
        assert_eq!(all.session.matches.len(), 48);
        assert!(!all.truncated);
        // パス・行番号昇順に並んでいること
        let first = all.session.matches.first().unwrap();
        let last = all.session.matches.last().unwrap();
        assert_eq!(first.file_path.file_name().unwrap(), "file_00.txt");
        assert_eq!(first.lineno, 1);
        assert_eq!(last.file_path.file_name().unwrap(), "file_23.txt");
        assert_eq!(last.lineno, 2);

        let limited_opts = GrepOptions {
            max_matches: 10,
            ..GrepOptions::default()
        };
        let limited =
            execute_grep_cancellable(&dir, "hit", false, &["txt"], &limited_opts, None).unwrap();
        let _ = fs::remove_dir_all(&dir);

        assert!(limited.truncated);
        assert_eq!(limited.session.matches.len(), 10);
    }

    #[test]
    fn test_grep_multibyte_path_exclude_and_exact_limit() {
        let dir = make_temp_dir("multibyte_exact");
        let jp_dir = dir.join("日本語フォルダ");
        let skip_dir = jp_dir.join("skip");
        fs::create_dir_all(&skip_dir).unwrap();
        fs::write(jp_dir.join("hit1.txt"), "needle\n").unwrap();
        fs::write(jp_dir.join("hit2.txt"), "needle\n").unwrap();
        fs::write(skip_dir.join("no.txt"), "needle\n").unwrap();
        // 後続ファイルがあるがマッチなし（truncated 誤報されないこと）
        fs::write(jp_dir.join("zzz_empty.txt"), "nothing here\n").unwrap();

        let opts = GrepOptions {
            max_matches: 2,
            // 4バイト境界がマルチバイト文字の途中になる ASCII パターンでもパニックしないこと
            exclude_patterns: vec!["a/b".to_string(), "./日本語フォルダ/skip".to_string()],
            ..GrepOptions::default()
        };
        let res = execute_grep_cancellable(&dir, "needle", false, &["txt"], &opts, None).unwrap();
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(res.session.matches.len(), 2);
        assert!(
            !res.truncated,
            "ちょうど上限件数で後続にヒットがない場合は truncated=false のこと"
        );
    }
}
