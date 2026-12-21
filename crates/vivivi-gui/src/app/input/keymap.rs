//! `egui::Key` / `egui::Modifiers` から `vivivi-app` 共通キーイベントへの変換モジュール。

use egui::{Key, Modifiers};
use vivivi_app::{AppKeyEvent, KeyCode, KeyModifiers};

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
