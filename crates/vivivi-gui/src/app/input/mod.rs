//! `egui` 入力イベント変換・IME Preedit 保護・削除パーティクル生成ディスパッチモジュール。

use eframe::egui;
use egui::{Event, Key, Modifiers, Pos2};
use unicode_width::UnicodeWidthChar;
use vivivi_app::AppKeyEvent;
use vivivi_vi::ViMode;

mod event_handlers;
mod keymap;

use event_handlers::EventDispatchFlags;
pub use keymap::egui_key_to_app_key;

use super::ViviviGuiApp;
use crate::particles::extract_deleted_line_segment;

impl ViviviGuiApp {
    /// 指定されたパスのファイルを開きます。
    ///
    /// 既存のバッファが無名かつ未編集で空の場合はそのタブで開き、
    /// それ以外の場合は新しいタブ（`:tabnew`）として開きます。
    pub fn open_file_path(&mut self, path: std::path::PathBuf) {
        let is_single_empty_unmodified = self.core.tabs.len() <= 1
            && self.core.file_path.is_none()
            && !self.core.buffer.is_modified()
            && self.core.buffer.is_empty();

        if is_single_empty_unmodified {
            if let Err(e) = self.core.open_file(path.clone()) {
                self.core.status_message = Some(if self.is_ja() {
                    format!("ファイルを開けませんでした: {e}")
                } else {
                    format!("Failed to open file: {e}")
                });
                return;
            }
        } else {
            self.core.new_tab(Some(path.clone()));
        }

        // サイドバーのファイルツリーの現在地を開いたファイルの親ディレクトリに自動追従
        if let Some(parent) = path.parent() {
            self.navigate_sidebar_dir(parent.to_path_buf());
        }
    }

    /// 指定されたフォルダをサイドバーのルートディレクトリとして開きます。
    pub fn open_folder_path(&mut self, dir: std::path::PathBuf) {
        self.navigate_sidebar_dir(dir.clone());
        self.sidebar_open = true;
        self.sidebar_tab = super::SidebarTab::Files;
        self.core.status_message = Some(if self.is_ja() {
            format!("フォルダを開きました: {}", dir.display())
        } else {
            format!("Opened folder: {}", dir.display())
        });
    }

    /// OS ネイティブの「ファイルを開く」ダイアログを表示し、選択されたファイルを開きます。
    pub(crate) fn trigger_open_file_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_directory(&self.current_dir)
            .pick_file()
        {
            self.open_file_path(path);
        }
    }

    /// OS ネイティブの「フォルダを開く」ダイアログを表示し、選択されたフォルダをサイドバーで開きます。
    pub(crate) fn trigger_open_folder_dialog(&mut self) {
        if let Some(dir) = rfd::FileDialog::new()
            .set_directory(&self.current_dir)
            .pick_folder()
        {
            self.open_folder_path(dir);
        }
    }

    /// OS からドラッグ＆ドロップされたファイルを処理します。
    ///
    /// 既存のバッファが無名かつ未編集で空の場合はそのタブで開き、
    /// それ以外の場合は新しいタブ（`:tabnew`）として順次開きます。
    pub fn handle_drag_and_drop_files(&mut self, dropped_files: &[egui::DroppedFileHandle]) {
        for file in dropped_files {
            self.open_file_path(file.path().to_path_buf());
        }
    }

    /// キーイベントを共通 `App` コアへ転送し、文字削除が発生した場合は
    /// 該当グリフのスクリーン座標から落下アニメーション用パーティクルを生成します。
    pub(crate) fn dispatch_key_with_particles(&mut self, key: AppKeyEvent) {
        if !self.particles.enabled {
            self.core.handle_key(key);
            return;
        }

        let prev_active_tab = self.core.active_tab;
        let prev_tab_count = self.core.tabs.len();
        let prev_active_window = self.core.active_window;
        let prev_file_path = self.core.file_path.clone();
        let prev_len = self.core.buffer.len();
        let prev_line_count = self.core.buffer.line_count();
        let prev_cur_line = self.core.cursor.pos.line;
        let prev_line_str = self.core.buffer.get_line(prev_cur_line).unwrap_or_default();

        self.core.handle_key(key);

        // タブ切替 (gt/gT/:q)・ウィンドウ切替 (Ctrl-W)・別ファイル読込 (:e 等) でバッファ自体が
        // 切り替わった場合は削除ではないためパーティクルを発火しない
        if self.core.active_tab != prev_active_tab
            || self.core.tabs.len() != prev_tab_count
            || self.core.active_window != prev_active_window
            || self.core.file_path != prev_file_path
        {
            return;
        }

        let new_len = self.core.buffer.len();
        if new_len >= prev_len {
            return;
        }

        let vis_row = prev_cur_line.saturating_sub(self.core.scroll.0);
        let row_y = self.last_active_text_origin.y + (vis_row as f32) * self.line_height;
        let scroll_col = self.core.scroll.1;
        let tab_width = self.core.tab_width.max(1);

        if self.core.buffer.line_count() == prev_line_count {
            // 同一行内の文字削除 (x, X, dw, D, Backspace, Delete 等)
            let new_line_str = self.core.buffer.get_line(prev_cur_line).unwrap_or_default();
            if let Some((start_char_idx, deleted_chars)) =
                extract_deleted_line_segment(&prev_line_str, &new_line_str)
            {
                let mut vis_col: usize = 0;
                for (idx, ch) in prev_line_str.chars().enumerate() {
                    let ch_w = if ch == '\t' {
                        tab_width - (vis_col % tab_width)
                    } else {
                        UnicodeWidthChar::width(ch).unwrap_or(1).max(1)
                    };
                    if idx >= start_char_idx && idx < start_char_idx + deleted_chars.len() {
                        let char_x = self.last_active_text_origin.x
                            + (vis_col.saturating_sub(scroll_col) as f32) * self.last_char_width;
                        let drop_color = self.palette().accent_red;
                        self.particles
                            .spawn_char(ch, Pos2::new(char_x, row_y), drop_color);
                    }
                    vis_col += ch_w;
                }
            }
        } else {
            // 行削除 (dd, dj 等) または改行結合時の落下パーティクル生成
            let mut vis_col: usize = 0;
            for ch in prev_line_str.chars().take(64) {
                let ch_w = if ch == '\t' {
                    tab_width - (vis_col % tab_width)
                } else {
                    UnicodeWidthChar::width(ch).unwrap_or(1).max(1)
                };
                let char_x = self.last_active_text_origin.x
                    + (vis_col.saturating_sub(scroll_col) as f32) * self.last_char_width;
                let drop_color = self.palette().accent_red;
                self.particles
                    .spawn_char(ch, Pos2::new(char_x, row_y), drop_color);
                vis_col += ch_w;
            }
        }
    }

    /// `egui` の入力イベント列（`Event::Key`, `Event::Text`, `Event::Ime`, `Event::Paste`）を解析し、
    /// 共通 [`vivivi_app::App`] コア層の入力ハンドラへ流し込みます。
    ///
    /// 日本語 IME の未確定文字列（`ImeEvent::Preedit`）が存在する間は、OS 側の変換操作と競合する
    /// `Backspace` / `Enter` / `Escape` / 矢印キーを自動的にブロックして背後バッファを保護します。
    ///
    /// # Examples
    /// ```
    /// use egui::{Event, Modifiers};
    /// use vivivi_app::App;
    /// use vivivi_core::{CharEncoding, NewlineType};
    /// use vivivi_gui::ViviviGuiApp;
    /// use vivivi_vi::ViMode;
    ///
    /// let core = App::new("abc", None, CharEncoding::Utf8, NewlineType::Lf);
    /// let mut gui = ViviviGuiApp::from_core(core);
    /// gui.process_egui_events(&[Event::Text("i".to_string())], Modifiers::NONE);
    /// assert_eq!(gui.core.mode(), ViMode::Insert);
    /// ```
    pub fn process_egui_events(&mut self, events: &[Event], current_modifiers: Modifiers) {
        self.process_egui_events_internal(events, current_modifiers, true);
    }

    /// 現在のビジュアル選択範囲をクリップボードへコピーし、ビジュアルモードを解除します。
    pub(crate) fn copy_selection_to_clipboard(&mut self) -> bool {
        if self.core.mode().is_visual()
            && let Some(text) = self.core.get_selected_text()
        {
            let count = text.chars().count();
            self.core.set_clipboard_text(&text);
            self.core.status_message = Some(if self.is_ja() {
                format!("{count} 文字をコピーしました")
            } else {
                format!("Copied {count} chars")
            });
            self.core.cursor.anchor = None;
            self.core.vi.set_mode(ViMode::Normal);
            return true;
        }
        false
    }

    /// 現在のビジュアル選択範囲をクリップボードへコピーして削除（切り取り）します。
    pub(crate) fn cut_selection_to_clipboard(&mut self) -> bool {
        if self.core.guard_read_only() {
            return false;
        }
        if self.core.mode().is_visual()
            && let Some(text) = self.core.get_selected_text()
        {
            let count = text.chars().count();
            self.core.set_clipboard_text(&text);
            self.core.delete_selected_text();
            self.core.status_message = Some(if self.is_ja() {
                format!("{count} 文字を切り取りました")
            } else {
                format!("Cut {count} chars")
            });
            return true;
        }
        false
    }

    /// バッファ全体を選択（`VisualLine`）します。
    pub(crate) fn select_all_buffer(&mut self) {
        let total_lines = self.core.buffer.line_count();
        if total_lines > 0 {
            self.core.vi.set_mode(ViMode::VisualLine);
            self.core.cursor.anchor = Some(vivivi_core::CursorPosition::new(0, 0));
            self.core.cursor.pos =
                vivivi_core::CursorPosition::new(total_lines.saturating_sub(1), 0);
            self.core.status_message =
                Some(self.tr("-- 全選択 --", "-- ALL SELECTED --").to_string());
        }
    }

    /// ホイールイベントを除外して入力イベントを処理します（描画時に領域判定付きでホイールを処理する場合に使用）。
    pub(crate) fn process_egui_events_without_wheel(
        &mut self,
        events: &[Event],
        current_modifiers: Modifiers,
    ) {
        self.process_egui_events_internal(events, current_modifiers, false);
    }

    /// 指定ウィンドウに対してマウスホイール垂直スクロールを適用します。
    pub(crate) fn apply_editor_mouse_wheel(
        &mut self,
        delta_y: f32,
        target_window_idx: usize,
        view_height: usize,
        view_width: usize,
    ) {
        let max_line = self.core.buffer.line_count().saturating_sub(1);
        let vh = view_height.max(1);
        let vw = view_width.max(1);
        let is_active = target_window_idx == self.core.active_window;

        if is_active {
            if delta_y < -0.1 {
                let lines = ((-delta_y).ceil() as usize).clamp(1, 5);
                self.core.scroll.0 = (self.core.scroll.0 + lines).min(max_line);
                if self.core.cursor.pos.line < self.core.scroll.0 {
                    self.core.cursor.pos.line = self.core.scroll.0;
                    self.core.clamp_cursor();
                }
            } else if delta_y > 0.1 {
                let lines = (delta_y.ceil() as usize).clamp(1, 5);
                self.core.scroll.0 = self.core.scroll.0.saturating_sub(lines);
                let max_vis_line = self.max_visible_line_from_scroll(
                    self.core.scroll.0,
                    vh,
                    vw,
                    Some((self.core.cursor.pos.line, self.core.cursor.pos.col)),
                );
                if self.core.cursor.pos.line > max_vis_line {
                    self.core.cursor.pos.line = max_vis_line;
                    self.core.clamp_cursor();
                }
            }
            if let Some(win) = self.core.windows.get_mut(self.core.active_window) {
                win.cursor = self.core.cursor.clone();
                win.scroll = self.core.scroll;
            }
        } else if let Some(win) = self.core.windows.get(target_window_idx) {
            let mut next_scroll = win.scroll;
            let mut next_cursor = win.cursor.clone();
            if delta_y < -0.1 {
                let lines = ((-delta_y).ceil() as usize).clamp(1, 5);
                next_scroll.0 = (next_scroll.0 + lines).min(max_line);
                if next_cursor.pos.line < next_scroll.0 {
                    next_cursor.pos.line = next_scroll.0;
                }
            } else if delta_y > 0.1 {
                let lines = (delta_y.ceil() as usize).clamp(1, 5);
                next_scroll.0 = next_scroll.0.saturating_sub(lines);
                let max_vis_line = self.max_visible_line_from_scroll(next_scroll.0, vh, vw, None);
                if next_cursor.pos.line > max_vis_line {
                    next_cursor.pos.line = max_vis_line;
                }
            }
            let line_len = self
                .core
                .buffer
                .get_line(next_cursor.pos.line)
                .map(|s| s.chars().count())
                .unwrap_or(0);
            next_cursor.pos.col = next_cursor.pos.col.min(line_len);
            if let Some(win) = self.core.windows.get_mut(target_window_idx) {
                win.scroll = next_scroll;
                win.cursor = next_cursor;
            }
        }
    }

    fn process_egui_events_internal(
        &mut self,
        events: &[Event],
        current_modifiers: Modifiers,
        handle_wheel: bool,
    ) {
        // 設定ダイアログ・名前を付けて保存ダイアログ表示中は、エディタへのキー入力を完全に遮断
        if self.settings_dialog.is_open || self.save_as_dialog.open {
            self.handle_dialog_events(events);
            return;
        }

        // Mermaid 拡大・原寸表示モーダルが開いている間は、背後のプレビューやエディタへキーを突き抜けさせない
        if self.mermaid_cache.viewer.open {
            self.handle_mermaid_viewer_events(events);
            return;
        }

        let is_modal_active = self.is_any_modal_open();
        // モーダル非表示でも、サイドバー検索欄等の egui テキスト入力ウィジェットにフォーカスがある場合は
        // キー・テキスト・IME イベントをエディタ本体へ横取りしない。
        if !is_modal_active && self.egui_wants_keyboard {
            for event in events {
                if matches!(event, Event::WindowFocused(false)) {
                    self.ime_preedit.clear();
                    self.mouse_drag_window = None;
                }
            }
            return;
        }

        let mut flags = EventDispatchFlags {
            is_modal_active,
            is_text_widget_modal: self.core.show_cmd_exec_dialog
                || self.settings_dialog.is_open
                || (self.core.show_preview && self.egui_wants_keyboard),
            ime_was_active_at_frame_start: !self.ime_preedit.is_empty(),
            ime_committed_this_frame: false,
            has_copy_event: events.iter().any(|e| matches!(e, Event::Copy)),
            has_paste_event: events.iter().any(|e| matches!(e, Event::Paste(_))),
            has_visual_cut: self.core.mode().is_visual()
                && events.iter().any(|e| matches!(e, Event::Cut)),
            has_ctrl_v_key: events.iter().any(|e| {
                matches!(
                    e,
                    Event::Key {
                        key: Key::V,
                        pressed: true,
                        modifiers,
                        ..
                    } if modifiers.ctrl && !modifiers.shift && !modifiers.alt
                )
            }),
        };

        for event in events {
            match event {
                // 0. ウィンドウフォーカス喪失時の状態クリーンアップ
                Event::WindowFocused(false) => {
                    self.ime_preedit.clear();
                    self.mouse_drag_window = None;
                }

                // 1. 日本語 IME イベントの処理
                #[allow(deprecated)]
                Event::Ime(ime_event) => {
                    self.handle_ime_event(
                        ime_event,
                        flags.is_modal_active,
                        &mut flags.ime_committed_this_frame,
                    );
                }

                // 2. 確定テキスト入力イベント（通常キー打鍵）
                Event::Text(text) => {
                    self.handle_text_event(text, current_modifiers, &flags);
                }

                // 3. コピー・切り取り・ペースト（Ctrl+C / Ctrl+X / Ctrl+V 等）イベント
                Event::Copy => {
                    if !flags.is_modal_active {
                        self.copy_selection_to_clipboard();
                    }
                }

                Event::Cut => {
                    if !flags.is_modal_active {
                        self.cut_selection_to_clipboard();
                    }
                }

                Event::Paste(text) => {
                    self.handle_paste_event(text, flags.is_modal_active, flags.has_ctrl_v_key);
                }

                // 4. 物理・論理キー押下イベント（特殊キーおよび Ctrl/Alt ショートカット）
                Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => {
                    self.handle_key_event(*key, *modifiers, &flags);
                }

                // 5. マウスホイールによるスクロール
                Event::MouseWheel { delta, .. } if handle_wheel => {
                    self.handle_mouse_wheel_event(delta.y, flags.is_modal_active);
                }

                _ => {}
            }
        }

        // ノーマルモードへ復帰した際は IME の未確定状態を確実にクリア
        if self.core.mode() == ViMode::Normal && !self.core.is_migemo_search {
            self.ime_preedit.clear();
            self.ime_enabled = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vivivi_core::{CharEncoding, NewlineType};

    /// サイドバー検索欄等の egui テキスト入力ウィジェットにフォーカスがあるとき、
    /// エディタ本体へキー・テキストイベントが横取りされないことを検証する。
    #[test]
    fn test_egui_wants_keyboard_blocks_editor_capture() {
        let app = vivivi_app::App::new("hello", None, CharEncoding::Utf8, NewlineType::Lf);
        let mut gui = ViviviGuiApp::from_core(app);
        gui.egui_wants_keyboard = true;
        gui.ime_preedit = "変換中".to_string();

        // 文字入力・Enter・i キーなどがエディタ本体へ横取りされないこと
        gui.process_egui_events(
            &[Event::Text("i".to_string()), Event::Text("abc".to_string())],
            Modifiers::NONE,
        );
        assert_eq!(gui.core.mode(), ViMode::Normal);
        assert_eq!(gui.core.buffer.to_string(), "hello");

        // WindowFocused(false) のクリーンアップは行われること
        gui.process_egui_events(&[Event::WindowFocused(false)], Modifiers::NONE);
        assert!(gui.ime_preedit.is_empty());
    }
}
