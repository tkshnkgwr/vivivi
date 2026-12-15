//! 起動時の残存旧バイナリ (*.old) および一時ステージングディレクトリの自動クリーンアップ

use crate::log::{LogLevel, log_if_configured};
use std::fs;
use std::path::Path;
use std::time::Duration;

/// 指定ディレクトリ内の *.old ファイルを探索して削除を試みる
pub fn cleanup_old_files_in_dir(dir: &Path) -> usize {
    cleanup_old_files_in_dir_with_retry(dir, 0, 0)
}

/// 指定ディレクトリ内の *.old ファイルを探索し、ロック残存時はリトライ付きで削除を試みます。
///
/// `*.old` ファイルが存在しない場合はリトライ待機を行わず即座に `0` を返します。
pub fn cleanup_old_files_in_dir_with_retry(dir: &Path, max_retries: u32, delay_ms: u64) -> usize {
    let mut removed_count = 0;

    for attempt in 0..=max_retries {
        let entries = match fs::read_dir(dir) {
            Ok(e) => e,
            Err(_) => return removed_count,
        };

        let mut remaining_locked = 0;
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file()
                && let Some(file_name) = path.file_name().and_then(|n| n.to_str())
                && file_name.ends_with(".old")
            {
                if fs::remove_file(&path).is_ok() {
                    removed_count += 1;
                } else {
                    remaining_locked += 1;
                }
            }
        }

        if remaining_locked == 0 || attempt == max_retries {
            break;
        }
        if delay_ms > 0 {
            std::thread::sleep(Duration::from_millis(delay_ms));
        }
    }

    removed_count
}

/// 一時ステージングディレクトリ（`%TEMP%/moult_staging` 等）の残骸を削除します。
pub fn cleanup_staging_dir_at(staging_root: &Path) -> usize {
    if !staging_root.exists() {
        return 0;
    }
    let mut removed = 0;
    if let Ok(entries) = fs::read_dir(staging_root) {
        for entry in entries.flatten() {
            let path = entry.path();
            let ok = if path.is_dir() {
                fs::remove_dir_all(&path).is_ok()
            } else {
                fs::remove_file(&path).is_ok()
            };
            if ok {
                removed += 1;
            }
        }
    }
    removed
}

/// デフォルトの一時ステージングディレクトリ (`std::env::temp_dir().join("moult_staging")`) を掃除します。
pub fn cleanup_staging_dir() -> usize {
    let root = std::env::temp_dir().join("moult_staging");
    cleanup_staging_dir_at(&root)
}

/// 現在の実行ファイルが存在するディレクトリ内の *.old ファイルおよび一時ステージング残骸を自動削除
///
/// アプリ起動時（`main()` 冒頭やバックグラウンド初期化時）に呼び出すことで、
/// 前回のアップデートで残された旧バイナリを安全・静粛に一掃します。
pub fn cleanup_old_binaries() -> usize {
    cleanup_old_binaries_with_log(None)
}

/// ログ出力先を指定して、実行ファイル配置ディレクトリの `*.old` および一時ステージング残骸を自動削除します。
///
/// 実際に 1 件以上のファイルを削除した場合のみログへ記録します（通常の起動時にログが肥大化しないようにするため）。
pub fn cleanup_old_binaries_with_log(log_path: Option<&Path>) -> usize {
    let removed_staging = cleanup_staging_dir();
    let removed_old = if let Ok(exe_path) = std::env::current_exe()
        && let Some(dir) = exe_path.parent()
    {
        cleanup_old_files_in_dir_with_retry(dir, 3, 100)
    } else {
        0
    };
    if removed_old > 0 || removed_staging > 0 {
        log_if_configured(
            log_path,
            LogLevel::Info,
            format!(
                "cleanup: removed {removed_old} old binary file(s) and {removed_staging} staging entry(ies)"
            ),
        );
    }
    removed_old
}
