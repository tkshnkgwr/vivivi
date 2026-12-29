//! ファイラー・PDF出力・設定適用・外部コマンド実行ダイアログ連携モジュール。

use std::path::PathBuf;

use super::{App, current_date_str};
use vivivi_core::{CharEncoding, NewlineType};

impl App {
    /// 2ペインファイラーを開きます (`:filer`)。
    pub fn open_filer(&mut self, path: Option<&std::path::Path>) {
        let valid_parent_dir = |p: &std::path::Path| -> Option<PathBuf> {
            let parent = p.parent()?;
            if !parent.as_os_str().is_empty() && parent.is_dir() {
                Some(parent.to_path_buf())
            } else {
                None
            }
        };

        let target_dir = if let Some(p) = path {
            if p.is_dir() {
                p.to_path_buf()
            } else {
                valid_parent_dir(p).unwrap_or_else(|| {
                    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
                })
            }
        } else if let Some(ref fp) = self.file_path {
            valid_parent_dir(fp)
                .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
        } else {
            std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
        };

        let filer = vivivi_modes::TwoPaneFiler::new(&target_dir);
        self.filer = Some(filer);
        self.show_filer = true;
        self.status_message = Some(
            self.tr(
                "2ペイン ファイラー起動 (Tab: 左右切替, Enter: 開く/入る, q/Esc: 閉じる)",
                "2-Pane Filer (Tab: switch, Enter: open, q/Esc: close)",
            )
            .to_string(),
        );
    }

    /// 2ペインファイラーを閉じます。
    pub fn close_filer(&mut self) {
        self.show_filer = false;
        self.filer_confirm_delete = false;
        self.filer = None;
    }

    /// 印刷プレビューおよび PDF 出力で指定可能な最小桁数
    pub const PREVIEW_MIN_COLUMNS: usize = 40;
    /// 印刷プレビューおよび PDF 出力で指定可能な最大桁数
    pub const PREVIEW_MAX_COLUMNS: usize = 240;

    /// 現在の印刷プレビュー横幅設定（`preview_columns`）と `PrintOptions` を反映した
    /// [`vivivi_modes::PrintSettings`] を生成します。
    pub fn current_print_settings(&self) -> vivivi_modes::PrintSettings {
        let (_, lines_per_page) = self.print_options.preview_grid_dimensions();
        let mut settings = vivivi_modes::PrintSettings {
            lines_per_page,
            columns_per_line: self
                .preview_columns
                .clamp(Self::PREVIEW_MIN_COLUMNS, Self::PREVIEW_MAX_COLUMNS),
            show_line_numbers: self.print_options.show_line_numbers,
            ..vivivi_modes::PrintSettings::default()
        };
        if !self.print_options.show_header {
            settings.header_format.clear();
        }
        if !self.print_options.show_footer {
            settings.footer_format.clear();
        }
        settings
    }

    /// 現在の `print_options`（用紙サイズ・向き・余白）から算出した推奨桁数を `preview_columns` へ同期します。
    pub fn sync_preview_columns_from_print_options(&mut self) {
        let (cols, _) = self.print_options.preview_grid_dimensions();
        self.preview_columns = cols.clamp(Self::PREVIEW_MIN_COLUMNS, Self::PREVIEW_MAX_COLUMNS);
    }

    /// 印刷プレビュー画面を開きます（`:preview [幅]` / `:print [幅]`）。
    pub fn open_print_preview(&mut self, columns: Option<usize>) {
        if let Some(cols) = columns {
            self.preview_columns = cols.clamp(Self::PREVIEW_MIN_COLUMNS, Self::PREVIEW_MAX_COLUMNS);
        }
        self.preview_is_print = true;
        self.regenerate_print_preview();
        self.show_preview = true;
        self.preview_scroll = 0;
        let cols = self.preview_columns;
        self.status_message = Some(if self.is_ja() {
            format!(
                "印刷プレビュー (幅:{cols}桁) [p:PDF保存, -/+:幅変更, j/k:スクロール, q/Esc:閉じる]"
            )
        } else {
            format!("Print Preview (w:{cols} cols) [p:PDF, -/+:width, j/k:scroll, q/Esc:close]")
        });
    }

    /// 現在のバッファと `preview_columns` から印刷プレビュー行を再生成します。
    pub fn regenerate_print_preview(&mut self) {
        let content = self.buffer.to_string();
        let file_name = self
            .file_path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("Untitled");
        let date_str = current_date_str();
        let settings = self.current_print_settings();
        let pages = vivivi_modes::paginate_text(&content, file_name, &date_str, &settings);
        let preview_text = vivivi_modes::format_preview_text(&pages);
        self.preview_lines = preview_text.lines().map(|s| s.to_string()).collect();
        let max_scroll = self.preview_lines.len().saturating_sub(1);
        self.preview_scroll = self.preview_scroll.min(max_scroll);
    }

    /// 印刷プレビューの横幅サイズ（桁数）を指定値へ変更し、表示中であれば即座に再描画用テキストを更新します。
    pub fn set_preview_columns(&mut self, columns: usize) {
        let clamped = columns.clamp(Self::PREVIEW_MIN_COLUMNS, Self::PREVIEW_MAX_COLUMNS);
        self.preview_columns = clamped;
        if self.show_preview && self.preview_is_print {
            self.regenerate_print_preview();
        }
        self.status_message = Some(if self.is_ja() {
            format!("印刷プレビュー横幅: {clamped} 桁")
        } else {
            format!("Print preview width: {clamped} cols")
        });
    }

    /// 印刷プレビューの横幅サイズを相対値（例: `-10` / `+10`）で調整します。
    pub fn adjust_preview_columns(&mut self, delta: isize) {
        let next = (self.preview_columns as isize).saturating_add(delta).clamp(
            Self::PREVIEW_MIN_COLUMNS as isize,
            Self::PREVIEW_MAX_COLUMNS as isize,
        ) as usize;
        self.set_preview_columns(next);
    }

    /// 現在開いているバッファの内容を PDF ファイルへエクスポートします。
    ///
    /// # 戻り値
    /// 成功した場合は保存先 `PathBuf`、失敗時はエラーメッセージ。
    pub fn export_pdf(&mut self, target_path: Option<&str>) -> Result<PathBuf, String> {
        let content = self.buffer.to_string();
        let doc_name = self
            .file_path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("Untitled");

        let out_path = if let Some(p) = target_path.filter(|s| !s.trim().is_empty()) {
            PathBuf::from(p.trim())
        } else if let Some(ref fp) = self.file_path {
            fp.with_extension("pdf")
        } else {
            PathBuf::from("Untitled.pdf")
        };

        let date_str = current_date_str();
        let html = crate::print_engine::generate_print_html(
            &content,
            doc_name,
            &date_str,
            self.syntax_lang,
            &self.print_options,
            false,
        );
        let rich_ok = crate::print_engine::try_export_rich_pdf(&html, &out_path).unwrap_or(false);
        if !rich_ok {
            let settings = self.current_print_settings();
            let pages = vivivi_modes::paginate_text(&content, doc_name, &date_str, &settings);
            vivivi_modes::export_to_pdf(&pages, &out_path)?;
        }

        let display_path = out_path.display().to_string();
        self.status_message = Some(if self.is_ja() {
            format!("PDFを出力しました: {display_path}")
        } else {
            format!("Exported PDF: {display_path}")
        });
        Ok(out_path)
    }

    /// 現在のバッファと `PrintOptions` から印刷用 HTML を生成し、OS ネイティブの印刷ダイアログを起動します。
    pub fn open_os_print_dialog(&mut self) -> Result<PathBuf, String> {
        let content = self.buffer.to_string();
        let doc_name = self
            .file_path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("Untitled");
        let date_str = current_date_str();
        let html = crate::print_engine::generate_print_html(
            &content,
            doc_name,
            &date_str,
            self.syntax_lang,
            &self.print_options,
            true,
        );
        let path = crate::print_engine::open_os_print_dialog(&html)?;
        self.status_message = Some(
            self.tr("OS 印刷ダイアログを起動しました", "Opened OS print dialog")
                .to_string(),
        );
        Ok(path)
    }

    /// 指定されたクリップボードプロバイダを注入した [`App`] を初期化します。
    pub fn with_clipboard_provider(
        initial_text: &str,
        file_path: Option<PathBuf>,
        encoding: CharEncoding,
        newline: NewlineType,
        provider: std::sync::Arc<std::sync::Mutex<dyn vivivi_vi::ClipboardProvider>>,
    ) -> Self {
        let mut app = Self::new(initial_text, file_path, encoding, newline);
        app.vi.set_clipboard_provider(provider);
        app
    }

    /// テスト用のインメモリ [`crate::tui::clipboard::MockClipboard`] を注入した [`App`] を初期化します。
    pub fn with_mock_clipboard(
        initial_text: &str,
        file_path: Option<PathBuf>,
        encoding: CharEncoding,
        newline: NewlineType,
    ) -> Self {
        Self::with_clipboard_provider(
            initial_text,
            file_path,
            encoding,
            newline,
            crate::tui::clipboard::MockClipboard::new_shared(),
        )
    }

    /// TUI 設定ダイアログを開き、現在の設定をバックアップに退避します。
    pub fn open_preferences_dialog(&mut self) {
        self.sync_runtime_to_config();
        self.tui_settings_backup = Some(self.config.clone());
        self.show_preferences_dialog = true;
    }

    /// TUI 設定ダイアログをキャンセルして閉じ、開く直前の設定に安全にロールバックします。
    pub fn cancel_preferences_dialog(&mut self) {
        if let Some(backup) = self.tui_settings_backup.take() {
            self.apply_config(&backup);
        }
        self.show_preferences_dialog = false;
        self.status_message = Some(
            self.tr(
                "設定変更を破棄して設定画面を閉じました",
                "Discarded changes and closed Preferences",
            )
            .to_string(),
        );
    }

    /// 外部設定構造体 [`crate::config::AppConfig`] を現在の実行時状態に適用します。
    pub fn apply_config(&mut self, cfg: &crate::config::AppConfig) {
        self.show_line_numbers = cfg.appearance.line_number;
        self.relative_number = cfg.appearance.relative_number;
        self.show_ruler = cfg.appearance.ruler;
        self.tab_width = cfg.editing.tab_width.max(1);
        self.wrap = cfg.appearance.wrap;
        self.change_tracker.enabled = cfg.appearance.gutter_markers;
        self.list_chars_config.enabled = cfg.invisibles.enabled;
        let mut tab_chars = cfg.invisibles.tab.chars();
        let tab_head = tab_chars.next().unwrap_or('▸');
        let tab_fill = tab_chars.next().unwrap_or('-');
        self.list_chars_config.tab = (tab_head, tab_fill);
        self.list_chars_config.zenkaku_space = cfg.invisibles.zenkaku_space.clone().into();
        self.list_chars_config.space = cfg.invisibles.space;
        self.list_chars_config.eol = cfg.invisibles.eol;
        let cb_opt = vivivi_vi::ClipboardOption::parse(&cfg.general.clipboard);
        self.vi.set_clipboard_option(cb_opt);
        self.vi.ignorecase = cfg.editing.ignorecase;
        self.vi.smartcase = cfg.editing.smartcase;
        self.active_theme = crate::theme::Theme::load_by_name(&cfg.appearance.theme);
        self.config = cfg.clone();
        self.sync_update_config();
    }

    /// 現在のエディタ実行時状態（行番号、折り返し、不可視文字など）を設定構造体に同期させます。
    pub fn sync_runtime_to_config(&mut self) {
        self.config.appearance.line_number = self.show_line_numbers;
        self.config.appearance.relative_number = self.relative_number;
        self.config.appearance.ruler = self.show_ruler;
        self.config.editing.tab_width = self.tab_width;
        self.config.editing.keisen_protect = self.keisen_mode.is_active;
        self.config.editing.ignorecase = self.vi.ignorecase;
        self.config.editing.smartcase = self.vi.smartcase;
        self.config.appearance.wrap = self.wrap;
        self.config.appearance.gutter_markers = self.change_tracker.enabled;
        self.config.invisibles.enabled = self.list_chars_config.enabled;
        self.config.invisibles.tab = format!(
            "{}{}",
            self.list_chars_config.tab.0, self.list_chars_config.tab.1
        );
        self.config.invisibles.zenkaku_space = self.list_chars_config.zenkaku_space.to_string();
        self.config.invisibles.space = self.list_chars_config.space;
        self.config.invisibles.eol = self.list_chars_config.eol;
        self.config.general.clipboard = match self.vi.clipboard_option() {
            vivivi_vi::ClipboardOption::None => "none".to_string(),
            vivivi_vi::ClipboardOption::Unnamed => "unnamed".to_string(),
            vivivi_vi::ClipboardOption::UnnamedPlus => "unnamedplus".to_string(),
        };
    }

    /// 外部コマンド実行ダイアログ (cmdExecDlg) を開きます。
    pub fn open_cmd_exec_dialog(&mut self) {
        self.show_cmd_exec_dialog = true;
        self.cmd_exec_output_preview = None;
    }

    /// 外部コマンド実行ダイアログ (cmdExecDlg) を閉じます。
    pub fn close_cmd_exec_dialog(&mut self) {
        self.show_cmd_exec_dialog = false;
        self.cmd_exec_output_preview = None;
    }

    /// OnePointTips（操作ヒント）ダイアログを開きます。
    pub fn open_tips_dialog(&mut self) {
        self.show_tips_dialog = true;
    }

    /// OnePointTips（操作ヒント）ダイアログを閉じます。
    pub fn close_tips_dialog(&mut self) {
        self.show_tips_dialog = false;
    }

    /// 次の OnePointTip へ進みます。
    pub fn next_tip(&mut self) {
        let count = crate::tips::tip_count();
        if count > 0 {
            self.tips_index = (self.tips_index + 1) % count;
        }
    }

    /// 前の OnePointTip へ戻ります。
    pub fn prev_tip(&mut self) {
        let count = crate::tips::tip_count();
        if count > 0 {
            self.tips_index = (self.tips_index + count - 1) % count;
        }
    }

    /// 外部コマンド実行ダイアログの入力コマンドと選択モードを実行します。
    pub fn execute_cmd_exec_dialog(&mut self) {
        let cmd = self.cmd_exec_input.trim().to_string();
        if cmd.is_empty() {
            return;
        }
        let is_ja = self.is_ja();
        match self.cmd_exec_mode {
            0 => {
                // 実行のみ (結果プレビュー)
                match self.execute_shell_command(&cmd) {
                    Ok(out) => {
                        self.cmd_exec_output_preview = Some(out);
                        self.status_message = Some(if is_ja {
                            format!("!{cmd} ➔ 実行完了")
                        } else {
                            format!("!{cmd} -> done")
                        });
                        self.request_file_tree_refresh();
                    }
                    Err(e) => {
                        self.cmd_exec_output_preview = Some(if is_ja {
                            format!("エラー: {e}")
                        } else {
                            format!("Error: {e}")
                        });
                        self.status_message = Some(if is_ja {
                            format!("コマンド実行エラー: {e}")
                        } else {
                            format!("Command error: {e}")
                        });
                    }
                }
            }
            1 => {
                // バッファ挿入 (:r !)
                match self.read_command_into_buffer(&cmd, None) {
                    Ok(count) => {
                        self.status_message = Some(if is_ja {
                            format!(":r !{cmd} ➔ {count} 行を挿入しました")
                        } else {
                            format!(":r !{cmd} -> inserted {count} lines")
                        });
                        self.close_cmd_exec_dialog();
                    }
                    Err(e) => {
                        self.cmd_exec_output_preview = Some(if is_ja {
                            format!("エラー: {e}")
                        } else {
                            format!("Error: {e}")
                        });
                        self.status_message = Some(if is_ja {
                            format!("コマンド読込エラー: {e}")
                        } else {
                            format!("Read error: {e}")
                        });
                    }
                }
            }
            2 => {
                // 選択行置換 (:[range]!)
                let (start, end) = match self.cursor.anchor {
                    Some(anchor) => (
                        anchor.line.min(self.cursor.pos.line),
                        anchor.line.max(self.cursor.pos.line),
                    ),
                    None => (self.cursor.pos.line, self.cursor.pos.line),
                };
                match self.filter_range_with_command(&cmd, start, end) {
                    Ok(count) => {
                        self.status_message = Some(if is_ja {
                            format!(":[range]!{cmd} ➔ {count} 行に置換しました")
                        } else {
                            format!(":[range]!{cmd} -> replaced {count} lines")
                        });
                        self.close_cmd_exec_dialog();
                    }
                    Err(e) => {
                        self.cmd_exec_output_preview = Some(if is_ja {
                            format!("エラー: {e}")
                        } else {
                            format!("Error: {e}")
                        });
                        self.status_message = Some(if is_ja {
                            format!("置換エラー: {e}")
                        } else {
                            format!("Filter error: {e}")
                        });
                    }
                }
            }
            _ => {}
        }
    }
}
