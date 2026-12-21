//! `egui` 入力イベント変換・IME Preedit 保護・削除パーティクル生成ディスパッチモジュール。

use eframe::egui;
use egui::{Event, ImeEvent, Key, Modifiers, Pos2};
use unicode_width::UnicodeWidthChar;
use vivivi_app::{AppKeyEvent, KeyCode, KeyModifiers};
use vivivi_vi::ViMode;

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
                self.core.status_message = Some(format!("ファイルを開けませんでした: {e}"));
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
        self.core.status_message = Some(format!("フォルダを開きました: {}", dir.display()));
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
            self.core.status_message = Some(format!("{count} 文字をコピーしました"));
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
            self.core.status_message = Some(format!("{count} 文字を切り取りました"));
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
            self.core.status_message = Some("-- 全選択 --".to_string());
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
    ) {
        let max_line = self.core.buffer.line_count().saturating_sub(1);
        let vh = view_height.max(1);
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
                let max_vis_line = self.core.scroll.0 + vh.saturating_sub(1);
                if self.core.cursor.pos.line > max_vis_line {
                    self.core.cursor.pos.line = max_vis_line;
                    self.core.clamp_cursor();
                }
            }
            if let Some(win) = self.core.windows.get_mut(self.core.active_window) {
                win.cursor = self.core.cursor.clone();
                win.scroll = self.core.scroll;
            }
        } else if let Some(win) = self.core.windows.get_mut(target_window_idx) {
            if delta_y < -0.1 {
                let lines = ((-delta_y).ceil() as usize).clamp(1, 5);
                win.scroll.0 = (win.scroll.0 + lines).min(max_line);
                if win.cursor.pos.line < win.scroll.0 {
                    win.cursor.pos.line = win.scroll.0;
                }
            } else if delta_y > 0.1 {
                let lines = (delta_y.ceil() as usize).clamp(1, 5);
                win.scroll.0 = win.scroll.0.saturating_sub(lines);
                let max_vis_line = win.scroll.0 + vh.saturating_sub(1);
                if win.cursor.pos.line > max_vis_line {
                    win.cursor.pos.line = max_vis_line;
                }
            }
            let line_len = self
                .core
                .buffer
                .get_line(win.cursor.pos.line)
                .map(|s| s.chars().count())
                .unwrap_or(0);
            win.cursor.pos.col = win.cursor.pos.col.min(line_len);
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
            for event in events {
                match event {
                    #[allow(deprecated)]
                    Event::Ime(ime_event) => match ime_event {
                        ImeEvent::Enabled => {
                            self.ime_enabled = true;
                        }
                        ImeEvent::Preedit { text, .. } => {
                            if text != "\n" && text != "\r" {
                                self.ime_enabled = true;
                                self.ime_preedit = text.clone();
                            }
                        }
                        ImeEvent::Commit(_) | ImeEvent::Disabled => {
                            self.ime_preedit.clear();
                            self.ime_enabled = false;
                        }
                        ImeEvent::DeleteSurrounding { .. } => {}
                    },
                    Event::WindowFocused(false) => {
                        self.ime_preedit.clear();
                        self.mouse_drag_window = None;
                    }
                    Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } => {
                        // Esc キー（IME 変換中でない場合のみ）または Ctrl+, で設定ダイアログをキャンセルして閉じる
                        if (*key == Key::Escape && self.ime_preedit.is_empty())
                            || (modifiers.ctrl && *key == Key::Comma)
                        {
                            self.cancel_settings_dialog(None);
                        }
                    }
                    _ => {}
                }
            }
            return;
        }

        // Mermaid 拡大・原寸表示モーダルが開いている間は、背後のプレビューやエディタへキーを突き抜けさせない
        if self.mermaid_cache.viewer.open {
            for event in events {
                match event {
                    Event::WindowFocused(false) => {
                        self.ime_preedit.clear();
                        self.mouse_drag_window = None;
                    }
                    Event::Key {
                        key: Key::Escape,
                        pressed: true,
                        ..
                    } if self.ime_preedit.is_empty() => {
                        self.mermaid_cache.close_viewer();
                    }
                    Event::Text(text) => {
                        for ch in text.chars() {
                            match ch {
                                'q' | 'Q' => self.mermaid_cache.close_viewer(),
                                '0' => {
                                    self.mermaid_cache.viewer.zoom_mode =
                                        crate::mermaid::MermaidZoomMode::Actual;
                                }
                                'f' | 'F' => {
                                    self.mermaid_cache.viewer.zoom_mode =
                                        crate::mermaid::MermaidZoomMode::Fit;
                                }
                                '+' | '=' => {
                                    let cur = match self.mermaid_cache.viewer.zoom_mode {
                                        crate::mermaid::MermaidZoomMode::Custom(z) => z,
                                        _ => 1.0,
                                    };
                                    self.mermaid_cache.viewer.zoom_mode =
                                        crate::mermaid::MermaidZoomMode::Custom(
                                            (cur + 0.25).clamp(0.25, 4.0),
                                        );
                                }
                                '-' => {
                                    let cur = match self.mermaid_cache.viewer.zoom_mode {
                                        crate::mermaid::MermaidZoomMode::Custom(z) => z,
                                        _ => 1.0,
                                    };
                                    self.mermaid_cache.viewer.zoom_mode =
                                        crate::mermaid::MermaidZoomMode::Custom(
                                            (cur - 0.25).clamp(0.25, 4.0),
                                        );
                                }
                                _ => {}
                            }
                        }
                    }
                    _ => {}
                }
            }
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
        let ime_was_active_at_frame_start = !self.ime_preedit.is_empty();
        let is_text_widget_modal = self.core.show_cmd_exec_dialog
            || self.settings_dialog.is_open
            || (self.core.show_preview && self.egui_wants_keyboard);
        let has_copy_event = events.iter().any(|e| matches!(e, Event::Copy));
        let has_paste_event = events.iter().any(|e| matches!(e, Event::Paste(_)));
        let has_visual_cut =
            self.core.mode().is_visual() && events.iter().any(|e| matches!(e, Event::Cut));
        let has_ctrl_v_key = events.iter().any(|e| {
            matches!(
                e,
                Event::Key {
                    key: Key::V,
                    pressed: true,
                    modifiers,
                    ..
                } if modifiers.ctrl && !modifiers.shift && !modifiers.alt
            )
        });
        let mut ime_committed_this_frame = false;

        for event in events {
            match event {
                // 0. ウィンドウフォーカス喪失時の状態クリーンアップ
                Event::WindowFocused(false) => {
                    self.ime_preedit.clear();
                    self.mouse_drag_window = None;
                }

                // 1. 日本語 IME イベントの処理
                #[allow(deprecated)]
                Event::Ime(ime_event) => match ime_event {
                    ImeEvent::Enabled => {
                        self.ime_enabled = true;
                    }
                    ImeEvent::Preedit { text, .. } => {
                        if text != "\n" && text != "\r" {
                            self.ime_enabled = true;
                            self.ime_preedit = text.clone();
                        }
                    }
                    ImeEvent::Commit(text) => {
                        self.ime_preedit.clear();
                        self.ime_enabled = false;
                        ime_committed_this_frame = true;
                        if is_modal_active {
                            continue;
                        }
                        for ch in text.chars() {
                            if ch != '\r' && ch != '\n' {
                                self.dispatch_key_with_particles(AppKeyEvent::char(ch));
                            }
                        }
                    }
                    ImeEvent::Disabled => {
                        self.ime_preedit.clear();
                        self.ime_enabled = false;
                    }
                    ImeEvent::DeleteSurrounding { .. } => {}
                },

                // 2. 確定テキスト入力イベント（通常キー打鍵）
                Event::Text(text) => {
                    // IME 確定直後の同一フレーム、IME 変換中、または Ctrl/Alt 押下時は Text イベントを無視
                    let is_ctrl_or_alt = current_modifiers.ctrl
                        || current_modifiers.alt
                        || current_modifiers.command;
                    if ime_committed_this_frame || !self.ime_preedit.is_empty() || is_ctrl_or_alt {
                        continue;
                    }

                    // モーダル表示中はモーダル操作キーのみを転送し本文への入力をブロック
                    if is_modal_active {
                        if !is_text_widget_modal && self.is_any_modal_open() {
                            for ch in text.chars() {
                                if !self.is_any_modal_open() {
                                    break;
                                }
                                if matches!(
                                    ch,
                                    'q' | 'Q'
                                        | 'j'
                                        | 'J'
                                        | 'k'
                                        | 'K'
                                        | 'p'
                                        | 'P'
                                        | 'f'
                                        | 'd'
                                        | 'D'
                                        | 'u'
                                        | 'U'
                                        | ' '
                                        | 'g'
                                        | 'G'
                                        | 'm'
                                        | 'M'
                                        | 'h'
                                        | 'l'
                                        | 'c'
                                        | 'x'
                                        | 'y'
                                        | 'Y'
                                        | 'n'
                                        | 'N'
                                        | '['
                                        | ']'
                                        | '-'
                                        | '+'
                                        | '='
                                ) {
                                    self.core.handle_key(AppKeyEvent::char(ch));
                                }
                            }
                        }

                        continue;
                    }

                    let shift_mod = if current_modifiers.shift {
                        KeyModifiers::SHIFT
                    } else {
                        KeyModifiers::NONE
                    };

                    for ch in text.chars() {
                        if ch != '\r' && ch != '\n' && ch != '\t' && !ch.is_control() {
                            let mods = if ch.is_ascii_alphabetic() {
                                shift_mod
                            } else {
                                KeyModifiers::NONE
                            };
                            self.dispatch_key_with_particles(AppKeyEvent::new(
                                KeyCode::Char(ch),
                                mods,
                            ));
                        }
                    }
                }

                // 3. コピー・切り取り・ペースト（Ctrl+C / Ctrl+X / Ctrl+V 等）イベント
                Event::Copy => {
                    if !is_modal_active {
                        self.copy_selection_to_clipboard();
                    }
                }

                Event::Cut => {
                    if !is_modal_active {
                        self.cut_selection_to_clipboard();
                    }
                }

                Event::Paste(text) => {
                    if is_modal_active {
                        continue;
                    }

                    let is_windows_preset = self
                        .core
                        .config
                        .keymap
                        .preset
                        .eq_ignore_ascii_case("windows");
                    let is_vi_nav_mode = matches!(
                        self.core.mode(),
                        ViMode::Normal | ViMode::Visual | ViMode::VisualLine | ViMode::VisualBlock
                    ) && !self.core.is_migemo_search;

                    if !is_windows_preset && is_vi_nav_mode {
                        // 実機 Ctrl+V 打鍵時は同一フレームに Event::Key(Ctrl+V) も届くため、
                        // 二重発火（VisualBlock に入って即解除される現象）を防ぐ。
                        if !has_ctrl_v_key && self.core.mode() == ViMode::Normal {
                            self.dispatch_key_with_particles(AppKeyEvent::new(
                                KeyCode::Char('v'),
                                KeyModifiers::CONTROL,
                            ));
                        }
                    } else if is_vi_nav_mode {
                        // Normal/Visual 系モードでの貼り付け（Windows プリセット Ctrl+V 等）は
                        // Vi コマンド暴走を防ぎ、Read-Only 保護付きで安全にテキスト挿入する
                        let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
                        self.core.insert_text_at_cursor(&normalized);
                    } else {
                        for ch in text.chars() {
                            if ch == '\n' {
                                self.dispatch_key_with_particles(AppKeyEvent::new(
                                    KeyCode::Enter,
                                    KeyModifiers::NONE,
                                ));
                            } else if ch != '\r' {
                                self.dispatch_key_with_particles(AppKeyEvent::char(ch));
                            }
                        }
                    }
                }

                // 4. 物理・論理キー押下イベント（特殊キーおよび Ctrl/Alt ショートカット）
                Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => {
                    // 同一フレーム内で IME 確定直後の Enter による誤改行を防止
                    if ime_committed_this_frame && *key == Key::Enter {
                        continue;
                    }

                    // IME 未確定文字列の変換中は、OS 側の IME 操作と競合する編集キーを無視
                    if !self.ime_preedit.is_empty()
                        && matches!(
                            key,
                            Key::Backspace
                                | Key::Enter
                                | Key::Escape
                                | Key::Space
                                | Key::ArrowLeft
                                | Key::ArrowRight
                                | Key::ArrowUp
                                | Key::ArrowDown
                                | Key::Tab
                                | Key::Delete
                                | Key::Home
                                | Key::End
                                | Key::PageUp
                                | Key::PageDown
                                | Key::F6
                                | Key::F7
                                | Key::F8
                                | Key::F9
                                | Key::F10
                        )
                    {
                        continue;
                    }

                    // Ctrl+, (Preferences 設定ダイアログの表示トグル; Insertモードでは Zen-Coding 展開を優先)
                    if modifiers.ctrl
                        && !modifiers.shift
                        && !modifiers.alt
                        && *key == Key::Comma
                        && (self.settings_dialog.is_open
                            || (!is_modal_active && self.core.mode() != ViMode::Insert))
                    {
                        if self.settings_dialog.is_open {
                            self.settings_dialog.close();
                        } else {
                            self.core.sync_runtime_to_config();
                            self.settings_dialog.open(&self.core.config);
                        }
                        continue;
                    }

                    // Ctrl+Shift+S (名前を付けて保存ダイアログを開く; モーダル中は遮断)
                    if modifiers.ctrl
                        && modifiers.shift
                        && !modifiers.alt
                        && *key == Key::S
                        && !is_modal_active
                    {
                        self.open_save_as_dialog();
                        continue;
                    }

                    // Ctrl+Shift+F (Grep 検索タブを開く; モーダル中は遮断)
                    if modifiers.ctrl
                        && modifiers.shift
                        && !modifiers.alt
                        && *key == Key::F
                        && !is_modal_active
                    {
                        self.open_grep_search();
                        continue;
                    }

                    // F11 (Zen モードの切り替え; モーダル中は遮断)
                    if !modifiers.ctrl
                        && !modifiers.shift
                        && !modifiers.alt
                        && *key == Key::F11
                        && !is_modal_active
                    {
                        self.toggle_zen_mode();
                        continue;
                    }

                    // Ctrl+E (サイドバー・ファイルエクスプローラーの表示トグル; モーダル中は遮断)
                    if modifiers.ctrl
                        && !modifiers.shift
                        && !modifiers.alt
                        && *key == Key::E
                        && !is_modal_active
                    {
                        self.sidebar_open = !self.sidebar_open;
                        continue;
                    }

                    // 同一フレームに Event::Cut があるビジュアル選択切り取りでは Ctrl+X の二重発火を防止
                    if modifiers.ctrl
                        && !modifiers.shift
                        && !modifiers.alt
                        && *key == Key::X
                        && has_visual_cut
                    {
                        continue;
                    }

                    // GUI 版では Ctrl+C でアプリを終了させず、選択テキストのコピーのみを実行する
                    // （同一フレームに Event::Copy がある場合は二重発火を防止）
                    if modifiers.ctrl && !modifiers.shift && !modifiers.alt && *key == Key::C {
                        if !is_modal_active && !has_copy_event {
                            self.copy_selection_to_clipboard();
                        }
                        continue;
                    }

                    // 同一フレームに Event::Paste がある貼り付けモードでは、Ctrl+V の二重貼り付けを防止
                    if modifiers.ctrl
                        && !modifiers.shift
                        && !modifiers.alt
                        && *key == Key::V
                        && has_paste_event
                    {
                        let is_windows_preset = self
                            .core
                            .config
                            .keymap
                            .preset
                            .eq_ignore_ascii_case("windows");
                        let is_vi_nav_mode = matches!(
                            self.core.mode(),
                            ViMode::Normal
                                | ViMode::Visual
                                | ViMode::VisualLine
                                | ViMode::VisualBlock
                        ) && !self.core.is_migemo_search;
                        if is_windows_preset || !is_vi_nav_mode {
                            continue;
                        }
                    }

                    if let Some(app_key) = egui_key_to_app_key(*key, *modifiers) {
                        if is_modal_active {
                            if !self.is_any_modal_open() {
                                continue;
                            }
                            if app_key.code == KeyCode::Esc {
                                if self.core.show_filer && self.core.filer_confirm_delete {
                                    self.core.filer_confirm_delete = false;
                                    self.core.status_message =
                                        Some("削除をキャンセルしました".to_string());
                                } else if !(is_text_widget_modal
                                    && (!self.ime_preedit.is_empty()
                                        || ime_was_active_at_frame_start))
                                {
                                    self.close_all_modals();
                                }
                            } else if !is_text_widget_modal
                                && (matches!(
                                    app_key.code,
                                    KeyCode::Enter
                                        | KeyCode::Up
                                        | KeyCode::Down
                                        | KeyCode::Left
                                        | KeyCode::Right
                                        | KeyCode::Backspace
                                        | KeyCode::Delete
                                        | KeyCode::PageUp
                                        | KeyCode::PageDown
                                        | KeyCode::Home
                                        | KeyCode::End
                                        | KeyCode::Tab
                                        | KeyCode::F(1)
                                        | KeyCode::F(6)
                                        | KeyCode::F(7)
                                        | KeyCode::Char('q')
                                ) || (app_key.modifiers.contains(KeyModifiers::CONTROL)
                                    && matches!(
                                        app_key.code,
                                        KeyCode::Char('f' | 'b' | 'd' | 'u')
                                    )))
                            {
                                self.core.handle_key(app_key);
                            }
                        } else {
                            self.dispatch_key_with_particles(app_key);
                        }
                    }
                }

                // 5. マウスホイールによるスクロール
                Event::MouseWheel { delta, .. } if handle_wheel => {
                    // モーダルウィンドウ（ヘルプ・設定・プレビュー・履歴・ファイラー等）表示中、
                    // またはツールウィンドウ表示中はエディタ本文へのホイールスクロール突き抜けを完全に遮断
                    if is_modal_active
                        || self.core.lsp_hover_text.is_some()
                        || self.core.lsp_show_diagnostics_panel
                    {
                        continue;
                    }

                    let view_height = ((self
                        .core
                        .window_rects
                        .iter()
                        .find(|(idx, _)| *idx == self.core.active_window)
                        .map(|(_, r)| r.height)
                        .unwrap_or(24) as f32
                        - 12.0)
                        / self.line_height)
                        .floor()
                        .max(1.0) as usize;

                    self.apply_editor_mouse_wheel(delta.y, self.core.active_window, view_height);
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

/// [`egui::Key`] と [`egui::Modifiers`] を `vivivi-app` 共通の [`AppKeyEvent`] へ変換します。
///
/// 通常の印字可能文字（Ctrl/Alt なし）は `egui::Event::Text` 側で正確に処理されるため、
/// ここでは特殊制御キー（`Esc`, `Enter`, `Backspace`, `Tab`, 矢印キー, ファンクションキー等）および
/// `Ctrl` / `Alt` 修飾付きのショートカットキーのみを変換します。
///
/// # Examples
/// ```
/// use egui::{Key, Modifiers};
/// use vivivi_app::{KeyCode, KeyModifiers};
/// use vivivi_gui::egui_key_to_app_key;
///
/// // Escape などの特殊キーは常に変換される
/// let esc = egui_key_to_app_key(Key::Escape, Modifiers::NONE).unwrap();
/// assert_eq!(esc.code, KeyCode::Esc);
///
/// // 修飾なしの文字キーは Event::Text 側で処理するため None を返す
/// assert!(egui_key_to_app_key(Key::A, Modifiers::NONE).is_none());
///
/// // Ctrl+W などのショートカットは変換される
/// let ctrl_w = egui_key_to_app_key(Key::W, Modifiers::CTRL).unwrap();
/// assert_eq!(ctrl_w.code, KeyCode::Char('w'));
/// assert!(ctrl_w.modifiers.contains(KeyModifiers::CONTROL));
/// ```
pub fn egui_key_to_app_key(key: Key, modifiers: Modifiers) -> Option<AppKeyEvent> {
    let mut mods = KeyModifiers::NONE;
    if modifiers.shift {
        mods |= KeyModifiers::SHIFT;
    }
    if modifiers.ctrl || modifiers.command || modifiers.mac_cmd {
        mods |= KeyModifiers::CONTROL;
    }
    if modifiers.alt {
        mods |= KeyModifiers::ALT;
    }

    // 1. 特殊キー・ナビゲーションキー・ファンクションキーは常に Event::Key から変換
    let special_code = match key {
        Key::Escape => Some(KeyCode::Esc),
        Key::Enter => Some(KeyCode::Enter),
        Key::Backspace => Some(KeyCode::Backspace),
        Key::Delete => Some(KeyCode::Delete),
        Key::Tab => Some(KeyCode::Tab),
        Key::Insert => Some(KeyCode::Insert),
        Key::Home => Some(KeyCode::Home),
        Key::End => Some(KeyCode::End),
        Key::PageUp => Some(KeyCode::PageUp),
        Key::PageDown => Some(KeyCode::PageDown),
        Key::ArrowLeft => Some(KeyCode::Left),
        Key::ArrowRight => Some(KeyCode::Right),
        Key::ArrowUp => Some(KeyCode::Up),
        Key::ArrowDown => Some(KeyCode::Down),
        Key::F1 => Some(KeyCode::F(1)),
        Key::F2 => Some(KeyCode::F(2)),
        Key::F3 => Some(KeyCode::F(3)),
        Key::F4 => Some(KeyCode::F(4)),
        Key::F5 => Some(KeyCode::F(5)),
        Key::F6 => Some(KeyCode::F(6)),
        Key::F7 => Some(KeyCode::F(7)),
        Key::F8 => Some(KeyCode::F(8)),
        Key::F9 => Some(KeyCode::F(9)),
        Key::F10 => Some(KeyCode::F(10)),
        Key::F11 => Some(KeyCode::F(11)),
        Key::F12 => Some(KeyCode::F(12)),
        _ => None,
    };

    if let Some(code) = special_code {
        return Some(AppKeyEvent::new(code, mods));
    }

    // 2. 特殊 Vim ショートカット: Ctrl+[ は Escape として最優先マッピング
    if mods.contains(KeyModifiers::CONTROL) && key == Key::OpenBracket {
        return Some(AppKeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    }

    // 3. Ctrl または Alt が押されている場合のみ、文字キーをショートカットとして変換
    if !mods.contains(KeyModifiers::CONTROL) && !mods.contains(KeyModifiers::ALT) {
        return None;
    }

    let ch = match key {
        Key::A => 'a',
        Key::B => 'b',
        Key::C => 'c',
        Key::D => 'd',
        Key::E => 'e',
        Key::F => 'f',
        Key::G => 'g',
        Key::H => 'h',
        Key::I => 'i',
        Key::J => 'j',
        Key::K => 'k',
        Key::L => 'l',
        Key::M => 'm',
        Key::N => 'n',
        Key::O => 'o',
        Key::P => 'p',
        Key::Q => 'q',
        Key::R => 'r',
        Key::S => 's',
        Key::T => 't',
        Key::U => 'u',
        Key::V => 'v',
        Key::W => 'w',
        Key::X => 'x',
        Key::Y => 'y',
        Key::Z => 'z',
        Key::Num0 => '0',
        Key::Num1 => '1',
        Key::Num2 => '2',
        Key::Num3 => '3',
        Key::Num4 => '4',
        Key::Num5 => '5',
        Key::Num6 => {
            if mods.contains(KeyModifiers::CONTROL) {
                '^'
            } else {
                '6'
            }
        }
        Key::Num7 => '7',
        Key::Num8 => '8',
        Key::Num9 => '9',
        Key::Space => ' ',
        Key::Semicolon => ';',
        Key::Comma => ',',
        Key::Period => '.',
        Key::Slash => '/',
        Key::Backslash => '\\',
        Key::Backtick => '`',
        Key::Quote => '\'',
        Key::Pipe => '|',
        Key::Questionmark => '?',
        Key::Exclamationmark => '!',
        Key::OpenBracket => '[',
        Key::CloseBracket => ']',
        Key::OpenCurlyBracket => '{',
        Key::CloseCurlyBracket => '}',
        Key::Minus => '-',
        Key::Equals => '=',
        Key::Plus => '+',
        Key::Colon => ':',
        _ => return None,
    };

    let final_ch = if mods.contains(KeyModifiers::SHIFT) {
        ch.to_ascii_uppercase()
    } else {
        ch
    };

    Some(AppKeyEvent::new(KeyCode::Char(final_ch), mods))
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
            &[
                Event::Text("i".to_string()),
                Event::Text("abc".to_string()),
            ],
            Modifiers::NONE,
        );
        assert_eq!(gui.core.mode(), ViMode::Normal);
        assert_eq!(gui.core.buffer.to_string(), "hello");

        // WindowFocused(false) のクリーンアップは行われること
        gui.process_egui_events(&[Event::WindowFocused(false)], Modifiers::NONE);
        assert!(gui.ime_preedit.is_empty());
    }
}
