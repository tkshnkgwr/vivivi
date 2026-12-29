//! `egui` 入力イベント種別ごとの個別ハンドラ（ダイアログ・Mermaid 拡大・IME・テキスト・ペースト・キー・ホイール）。

use eframe::egui;
use egui::{Event, ImeEvent, Key, Modifiers};
use vivivi_app::{AppKeyEvent, KeyCode, KeyModifiers};
use vivivi_vi::ViMode;

use super::super::ViviviGuiApp;
use super::egui_key_to_app_key;

/// 1 フレーム分の入力イベントディスパッチで使用する共有フラグ群。
pub(super) struct EventDispatchFlags {
    /// いずれかのモーダルダイアログ・パネルが開いているか
    pub(super) is_modal_active: bool,
    /// テキスト入力ウィジェットを持つモーダルがアクティブか
    pub(super) is_text_widget_modal: bool,
    /// フレーム開始時点で IME 未確定文字列が存在していたか
    pub(super) ime_was_active_at_frame_start: bool,
    /// 同一フレーム内で IME 確定イベントを処理済みか
    pub(super) ime_committed_this_frame: bool,
    /// 同一フレーム内に `Event::Copy` が含まれるか
    pub(super) has_copy_event: bool,
    /// 同一フレーム内に `Event::Paste` が含まれるか
    pub(super) has_paste_event: bool,
    /// ビジュアル選択中かつ同一フレーム内に `Event::Cut` が含まれるか
    pub(super) has_visual_cut: bool,
    /// 同一フレーム内に `Ctrl+V` キー押下イベントが含まれるか
    pub(super) has_ctrl_v_key: bool,
}

impl ViviviGuiApp {
    /// 設定ダイアログ・名前を付けて保存ダイアログ表示中のイベント処理を行います。
    pub(super) fn handle_dialog_events(&mut self, events: &[Event]) {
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
                    if self.settings_dialog.is_open {
                        // Esc キー（IME 変換中でない場合のみ）または Ctrl+, で設定ダイアログをキャンセルして閉じる
                        if (*key == Key::Escape && self.ime_preedit.is_empty())
                            || (modifiers.ctrl && *key == Key::Comma)
                        {
                            self.cancel_settings_dialog(None);
                        }
                    } else if self.save_as_dialog.open
                        && *key == Key::Escape
                        && self.ime_preedit.is_empty()
                    {
                        self.save_as_dialog.open = false;
                        self.save_as_dialog.error_message = None;
                    }
                }
                _ => {}
            }
        }
    }

    /// Mermaid 拡大・原寸表示モーダル表示中のイベント処理を行います。
    pub(super) fn handle_mermaid_viewer_events(&mut self, events: &[Event]) {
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
    }

    /// 日本語 IME イベント（有効化・未確定・確定・無効化）を処理します。
    pub(super) fn handle_ime_event(
        &mut self,
        ime_event: &ImeEvent,
        is_modal_active: bool,
        ime_committed_this_frame: &mut bool,
    ) {
        #[allow(deprecated)]
        match ime_event {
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
                *ime_committed_this_frame = true;
                if is_modal_active {
                    return;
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
        }
    }

    /// 確定テキスト入力イベント（通常キー打鍵）を処理します。
    pub(super) fn handle_text_event(
        &mut self,
        text: &str,
        current_modifiers: Modifiers,
        flags: &EventDispatchFlags,
    ) {
        // IME 確定直後の同一フレーム、IME 変換中、または Ctrl/Alt 押下時は Text イベントを無視
        let is_ctrl_or_alt =
            current_modifiers.ctrl || current_modifiers.alt || current_modifiers.command;
        if flags.ime_committed_this_frame || !self.ime_preedit.is_empty() || is_ctrl_or_alt {
            return;
        }

        // モーダル表示中はモーダル操作キーのみを転送し本文への入力をブロック
        if flags.is_modal_active {
            if !flags.is_text_widget_modal && self.is_any_modal_open() {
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
            return;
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
                self.dispatch_key_with_particles(AppKeyEvent::new(KeyCode::Char(ch), mods));
            }
        }
    }

    /// クリップボード貼り付け（`Event::Paste`）を処理します。
    pub(super) fn handle_paste_event(
        &mut self,
        text: &str,
        is_modal_active: bool,
        has_ctrl_v_key: bool,
    ) {
        if is_modal_active {
            return;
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

    /// GUI 固有のショートカットおよび二重発火抑止を判定し、消費した場合は `true` を返します。
    fn try_handle_gui_shortcut(
        &mut self,
        key: Key,
        modifiers: Modifiers,
        flags: &EventDispatchFlags,
    ) -> bool {
        let is_modal_active = flags.is_modal_active;

        // Ctrl+, (Preferences 設定ダイアログの表示トグル; Insertモードでは Zen-Coding 展開を優先)
        if modifiers.ctrl
            && !modifiers.shift
            && !modifiers.alt
            && key == Key::Comma
            && (self.settings_dialog.is_open
                || (!is_modal_active && self.core.mode() != ViMode::Insert))
        {
            if self.settings_dialog.is_open {
                self.settings_dialog.close();
            } else {
                self.core.sync_runtime_to_config();
                self.settings_dialog.open(&self.core.config);
            }
            return true;
        }

        // Ctrl+Shift+S (名前を付けて保存ダイアログを開く; モーダル中は遮断)
        if modifiers.ctrl && modifiers.shift && !modifiers.alt && key == Key::S && !is_modal_active
        {
            self.open_save_as_dialog();
            return true;
        }

        // Ctrl+Shift+F (Grep 検索タブを開く; モーダル中は遮断)
        if modifiers.ctrl && modifiers.shift && !modifiers.alt && key == Key::F && !is_modal_active
        {
            self.open_grep_search();
            return true;
        }

        // F11 (Zen モードの切り替え; モーダル中は遮断)
        if !modifiers.ctrl
            && !modifiers.shift
            && !modifiers.alt
            && key == Key::F11
            && !is_modal_active
        {
            self.toggle_zen_mode();
            return true;
        }

        // Ctrl+E (サイドバー・ファイルエクスプローラーの表示トグル; モーダル中は遮断)
        if modifiers.ctrl && !modifiers.shift && !modifiers.alt && key == Key::E && !is_modal_active
        {
            self.sidebar_open = !self.sidebar_open;
            return true;
        }

        // 同一フレームに Event::Cut があるビジュアル選択切り取りでは Ctrl+X の二重発火を防止
        if modifiers.ctrl
            && !modifiers.shift
            && !modifiers.alt
            && key == Key::X
            && flags.has_visual_cut
        {
            return true;
        }

        // GUI 版では Ctrl+C でアプリを終了させず、選択テキストのコピーのみを実行する
        // （同一フレームに Event::Copy がある場合は二重発火を防止）
        if modifiers.ctrl && !modifiers.shift && !modifiers.alt && key == Key::C {
            if !is_modal_active && !flags.has_copy_event {
                self.copy_selection_to_clipboard();
            }
            return true;
        }

        // 同一フレームに Event::Paste がある貼り付けモードでは、Ctrl+V の二重貼り付けを防止
        if modifiers.ctrl
            && !modifiers.shift
            && !modifiers.alt
            && key == Key::V
            && flags.has_paste_event
        {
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
            if is_windows_preset || !is_vi_nav_mode {
                return true;
            }
        }

        false
    }

    /// モーダル表示中の物理・論理キーイベントを安全に転送します。
    fn dispatch_modal_key(&mut self, app_key: AppKeyEvent, flags: &EventDispatchFlags) {
        if !self.is_any_modal_open() {
            return;
        }
        if app_key.code == KeyCode::Esc {
            if self.core.show_filer && self.core.filer_confirm_delete {
                self.core.filer_confirm_delete = false;
                self.core.status_message = Some(
                    self.tr("削除をキャンセルしました", "Delete cancelled")
                        .to_string(),
                );
            } else if !(flags.is_text_widget_modal
                && (!self.ime_preedit.is_empty() || flags.ime_was_active_at_frame_start))
            {
                self.close_all_modals();
            }
        } else if !flags.is_text_widget_modal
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
                && matches!(app_key.code, KeyCode::Char('f' | 'b' | 'd' | 'u'))))
        {
            self.core.handle_key(app_key);
        }
    }

    /// 物理・論理キー押下イベント（特殊キーおよび Ctrl/Alt ショートカット）を処理します。
    pub(super) fn handle_key_event(
        &mut self,
        key: Key,
        modifiers: Modifiers,
        flags: &EventDispatchFlags,
    ) {
        // 同一フレーム内で IME 確定直後の Enter による誤改行を防止
        if flags.ime_committed_this_frame && key == Key::Enter {
            return;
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
            return;
        }

        if self.try_handle_gui_shortcut(key, modifiers, flags) {
            return;
        }

        if let Some(app_key) = egui_key_to_app_key(key, modifiers) {
            if flags.is_modal_active {
                self.dispatch_modal_key(app_key, flags);
            } else {
                self.dispatch_key_with_particles(app_key);
            }
        }
    }

    /// マウスホイールによるアクティブウィンドウ垂直スクロールを処理します。
    pub(super) fn handle_mouse_wheel_event(&mut self, delta_y: f32, is_modal_active: bool) {
        // モーダルウィンドウ（ヘルプ・設定・プレビュー・履歴・ファイラー等）表示中、
        // またはツールウィンドウ表示中はエディタ本文へのホイールスクロール突き抜けを完全に遮断
        if is_modal_active
            || self.core.lsp_hover_text.is_some()
            || self.core.lsp_show_diagnostics_panel
        {
            return;
        }

        let active_rect = self
            .core
            .window_rects
            .iter()
            .find(|(idx, _)| *idx == self.core.active_window)
            .map(|(_, r)| *r);
        let line_h = if self.line_height.is_finite() {
            self.line_height.max(1.0)
        } else {
            18.0
        };
        let char_w = if self.last_char_width.is_finite() && self.last_char_width > 0.0 {
            self.last_char_width
        } else {
            (self.font_size * 0.6).max(1.0)
        };
        let gutter_cols = if self.core.show_line_numbers {
            6.5
        } else {
            2.0
        };
        let view_height = ((active_rect.map(|r| r.height).unwrap_or(24) as f32 - 12.0) / line_h)
            .floor()
            .max(1.0) as usize;
        let view_width =
            ((active_rect.map(|r| r.width).unwrap_or(800) as f32 - gutter_cols * char_w - 12.0)
                / char_w)
                .floor()
                .max(1.0) as usize;

        self.apply_editor_mouse_wheel(delta_y, self.core.active_window, view_height, view_width);
    }
}
