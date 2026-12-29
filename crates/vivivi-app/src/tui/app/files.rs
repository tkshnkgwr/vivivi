//! ファイル入出力・エンコーディング指定読込・スワップファイル復旧モジュール。

use super::App;
use super::*;

impl App {
    /// 編集中バッファをスワップファイル（`.<filename>.swp`）に保存します。
    pub fn save_swap_file(&self) {
        if !self.config.general.crash_recovery {
            return;
        }
        if let Some(ref path) = self.file_path
            && self.buffer.is_modified()
        {
            let swp_path = vivivi_core::SwapFile::swap_path_for(path);
            let _ = vivivi_core::SwapFile::save(
                &swp_path,
                Some(path),
                &self.buffer.to_string(),
                self.encoding,
                self.newline,
            );
        }
    }

    /// スワップファイルを安全に削除します。
    pub fn remove_swap_file(&self) {
        if let Some(ref path) = self.file_path {
            let swp_path = vivivi_core::SwapFile::swap_path_for(path);
            let _ = vivivi_core::SwapFile::remove(&swp_path);
        }
    }

    /// スワップファイルからバッファ内容を復元します。
    pub fn recover_from_swap(&mut self) -> Result<(), std::io::Error> {
        if let Some(ref path) = self.file_path {
            let swp_path = vivivi_core::SwapFile::swap_path_for(path);
            if swp_path.exists() {
                let rec = vivivi_core::SwapFile::load(&swp_path)?;
                let old_len = self.buffer.len();
                self.buffer.open_undo_block();
                if old_len > 0 {
                    self.buffer.delete_text(0, old_len, false);
                }
                if !rec.content.is_empty() {
                    self.buffer.insert_text(0, &rec.content);
                }
                self.buffer.close_undo_block();
                self.encoding = rec.encoding;
                self.newline = rec.newline;
                self.has_swap_warning = false;
                self.clamp_cursor();
                self.refresh_outline();
                self.sync_treesitter_if_dirty();
                self.status_message = Some(format!(
                    "スワップファイルから復元しました ({})",
                    swp_path.display()
                ));
                return Ok(());
            }
        }
        Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "復元対象のスワップファイルが見つかりません",
        ))
    }

    /// 現在のバッファ内容を設定されたエンコーディングおよび改行コードでファイルに保存します (`:w` 相当)。
    ///
    /// 既存ファイルの上書き時は世代差分バックアップ（[`vivivi_modes::DiffLog`]）および
    /// 永続化アンドゥログ（`.undodir`）を自動更新し、変更行ガター追跡のベースラインを再設定します。
    ///
    /// # Errors
    /// ファイルの書き込み権限不足やディスク容量不足など、I/O エラーが発生した場合に [`std::io::Error`] を返します。
    /// ファイルパスが設定されていない無名バッファの場合は何もしません。
    ///
    /// # Examples
    /// ```rust,ignore
    /// use vivivi_app::tui::App;
    ///
    /// let mut app = App::new("test", None, Default::default(), Default::default());
    /// let _ = app.save_file();
    /// ```
    pub fn save_file(&mut self) -> Result<(), std::io::Error> {
        self.save_file_with_force(false)
    }

    /// 読み込み専用モード（`is_read_only`）であっても強制的に上書き保存します (`:w!` 相当)。
    ///
    /// # Errors
    /// I/O エラーまたは OS 権限により書き込みできない場合に [`std::io::Error`] を返します。
    pub fn save_file_force(&mut self) -> Result<(), std::io::Error> {
        self.save_file_with_force(true)
    }

    /// 指定したファイルパス・文字コード・改行コードで名前を付けて保存します（Save As）。
    ///
    /// 保存に成功すると現在の `file_path`・`encoding`・`newline` を新しい値へ更新し、
    /// シンタックス言語・アウトライン・タブ状態・Git 差分も同期します。
    /// 保存に失敗した場合は元の `file_path`・`encoding`・`newline`・`is_read_only` を復元します。
    ///
    /// # Errors
    /// パスが空・書き込み権限不足・I/O エラー等が発生した場合に [`std::io::Error`] を返します。
    pub fn save_file_as(
        &mut self,
        path: PathBuf,
        encoding: CharEncoding,
        newline: NewlineType,
    ) -> Result<(), std::io::Error> {
        if path.as_os_str().is_empty() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "保存先ファイルパスが空です",
            ));
        }

        let prev_path = self.file_path.clone();
        let prev_encoding = self.encoding;
        let prev_newline = self.newline;
        let prev_read_only = self.is_read_only;

        self.file_path = Some(path);
        self.encoding = encoding;
        self.newline = newline;
        self.is_read_only = false;

        if let Err(e) = self.save_file_with_force(true) {
            self.file_path = prev_path;
            self.encoding = prev_encoding;
            self.newline = prev_newline;
            self.is_read_only = prev_read_only;
            return Err(e);
        }

        Ok(())
    }

    fn save_file_with_force(&mut self, force: bool) -> Result<(), std::io::Error> {
        if self.is_read_only && !force {
            let msg = "🔒 読み込み専用です（強制保存は :w!、解除は :set noro）";
            self.status_message = Some(msg.to_string());
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                msg,
            ));
        }

        if self.config.editing.trim_on_save {
            let _ = self.trim_trailing_whitespace(None, vivivi_modes::trim::TrimKind::All);
        }

        if let Some(path) = self.file_path.clone() {
            if self.buffer.is_piece_tree() {
                // Lv.3 超大容量ファイル: 全文展開を避け、一時ファイルへストリーミング書き出し後、
                // mmap 解放 → 原子的置換 → 再マップを行う（Windows のファイルロック回避）
                let parent = path.parent().unwrap_or_else(|| std::path::Path::new("."));
                let file_name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("vivivi_large");
                let tmp_path =
                    parent.join(format!(".{file_name}.vivivi_tmp_{}", std::process::id()));

                {
                    let tmp_file = std::fs::File::create(&tmp_path)?;
                    let mut writer = std::io::BufWriter::with_capacity(256 * 1024, tmp_file);
                    self.buffer.write_piece_tree_streaming(
                        &mut writer,
                        self.encoding,
                        self.newline,
                    )?;
                    writer
                        .into_inner()
                        .map_err(|e| e.into_error())?
                        .sync_all()?;
                }

                // Windows では mmap が 1 つでも生存していると置換できないため、
                // 本体およびアクティブタブのバッファ参照を一時的に解放する
                let prev_buffer = std::mem::take(&mut self.buffer);
                let mut prev_tab_buffer = None;
                if let Some(tab) = self.tabs.get_mut(self.active_tab) {
                    prev_tab_buffer = Some(std::mem::take(&mut tab.buffer));
                }
                drop(prev_buffer);
                drop(prev_tab_buffer);

                // 既存ファイルを置換（Windows では rename 先が存在するとエラーになる場合があるため削除後リネーム）
                let replace_res = std::fs::rename(&tmp_path, &path).or_else(|_| {
                    if path.exists() {
                        std::fs::remove_file(&path)?;
                    }
                    std::fs::rename(&tmp_path, &path)
                });
                if let Err(e) = replace_res {
                    let _ = std::fs::remove_file(&tmp_path);
                    return Err(e);
                }

                // 保存後のファイルを再マップして編集可能状態を維持
                let reopened = vivivi_core::PieceTreeBuffer::open(&path)?;
                self.buffer = TextBuffer::from_piece_tree(reopened);
                self.buffer.on_saved();
            } else {
                let content = self.buffer.to_string();

                // 既存ファイルとの差分を DiffLog に記録（大容量軽量モード時は I/O・メモリ負荷抑制のためスキップ）
                if !self.is_large_file_mode
                    && path.exists()
                    && let Ok(old_content) = std::fs::read_to_string(&path)
                {
                    let ts = crate::tui::app::current_datetime_str();
                    let _ = vivivi_modes::DiffLog::record_generation(
                        &path,
                        &old_content,
                        &content,
                        &ts,
                        "auto-save",
                    );
                }

                let bytes = vivivi_core::encode_text(&content, self.encoding, self.newline);
                std::fs::write(&path, bytes)?;
                self.buffer.on_saved();
            }

            // 変更行ガター追跡の保存状態を更新（大容量モード時は全行複製を回避）
            if !self.is_large_file_mode {
                let current_lines: Vec<String> = self.buffer.all_lines();
                self.change_tracker.on_save(&current_lines);
            }

            // 最近使ったファイルリストに追加・永続化
            self.recent_manager.add_recent(path.clone());
            let recent_file_path = get_recent_file_path();
            let _ = self.recent_manager.save_to_file(&recent_file_path);

            // 永続Undoを保存（大容量モード時はスキップ）
            if !self.is_large_file_mode {
                let _ = self.buffer.save_undofile(&path);
            }

            // 保存完了に伴いスワップファイルをクリーンアップ
            self.remove_swap_file();

            self.syntax_lang = SyntaxLang::from_path(&path);
            self.refresh_outline();
            self.sync_treesitter_if_dirty();
            self.refresh_disk_stamp();
            self.sync_active_tab_state();
            self.request_file_tree_refresh();
            #[cfg(not(test))]
            self.request_git_refresh(None);

            self.status_message = Some(if self.is_ja() {
                format!(
                    "\"{path:?}\" 書込完了 [{}/{}] (DiffLog & Undo永続化)",
                    self.encoding.name(),
                    self.newline.name()
                )
            } else {
                format!(
                    "Saved \"{path:?}\" [{}/{}]",
                    self.encoding.name(),
                    self.newline.name()
                )
            });
            Ok(())
        } else {
            let msg = self.tr(
                "E32: ファイル名が指定されていません (:w <ファイル名>)",
                "E32: No file name (:w <filename>)",
            );
            self.status_message = Some(msg.to_string());
            Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, msg))
        }
    }

    /// 指定されたパスのファイルを読み込み、現在のエディタバッファを切り替えます。
    ///
    /// 文字コードおよび改行コードを自動判別し、拡張子に応じたシンタックスハイライト、
    /// CSV整列ビュー、永続Undoログ（`.undodir`）の復元、最近使ったファイル履歴の追加を行います。
    ///
    /// # 引数
    /// - `path`: 開くファイルのパス
    ///
    /// # Errors
    /// ファイルの読み込み権限不足など、I/O エラーが発生した場合に [`std::io::Error`] を返します。
    ///
    /// # Examples
    /// ```rust,ignore
    /// use std::path::PathBuf;
    /// use vivivi_app::tui::App;
    ///
    /// let mut app = App::new("", None, Default::default(), Default::default());
    /// let _ = app.open_file(PathBuf::from("src/main.rs"));
    /// ```
    pub fn open_file(&mut self, path: PathBuf) -> Result<(), std::io::Error> {
        self.open_file_with_encoding(path, None)
    }

    /// 指定されたパスのファイルを Lv.3 `PieceTree` ＋ `memmap2` モード（遅延読み込み・完全編集対応）で開きます。
    pub fn open_file_mmap(&mut self, path: PathBuf) -> Result<(), std::io::Error> {
        let pt = vivivi_core::PieceTreeBuffer::open(&path)?;
        let enc = pt.encoding();
        let nl = pt.newline();
        let bytes_mb = (pt.mmap_byte_len() as f64) / (1024.0 * 1024.0);
        self.buffer = TextBuffer::from_piece_tree(pt);
        self.is_large_file_mode = true;
        let is_ro = Self::is_path_read_only(&path);
        self.set_read_only(is_ro);
        self.change_tracker = ChangeTracker::new(&[]);
        self.change_tracker.enabled = false;
        if let Some(mut mgr) = self.lsp_manager.take() {
            mgr.stop_server();
            self.lsp_doc_version = 0;
            self.lsp_synced_revision = 0;
            self.lsp_completions.clear();
        }
        crate::panic_log::clear_crash_dump_snapshot();
        self.crash_dump_signature = 0;
        self.encoding = enc;
        self.newline = nl;
        self.file_path = Some(path.clone());
        self.cursor = vivivi_core::TextCursor::new(0, 0);
        self.scroll = (0, 0);
        self.refresh_disk_stamp();
        self.sync_active_tab_state();
        self.status_message = Some(if is_ro {
            format!(
                "🔒 [RO] [LargeFile/PieceTree] 超大容量ファイル ({bytes_mb:.1} MB) を読み込み専用で開きました"
            )
        } else {
            format!(
                "[LargeFile/PieceTree] 超大容量ファイル ({bytes_mb:.1} MB) を編集可能モードで開きました"
            )
        });
        Ok(())
    }

    /// 指定された文字エンコーディング（省略時は自動判別）でファイルを開きます。
    pub fn open_file_with_encoding(
        &mut self,
        path: PathBuf,
        forced_encoding: Option<CharEncoding>,
    ) -> Result<(), std::io::Error> {
        // ZIP アーカイブはテキストデコード前に検知し、エントリ一覧バッファとして読み取り専用で開く
        if forced_encoding.is_none() && vivivi_modes::is_zip_path_and_magic(&path) {
            return self.open_zip_archive(path);
        }

        // 100 MB 超の既存ファイルは全量メモリ展開を避け、memmap2 高速閲覧モードで即座に開く
        if forced_encoding.is_none()
            && path.exists()
            && std::fs::metadata(&path)
                .is_ok_and(|m| m.len() >= crate::tui::app::MMAP_FILE_THRESHOLD_BYTES as u64)
        {
            return self.open_file_mmap(path);
        }

        let (content, enc, nl) = if path.exists() {
            let bytes = std::fs::read(&path)?;
            if let Some(forced) = forced_encoding {
                vivivi_core::decode_bytes_with_encoding(&bytes, forced)
            } else {
                vivivi_core::decode_bytes(&bytes)
            }
        } else {
            let tm = vivivi_modes::TemplateManager::new();
            let date_str = crate::tui::app::current_date_str();
            let dt_str = crate::tui::app::current_datetime_str();
            let time_str = dt_str.split_whitespace().nth(1).unwrap_or("00:00:00");
            let templated = if let Some(res) = tm.load_and_expand(&path, &date_str, time_str) {
                res.text
            } else {
                String::new()
            };
            (
                templated,
                forced_encoding.unwrap_or(CharEncoding::Utf8),
                NewlineType::default(),
            )
        };

        self.buffer = TextBuffer::from_text(&content);
        let is_large = Self::is_buffer_large(&self.buffer);
        self.is_large_file_mode = is_large;
        let is_ro = Self::is_path_read_only(&path);
        self.set_read_only(is_ro);
        if !is_large {
            let _ = self.buffer.load_undofile(&path);
        }

        if is_large {
            self.change_tracker = ChangeTracker::new(&[]);
            self.change_tracker.enabled = false;
            if let Some(mut mgr) = self.lsp_manager.take() {
                mgr.stop_server();
                self.lsp_doc_version = 0;
                self.lsp_synced_revision = 0;
                self.lsp_completions.clear();
            }
            crate::panic_log::clear_crash_dump_snapshot();
            self.crash_dump_signature = 0;
        } else {
            let lines: Vec<String> = self.buffer.all_lines();
            self.change_tracker = ChangeTracker::new(&lines);
            self.change_tracker.enabled = self.config.appearance.gutter_markers;
        }

        let csv_ext = path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.to_ascii_lowercase());
        let is_csv = matches!(csv_ext.as_deref(), Some("csv" | "tsv"));
        self.is_csv_active = is_csv;
        self.csv_mode.options.delimiter = if csv_ext.as_deref() == Some("tsv") {
            vivivi_modes::Delimiter::Tab
        } else {
            vivivi_modes::Delimiter::Comma
        };
        if is_csv {
            self.refresh_csv_widths();
        } else {
            self.csv_widths_revision = None;
        }

        self.syntax_lang = SyntaxLang::from_path(&path);
        self.vi.current_file_path = path.to_string_lossy().to_string();
        self.file_path = Some(path.clone());
        self.archive_context = None;
        self.virtual_title = None;
        self.encoding = enc;
        self.newline = nl;
        self.cursor = TextCursor::new(0, 0);
        self.scroll = (0, 0);
        self.git_head_lines = None;
        self.git_line_changes.clear();
        self.git_hunks.clear();
        self.git_diff_summary = vivivi_modes::GitDiffSummary::default();
        self.git_last_revision = None;
        #[cfg(not(test))]
        self.request_git_refresh(None);

        self.recent_manager.add_recent(path);
        let recent_file_path = get_recent_file_path();
        let _ = self.recent_manager.save_to_file(&recent_file_path);

        self.reinit_treesitter();
        self.refresh_outline();
        self.current_smart_selection = None;
        self.refresh_disk_stamp();

        let is_ja = self.is_ja();
        self.status_message = Some(if is_ro && is_large {
            if is_ja {
                format!(
                    "🔒 [RO] [LargeFile] 読み込み専用・大容量軽量モードで開きました [{}/{} / {}行]: {:?}",
                    self.encoding.name(),
                    self.newline.name(),
                    self.buffer.line_count(),
                    self.file_path
                )
            } else {
                format!(
                    "Opened [RO] [LargeFile] [{}/{} / {}L]: {:?}",
                    self.encoding.name(),
                    self.newline.name(),
                    self.buffer.line_count(),
                    self.file_path
                )
            }
        } else if is_ro {
            if is_ja {
                format!(
                    "🔒 [RO] 読み込み専用ファイルとして開きました（解除: :set noro）[{}/{}]: {:?}",
                    self.encoding.name(),
                    self.newline.name(),
                    self.file_path
                )
            } else {
                format!(
                    "Opened read-only (:set noro to unlock) [{}/{}]: {:?}",
                    self.encoding.name(),
                    self.newline.name(),
                    self.file_path
                )
            }
        } else if is_large {
            if is_ja {
                format!(
                    "[LargeFile] 大容量軽量モードで開きました [{}/{} / {}行]: {:?}",
                    self.encoding.name(),
                    self.newline.name(),
                    self.buffer.line_count(),
                    self.file_path
                )
            } else {
                format!(
                    "Opened [LargeFile] [{}/{} / {}L]: {:?}",
                    self.encoding.name(),
                    self.newline.name(),
                    self.buffer.line_count(),
                    self.file_path
                )
            }
        } else if is_ja {
            format!(
                "ファイルを開きました [{}/{}]: {:?}",
                self.encoding.name(),
                self.newline.name(),
                self.file_path
            )
        } else {
            format!(
                "Opened [{}/{}]: {:?}",
                self.encoding.name(),
                self.newline.name(),
                self.file_path
            )
        });
        Ok(())
    }

    /// ZIP アーカイブを読み取り専用の一覧バッファとして開きます。
    pub fn open_zip_archive(&mut self, path: PathBuf) -> Result<(), std::io::Error> {
        let entries = vivivi_modes::list_zip_entries(&path)
            .map_err(|msg| std::io::Error::new(std::io::ErrorKind::InvalidData, msg))?;
        let entry_count = entries.len();
        let (listing, ctx) = vivivi_modes::build_archive_listing(&path, entries);
        let first_entry_line = ctx
            .line_to_entry
            .iter()
            .position(|slot| slot.is_some())
            .unwrap_or(0);

        self.buffer = TextBuffer::from_text(&listing);
        self.is_large_file_mode = false;
        self.set_read_only(true);
        self.is_csv_active = false;
        self.syntax_lang = SyntaxLang::PlainText;
        self.vi.current_file_path = path.to_string_lossy().to_string();
        self.file_path = Some(path.clone());
        self.encoding = CharEncoding::Utf8;
        self.newline = NewlineType::Lf;
        self.cursor = TextCursor::new(first_entry_line, 0);
        self.scroll = (0, 0);
        if let Some(win) = self.windows.get_mut(self.active_window) {
            win.cursor = self.cursor.clone();
            win.scroll = self.scroll;
        }
        self.change_tracker = ChangeTracker::new(&[]);
        self.change_tracker.enabled = false;
        self.git_head_lines = None;
        self.git_line_changes.clear();
        self.git_hunks.clear();
        self.git_diff_summary = vivivi_modes::GitDiffSummary::default();
        self.git_last_revision = None;
        self.archive_context = Some(ctx);
        self.virtual_title = None;

        self.recent_manager.add_recent(path.clone());
        let recent_file_path = get_recent_file_path();
        let _ = self.recent_manager.save_to_file(&recent_file_path);

        self.sync_active_tab_state();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("archive.zip");
        self.status_message = Some(format!(
            "📦 ZIP アーカイブを開きました: {name} ({entry_count} 件 / Enter で閲覧)"
        ));
        Ok(())
    }

    /// アーカイブ一覧バッファ上の現在カーソル行のエントリを読み取り専用の新規タブで開きます。
    pub fn open_archive_entry_at_cursor(&mut self) -> bool {
        let Some(ref ctx) = self.archive_context else {
            return false;
        };
        let line = self.cursor.pos.line;
        let Some(entry_idx) = ctx.line_to_entry.get(line).copied().flatten() else {
            return false;
        };
        let Some(entry) = ctx.entries.get(entry_idx).cloned() else {
            return false;
        };
        let archive_path = ctx.archive_path.clone();

        if entry.is_dir {
            self.status_message = Some(format!("📁 フォルダエントリです: {}", entry.name));
            return true;
        }

        let bytes = match vivivi_modes::read_zip_entry_bytes(&archive_path, entry.index) {
            Ok(b) => b,
            Err(e) => {
                self.status_message = Some(format!("📦 {e}"));
                return true;
            }
        };

        let (content, enc, nl) = vivivi_core::decode_bytes(&bytes);
        let archive_name = archive_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("archive.zip");
        let virtual_title = format!("{archive_name}::{}", entry.name);
        let inner_syntax = SyntaxLang::from_path(std::path::Path::new(&entry.name));

        self.sync_active_tab_state();
        let mut tab = crate::tui::tab::TabPage::new(self.next_tab_id, &content, None, enc, nl);
        tab.syntax_lang = inner_syntax;
        tab.is_read_only = true;
        tab.virtual_title = Some(virtual_title.clone());
        self.next_tab_id += 1;
        self.tabs.push(tab);
        let new_idx = self.tabs.len() - 1;
        self.load_tab_state(new_idx);
        self.set_read_only(true);
        self.syntax_lang = inner_syntax;
        self.virtual_title = Some(virtual_title.clone());
        self.reinit_treesitter();
        self.refresh_outline();
        self.sync_active_tab_state();

        self.status_message = Some(format!(
            "📦 [RO] {virtual_title} [{}/{}]（gt / gT で一覧へ戻る）",
            enc.name(),
            nl.name()
        ));
        true
    }

    /// 現在開いているファイルを、指定された文字エンコーディングで再読み込みします。
    pub fn reload_with_encoding(&mut self, enc: CharEncoding) -> Result<(), std::io::Error> {
        if let Some(path) = self.file_path.clone() {
            self.open_file_with_encoding(path, Some(enc))
        } else {
            self.encoding = enc;
            self.status_message = Some(format!(
                "文字エンコーディングを設定しました: {}",
                enc.name()
            ));
            Ok(())
        }
    }

    /// 現在開いているファイルのお気に入り登録／解除をトグル（切り替え）します。
    ///
    /// 無名バッファの場合はエラーメッセージをステータスラインに表示します。
    ///
    /// # Examples
    /// ```rust,ignore
    /// use vivivi_app::tui::App;
    ///
    /// let mut app = App::new("", None, Default::default(), Default::default());
    /// app.toggle_favorite_current_file();
    /// ```
    pub fn toggle_favorite_current_file(&mut self) {
        if let Some(ref path) = self.file_path {
            let is_fav = self.recent_manager.toggle_favorite(path.clone());
            let recent_file_path = get_recent_file_path();
            let _ = self.recent_manager.save_to_file(&recent_file_path);
            if is_fav {
                self.status_message = Some(format!("お気に入りに追加: {:?}", path));
            } else {
                self.status_message = Some(format!("お気に入りを解除: {:?}", path));
            }
        } else {
            self.status_message =
                Some("名前のないバッファはお気に入りに登録できません".to_string());
        }
    }
}
