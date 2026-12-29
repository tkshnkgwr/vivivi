//! 外部プロセスによるファイル変更の軽量検知・自動リロード・確認状態管理モジュール。
//!
//! ディスク上の最終更新時刻（`mtime`）およびファイルサイズ（`len`）を [`FileDiskStamp`] として記録し、
//! 外部変更検知時に「未編集バッファはカーソル・スクロール位置を保持して自動リロード」
//! 「編集中バッファは確認バー表示フラグを立てて競合防止」を行います。

use std::path::Path;
use std::time::SystemTime;

use super::App;

/// ディスク上のファイル変更を検知するための軽量メタデータ指紋。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileDiskStamp {
    /// 最終更新時刻（OS がサポートしないファイルシステムでは `None`）
    pub modified: Option<SystemTime>,
    /// ファイルサイズ（バイト数）
    pub len: u64,
}

impl FileDiskStamp {
    /// 指定された通常ファイルからメタデータ指紋を取得します。
    /// ファイルが存在しない・ディレクトリ・読取不可の場合は `None` を返します。
    pub fn from_path(path: &Path) -> Option<Self> {
        let meta = std::fs::metadata(path).ok()?;
        if !meta.is_file() {
            return None;
        }
        Some(Self {
            modified: meta.modified().ok(),
            len: meta.len(),
        })
    }
}

/// 外部ファイル変更チェックの判定結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExternalChangeOutcome {
    /// 変更なし（または監視対象外・初回スタンプ記録のみ）
    Unchanged,
    /// 未編集バッファだったため自動リロードを実行した
    AutoReloaded,
    /// 未保存の編集があるためユーザー確認バーの表示要求を立てた
    PendingConfirm,
    /// ディスク上からファイルが削除されたことを新規に検知した
    DeletedOnDisk,
}

impl App {
    /// 現在のアクティブファイルのディスク指紋（`disk_stamp`）を最新化し、外部変更フラグをクリアします。
    pub fn refresh_disk_stamp(&mut self) {
        if self.archive_context.is_some() || self.virtual_title.is_some() {
            self.disk_stamp = None;
            self.external_change_pending = false;
            self.external_file_deleted = false;
            return;
        }
        self.disk_stamp = self.file_path.as_deref().and_then(FileDiskStamp::from_path);
        self.external_change_pending = false;
        self.external_file_deleted = false;
    }

    /// 現在のアクティブファイルをディスクから再読込し、カーソル・スクロール位置を安全に復元します。
    ///
    /// # Errors
    /// アクティブファイルが存在しない場合や読込時の I/O エラーを返します。
    pub fn reload_active_file(&mut self) -> Result<(), std::io::Error> {
        let Some(path) = self.file_path.clone() else {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                self.tr(
                    "再読込対象のファイルパスが設定されていません",
                    "No file path to reload",
                ),
            ));
        };
        if self.archive_context.is_some() || self.virtual_title.is_some() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::Unsupported,
                self.tr(
                    "仮想バッファはディスクから再読込できません",
                    "Cannot reload virtual buffer from disk",
                ),
            ));
        }

        let prev_cursor = self.cursor.pos;
        let prev_scroll = self.scroll;
        let prev_windows = self.windows.clone();
        let prev_active_window = self.active_window;
        let prev_window_tree = self.window_tree.clone();
        let prev_split_axis = self.split_axis;

        self.open_file_with_encoding(path, None)?;

        let line_count = self.buffer.line_count().max(1);
        let max_line = line_count.saturating_sub(1);

        let clamp_pos = |buf: &vivivi_core::TextBuffer, line: usize, col: usize| {
            let l = line.min(max_line);
            let max_col = buf
                .line_text(l)
                .map(|s| s.chars().count())
                .unwrap_or(0)
                .saturating_sub(1);
            vivivi_core::CursorPosition::new(l, col.min(max_col))
        };

        self.cursor.pos = clamp_pos(&self.buffer, prev_cursor.line, prev_cursor.col);
        self.scroll = (prev_scroll.0.min(max_line), prev_scroll.1);

        if !prev_windows.is_empty() {
            let mut restored_windows = prev_windows;
            for win in &mut restored_windows {
                win.cursor.pos = clamp_pos(&self.buffer, win.cursor.pos.line, win.cursor.pos.col);
                win.cursor.anchor = None;
                win.scroll.0 = win.scroll.0.min(max_line);
            }
            self.windows = restored_windows;
            self.active_window = prev_active_window.min(self.windows.len().saturating_sub(1));
            self.window_tree = prev_window_tree;
            self.split_axis = prev_split_axis;
        }
        self.clamp_cursor();
        self.refresh_disk_stamp();
        self.sync_active_tab_state();
        Ok(())
    }

    /// 外部変更確認バーを閉じ、現在のディスク状態を基準として無視（編集継続）します。
    ///
    /// 次回さらに外部変更が加わった場合は改めて検知されます。
    pub fn dismiss_external_change(&mut self) {
        self.disk_stamp = self.file_path.as_deref().and_then(FileDiskStamp::from_path);
        self.external_change_pending = false;
        self.external_file_deleted = false;
        self.sync_active_tab_state();
        self.status_message = Some(
            self.tr(
                "外部変更を無視して現在の編集を継続します",
                "Ignored external change; keeping current buffer",
            )
            .to_string(),
        );
    }

    /// アクティブファイルの外部変更を確認し、必要に応じて自動リロードまたは確認要求を行います。
    pub fn check_external_file_change(&mut self) -> ExternalChangeOutcome {
        if self.archive_context.is_some() || self.virtual_title.is_some() {
            return ExternalChangeOutcome::Unchanged;
        }
        let Some(path) = self.file_path.clone() else {
            return ExternalChangeOutcome::Unchanged;
        };

        let Some(current_stamp) = FileDiskStamp::from_path(&path) else {
            if self.disk_stamp.is_some() && !self.external_file_deleted {
                self.external_file_deleted = true;
                self.sync_active_tab_state();
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
                self.status_message = Some(if self.is_ja() {
                    format!("⚠ 外部でファイルが削除されました: {name}（保存すると再作成できます）")
                } else {
                    format!("File deleted on disk: {name} (save to recreate)")
                });
                return ExternalChangeOutcome::DeletedOnDisk;
            }
            return ExternalChangeOutcome::Unchanged;
        };

        if self.external_file_deleted {
            self.external_file_deleted = false;
        }

        match self.disk_stamp {
            None => {
                self.disk_stamp = Some(current_stamp);
                ExternalChangeOutcome::Unchanged
            }
            Some(prev) if prev == current_stamp => ExternalChangeOutcome::Unchanged,
            Some(_) => {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("file")
                    .to_string();
                if !self.buffer.is_modified() {
                    if self.reload_active_file().is_ok() {
                        self.status_message =
                            Some(format!("🔄 外部変更を検知し自動リロードしました: {name}"));
                        ExternalChangeOutcome::AutoReloaded
                    } else {
                        ExternalChangeOutcome::Unchanged
                    }
                } else {
                    self.external_change_pending = true;
                    self.sync_active_tab_state();
                    self.status_message = Some(format!(
                        "⚠ 外部でファイルが変更されました（未保存の変更あり）: {name}"
                    ));
                    ExternalChangeOutcome::PendingConfirm
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use vivivi_core::{CharEncoding, NewlineType};

    fn make_temp_file(label: &str, content: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "vivivi_file_watch_{}_{}_{}",
            label,
            std::process::id(),
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).expect("一時ディレクトリ作成");
        let path = dir.join("sample.txt");
        std::fs::write(&path, content).expect("一時ファイル作成");
        path
    }

    #[test]
    fn test_auto_reload_clean_buffer_preserves_cursor() {
        let path = make_temp_file("auto_reload", "line0\nline1\nline2\n");
        let mut app = App::new("", None, CharEncoding::Utf8, NewlineType::Lf);
        app.open_file(path.clone()).expect("初回読込");
        app.cursor.pos = vivivi_core::CursorPosition::new(2, 3);
        app.scroll = (1, 0);

        // 確実に mtime またはサイズが変化するよう長さと内容を更新
        std::thread::sleep(Duration::from_millis(20));
        std::fs::write(&path, "line0_mod\nline1_mod\nline2_updated\n").expect("外部更新");

        assert_eq!(
            app.check_external_file_change(),
            ExternalChangeOutcome::AutoReloaded
        );
        assert_eq!(
            app.buffer.to_string(),
            "line0_mod\nline1_mod\nline2_updated\n"
        );
        assert_eq!(app.cursor.pos.line, 2);
        assert_eq!(app.cursor.pos.col, 3);
        assert_eq!(app.scroll.0, 1);

        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn test_dirty_buffer_pending_confirm_dismiss_and_manual_reload() {
        let path = make_temp_file("dirty", "hello\n");
        let mut app = App::new("", None, CharEncoding::Utf8, NewlineType::Lf);
        app.open_file(path.clone()).expect("初回読込");

        // ローカル編集で dirty 化
        app.buffer.insert_text(0, "LOCAL ");
        assert!(app.buffer.is_modified());

        std::thread::sleep(Duration::from_millis(20));
        std::fs::write(&path, "EXTERNAL v1\n").expect("外部更新1");

        assert_eq!(
            app.check_external_file_change(),
            ExternalChangeOutcome::PendingConfirm
        );
        assert!(app.external_change_pending);
        assert_eq!(app.buffer.to_string(), "LOCAL hello\n");

        // 無視するとフラグが落ち、同一状態では再通知されない
        app.dismiss_external_change();
        assert!(!app.external_change_pending);
        assert_eq!(
            app.check_external_file_change(),
            ExternalChangeOutcome::Unchanged
        );

        // さらに外部更新があれば再び PendingConfirm になる
        std::thread::sleep(Duration::from_millis(20));
        std::fs::write(&path, "EXTERNAL v2 longer\n").expect("外部更新2");
        assert_eq!(
            app.check_external_file_change(),
            ExternalChangeOutcome::PendingConfirm
        );
        assert!(app.external_change_pending);

        // 手動再読込でディスク内容を反映
        app.reload_active_file().expect("手動再読込");
        assert!(!app.external_change_pending);
        assert_eq!(app.buffer.to_string(), "EXTERNAL v2 longer\n");
        assert!(!app.buffer.is_modified());

        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn test_deleted_on_disk_detected_once() {
        let path = make_temp_file("deleted", "temp\n");
        let mut app = App::new("", None, CharEncoding::Utf8, NewlineType::Lf);
        app.open_file(path.clone()).expect("初回読込");

        std::fs::remove_file(&path).expect("外部削除");
        assert_eq!(
            app.check_external_file_change(),
            ExternalChangeOutcome::DeletedOnDisk
        );
        assert!(app.external_file_deleted);
        // 連続チェックで重複通知しない
        assert_eq!(
            app.check_external_file_change(),
            ExternalChangeOutcome::Unchanged
        );

        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }
}
