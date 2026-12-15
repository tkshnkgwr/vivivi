//! 自動アップデート処理用の軽量ファイルロガー（依存追加なし・1世代サイズローテーション対応）。
//!
//! Windows GUI（`#![windows_subsystem = "windows"]`）や TUI 代替画面実行時は標準エラー出力を
//! 確認できないため、チェック・ダウンロード・SHA-256 検証・スワップ・再起動・掃除の主要イベントを
//! タイムスタンプ付きでファイルへ追記します。

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

/// ログファイルの既定サイズ上限（256 KiB）。超過時は 1 世代（`*.old`）へローテートします。
pub const DEFAULT_MAX_LOG_BYTES: u64 = 256 * 1024;

/// ログの重要度レベル。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    /// 通常の処理経過
    Info,
    /// 処理継続可能な警告（ペアバイナリ置換失敗やリトライ等）
    Warn,
    /// 処理失敗・エラー
    Error,
}

impl LogLevel {
    fn as_str(self) -> &'static str {
        match self {
            Self::Info => "INFO",
            Self::Warn => "WARN",
            Self::Error => "ERROR",
        }
    }
}

static LOG_WRITE_LOCK: Mutex<()> = Mutex::new(());

/// 指定 UNIX エポック秒を UTC の `YYYY-MM-DD HH:MM:SSZ` 形式文字列へ変換します。
pub fn format_utc_timestamp(secs: u64) -> String {
    let days = (secs / 86400) as i64;
    let day_secs = secs % 86400;
    let hour = day_secs / 3600;
    let min = (day_secs % 3600) / 60;
    let sec = day_secs % 60;

    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u32;
    let yoe = (doe - doe / 1024 + doe / 1461 - doe / 142401) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };

    format!("{y:04}-{m:02}-{d:02} {hour:02}:{min:02}:{sec:02}Z")
}

/// ローテート先の旧世代ログファイルパス（`<path>.old`）を返します。
pub fn rotated_log_path(path: &Path) -> PathBuf {
    let mut os = path.as_os_str().to_os_string();
    os.push(".old");
    PathBuf::from(os)
}

/// 指定ファイルへ 1 行ログを追記します（既定上限 [`DEFAULT_MAX_LOG_BYTES`] で 1 世代ローテート）。
///
/// ログ書き込みの失敗はアップデート処理本体を妨げないよう静かに無視します。
pub fn append_log(path: &Path, level: LogLevel, message: &str) {
    append_log_with_limit(path, level, message, DEFAULT_MAX_LOG_BYTES);
}

/// 上限バイト数を明示して 1 行ログを追記します。
///
/// 既存ファイルサイズが `max_bytes` 以上の場合は `<path>.old` へ 1 世代ローテートしてから
/// 新規ファイルへ書き込みます。
pub fn append_log_with_limit(path: &Path, level: LogLevel, message: &str, max_bytes: u64) {
    let _guard = LOG_WRITE_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        let _ = fs::create_dir_all(parent);
    }

    if max_bytes > 0
        && let Ok(meta) = fs::metadata(path)
        && meta.len() >= max_bytes
    {
        let old_path = rotated_log_path(path);
        let _ = fs::remove_file(&old_path);
        let _ = fs::rename(path, &old_path);
    }

    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let ts = format_utc_timestamp(now_secs);
    let pid = std::process::id();
    let single_line = message.replace(['\r', '\n'], " ");

    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(
            file,
            "[{ts}] [{}] [pid={pid}] {single_line}",
            level.as_str()
        );
    }
}

/// `log_path` が設定されている場合のみログを追記する内部ヘルパー。
pub(crate) fn log_if_configured(
    log_path: Option<&Path>,
    level: LogLevel,
    message: impl AsRef<str>,
) {
    if let Some(path) = log_path {
        append_log(path, level, message.as_ref());
    }
}
