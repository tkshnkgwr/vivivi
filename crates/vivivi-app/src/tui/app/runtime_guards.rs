//! 読み込み専用保護・大容量軽量モード・CSV幅同期・クラッシュダンプ管理モジュール。

use super::{
    App, LARGE_FILE_CSV_SAMPLE_LINES, LARGE_FILE_THRESHOLD_BYTES, LARGE_FILE_THRESHOLD_LINES,
};
use std::path::PathBuf;
use vivivi_core::TextBuffer;
use vivivi_modes::ChangeTracker;
use vivivi_vi::ViMode;

impl App {
    /// 指定ファイルパスが OS の読み取り専用属性を持つかどうかを判定します。
    pub fn is_path_read_only(path: &std::path::Path) -> bool {
        std::fs::metadata(path)
            .map(|m| m.permissions().readonly())
            .unwrap_or(false)
    }

    /// 読み込み専用モード（Read-Only）の有効／無効を切り替えます。
    ///
    /// 有効化時に挿入／置換モード中の場合は安全のためノーマルモードへ復帰し、
    /// アクティブタブの `is_read_only` 状態も同期します。
    pub fn set_read_only(&mut self, read_only: bool) {
        self.is_read_only = read_only;
        if let Some(tab) = self.tabs.get_mut(self.active_tab) {
            tab.is_read_only = read_only;
        }
        if read_only && matches!(self.mode(), ViMode::Insert | ViMode::Replace) {
            self.vi.set_mode(ViMode::Normal);
        }
    }

    /// 読み込み専用モード中であれば警告メッセージを設定して `true` を返します。
    pub fn guard_read_only(&mut self) -> bool {
        if self.is_read_only {
            self.status_message = Some(
                self.tr(
                    "🔒 読み込み専用モードです（編集するには :set noro で解除してください）",
                    "Read-only mode (run :set noro to unlock editing)",
                )
                .to_string(),
            );
            true
        } else {
            false
        }
    }

    /// 読み込み専用モード中でも安全に実行できる（バッファを変更しない）Vi コマンドかを判定します。
    pub(super) fn is_vi_command_allowed_in_read_only(cmd: &vivivi_vi::ViCommand) -> bool {
        use vivivi_vi::{Operator, ViCommand};
        matches!(
            cmd,
            ViCommand::Move(_)
                | ViCommand::Operate {
                    op: Operator::Yank,
                    ..
                }
                | ViCommand::OperateLine {
                    op: Operator::Yank,
                    ..
                }
                | ViCommand::VisualOperate {
                    op: Operator::Yank,
                    ..
                }
                | ViCommand::EnterMode(
                    ViMode::Normal
                        | ViMode::Visual
                        | ViMode::VisualLine
                        | ViMode::VisualBlock
                        | ViMode::CommandLine
                )
                | ViCommand::SearchForward(_)
                | ViCommand::SearchBackward(_)
                | ViCommand::SearchNext
                | ViCommand::SearchPrev
                | ViCommand::SearchWordUnderCursor { .. }
                | ViCommand::JumpToLastEdit { .. }
                | ViCommand::SetMark(_)
                | ViCommand::JumpMark { .. }
                | ViCommand::ListMarks
                | ViCommand::TagJump(_)
                | ViCommand::TagPop
                | ViCommand::ListTags
                | ViCommand::ExCommand(_)
                | ViCommand::RecordMacro(_)
                | ViCommand::StopRecordMacro
                | ViCommand::Fold(_)
                | ViCommand::ScrollAdjust(_)
        )
    }

    /// 指定バッファが大容量軽量モード（LargeFile Mode）の自動発動閾値を超えているか判定します。
    ///
    /// サイズが [`LARGE_FILE_THRESHOLD_BYTES`]（5 MB）超、または行数が [`LARGE_FILE_THRESHOLD_LINES`]（50,000 行）超で `true` を返します。
    pub fn is_buffer_large(buffer: &TextBuffer) -> bool {
        buffer.len() > LARGE_FILE_THRESHOLD_BYTES
            || buffer.line_count() > LARGE_FILE_THRESHOLD_LINES
    }

    /// 大容量軽量モード（LargeFile Mode）の有効／無効を切り替えます。
    ///
    /// 有効時は Tree-sitter・LSP 全量同期・ChangeTracker・アウトライン・クラッシュダンプスナップショットを自動抑制し、
    /// 無効時は通常設定（ガター変更追跡・Tree-sitter・アウトライン）を復元します。
    pub fn set_large_file_mode(&mut self, enabled: bool) {
        self.is_large_file_mode = enabled;
        if enabled {
            self.treesitter = None;
            self.current_smart_selection = None;
            if let Some(mut mgr) = self.lsp_manager.take() {
                mgr.stop_server();
                self.lsp_doc_version = 0;
                self.lsp_synced_revision = 0;
                self.lsp_completions.clear();
            }
            self.change_tracker = ChangeTracker::new(&[]);
            self.change_tracker.enabled = false;
            self.outline_items.clear();
            self.outline_revision = Some(self.buffer.revision());
            crate::panic_log::clear_crash_dump_snapshot();
            self.crash_dump_signature = 0;
        } else {
            let lines = self.buffer.all_lines();
            self.change_tracker = ChangeTracker::new(&lines);
            self.change_tracker.enabled = self.config.appearance.gutter_markers;
            self.reinit_treesitter();
            self.refresh_outline();
        }
        if self.is_csv_active {
            self.refresh_csv_widths();
        }
    }

    /// 現在のバッファから CSV/TSV の各列最大幅を再計算します。
    ///
    /// 大容量軽量モード時は全行を走査せず、先頭 [`LARGE_FILE_CSV_SAMPLE_LINES`] 行（1,000 行）のみを
    /// サンプリングして列幅を算出します。
    pub fn refresh_csv_widths(&mut self) {
        if self.is_large_file_mode {
            let sample_count = self.buffer.line_count().min(LARGE_FILE_CSV_SAMPLE_LINES);
            let sample_lines: Vec<String> = (0..sample_count)
                .filter_map(|i| self.buffer.get_line(i))
                .collect();
            self.csv_mode
                .calculate_widths(sample_lines.iter().map(|s| s.as_str()));
        } else {
            let lines = self.buffer.all_lines();
            self.csv_mode
                .calculate_widths(lines.iter().map(|s| s.as_str()));
        }
        self.csv_widths_revision = Some(self.buffer.revision());
    }

    /// 指定された可視行範囲の CSV 列幅のみを差分拡張します（大容量モード用）。
    pub fn update_csv_widths_for_visible_range(&mut self, start_line: usize, count: usize) {
        if !self.is_csv_active || !self.is_large_file_mode {
            return;
        }
        let total = self.buffer.line_count();
        let end = start_line.saturating_add(count).min(total);
        if start_line >= end {
            return;
        }
        let visible: Vec<String> = (start_line..end)
            .filter_map(|i| self.buffer.get_line(i))
            .collect();
        self.csv_mode
            .update_widths_for_lines(visible.iter().map(|s| s.as_str()));
    }

    /// CSV モード有効時にバッファが変更されていれば列幅キャッシュを最新化します。
    ///
    /// 大容量軽量モード時は全行再計算を行わず、編集行および現在可視範囲周辺のみを差分更新します。
    pub fn sync_csv_widths_if_dirty(&mut self) {
        if !self.is_csv_active {
            return;
        }
        let rev = self.buffer.revision();
        if self.csv_widths_revision != Some(rev) {
            if self.is_large_file_mode {
                let mut target_lines = Vec::new();
                if let Some(cur_line) = self.buffer.get_line(self.cursor.pos.line) {
                    target_lines.push(cur_line);
                }
                let vis_start = self.scroll.0;
                let vis_end = (vis_start + 80).min(self.buffer.line_count());
                for idx in vis_start..vis_end {
                    if idx != self.cursor.pos.line
                        && let Some(line) = self.buffer.get_line(idx)
                    {
                        target_lines.push(line);
                    }
                }
                self.csv_mode
                    .update_widths_for_lines(target_lines.iter().map(|s| s.as_str()));
                self.csv_widths_revision = Some(rev);
            } else {
                self.refresh_csv_widths();
            }
        }
    }

    /// 現在開いている全タブから未保存（`is_modified()`）バッファを収集し、
    /// `vivicrsh.out` 集約ダンプ用のエントリ一覧を返します。
    ///
    /// 大容量閾値を超えるバッファはメモリ枯渇防止のため全本文コピーを抑制します。
    pub fn collect_unsaved_crash_dump_entries(&self) -> Vec<crate::panic_log::CrashDumpEntry> {
        let mut entries = Vec::new();
        let format_label = |path: Option<&PathBuf>| -> String {
            path.map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_else(|| "[無名]".to_string())
        };

        if self.tabs.is_empty() {
            if self.buffer.is_modified()
                && !self.is_large_file_mode
                && !Self::is_buffer_large(&self.buffer)
            {
                entries.push(crate::panic_log::CrashDumpEntry {
                    label: format_label(self.file_path.as_ref()),
                    content: self.buffer.to_string(),
                });
            }
            return entries;
        }

        for (idx, tab) in self.tabs.iter().enumerate() {
            if idx == self.active_tab {
                if self.buffer.is_modified()
                    && !self.is_large_file_mode
                    && !Self::is_buffer_large(&self.buffer)
                {
                    entries.push(crate::panic_log::CrashDumpEntry {
                        label: format_label(self.file_path.as_ref()),
                        content: self.buffer.to_string(),
                    });
                }
            } else if tab.buffer.is_modified() && !Self::is_buffer_large(&tab.buffer) {
                entries.push(crate::panic_log::CrashDumpEntry {
                    label: format_label(tab.file_path.as_ref()),
                    content: tab.buffer.to_string(),
                });
            }
        }

        entries
    }

    /// 未保存バッファ構成が変化した際のみ、パニックフック用のクラッシュダンプスナップショットを更新します。
    ///
    /// 大容量軽量モード時は全本文コピーによるメモリ圧迫を防止するためスナップショット更新を抑制します。
    pub fn sync_crash_dump_snapshot(&mut self) {
        if self.is_large_file_mode {
            if self.crash_dump_signature != 0 {
                crate::panic_log::clear_crash_dump_snapshot();
                self.crash_dump_signature = 0;
            }
            return;
        }
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();
        self.active_tab.hash(&mut hasher);
        self.tabs.len().hash(&mut hasher);
        self.buffer.revision().hash(&mut hasher);
        self.buffer.is_modified().hash(&mut hasher);
        self.file_path.hash(&mut hasher);
        for (idx, tab) in self.tabs.iter().enumerate() {
            if idx != self.active_tab {
                tab.id.hash(&mut hasher);
                tab.buffer.revision().hash(&mut hasher);
                tab.buffer.is_modified().hash(&mut hasher);
                tab.file_path.hash(&mut hasher);
            }
        }
        let sig = hasher.finish();
        if sig == self.crash_dump_signature {
            return;
        }
        self.crash_dump_signature = sig;

        let entries = self.collect_unsaved_crash_dump_entries();
        crate::panic_log::update_crash_dump_snapshot(entries);
    }

    /// 現在開いている全未保存バッファを `vivicrsh.out` 形式で単一ファイルへ集約ダンプします。
    ///
    /// `path` が `None` の場合は [`crate::panic_log::default_crash_dump_path`] へ保存します。
    /// 未保存バッファが 1 件もない場合はファイルを作成せず `Ok(None)` を返します。
    ///
    /// # Errors
    /// ディレクトリ作成またはファイル書き込みに失敗した場合に [`std::io::Error`] を返します。
    pub fn export_crash_dump(
        &self,
        path: Option<&std::path::Path>,
    ) -> std::io::Result<Option<PathBuf>> {
        let entries = self.collect_unsaved_crash_dump_entries();
        let target = path
            .map(|p| p.to_path_buf())
            .unwrap_or_else(crate::panic_log::default_crash_dump_path);
        crate::panic_log::write_crash_dump_to_path(&target, &entries)
    }
}
