//! プロジェクト内高速 Grep 検索モジュール。
//!
//! ViVi / OpenViVi の `:grep` コマンドに対応し、
//! 指定ディレクトリ配下のソースファイルを走査して正規表現マッチングを行い、
//! 該当行・列・マッチテキストの抽出および QuickFix 型ジャンプリストを提供します。

use regex::Regex;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

/// Grep 検索の安全ガード・実行オプション。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GrepOptions {
    /// 読み込む 1 ファイルあたりの最大バイトサイズ
    pub max_file_size_bytes: u64,
    /// 収集する最大マッチ件数
    pub max_matches: usize,
    /// 走査する最大ファイル数
    pub max_files: usize,
    /// 再帰走査の最大ディレクトリ階層深さ
    pub max_depth: usize,
}

impl Default for GrepOptions {
    fn default() -> Self {
        Self {
            max_file_size_bytes: 10 * 1024 * 1024, // 10 MB
            max_matches: 2_000,
            max_files: 50_000,
            max_depth: 32,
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
            return buf[..n].contains(&0);
        }
    }
    false
}

/// プロジェクトディレクトリ配下を安全ガード・キャンセル対応付きで走査し、正規表現に一致する行を抽出します。
///
/// 隠しディレクトリ（`.` 始まり）、ビルド成果物（`target/`, `node_modules/` など）、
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

    let mut matches = Vec::new();
    let mut stack = vec![(root.to_path_buf(), 0usize)];
    let mut scanned_files = 0usize;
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

            // 隠しフォルダ・ビルド成果物ディレクトリの除外
            if file_name.starts_with('.')
                || file_name == "target"
                || file_name == "node_modules"
                || file_name == "build"
                || file_name == "dist"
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
                if scanned_files >= options.max_files {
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

                if is_binary_file(&path) {
                    continue;
                }

                scanned_files += 1;

                if let Ok(content) = fs::read_to_string(&path) {
                    for (lineno, line) in content.lines().enumerate() {
                        for mat in re.find_iter(line) {
                            let col = line[..mat.start()].chars().count() + 1;
                            matches.push(GrepMatch {
                                file_path: path.clone(),
                                lineno: lineno + 1,
                                col,
                                line_text: line.to_string(),
                                match_len: mat.as_str().chars().count(),
                            });
                            if matches.len() >= options.max_matches {
                                truncated = true;
                                break 'walk;
                            }
                        }
                    }
                }
            }
        }
    }

    // ファイルパス・行番号順に整列
    matches.sort_by(|a, b| {
        a.file_path
            .cmp(&b.file_path)
            .then_with(|| a.lineno.cmp(&b.lineno))
            .then_with(|| a.col.cmp(&b.col))
    });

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
}
