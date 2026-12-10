//! `vivivi-gui` クレートの公開API統合テスト（基本編集・IME・パーティクル・マウス操作）。
//!
//! 共通 `App` コアとのイベント連携、日本語 IME（Preedit / Commit）、
//! キー変換、落下パーティクル、ドラッグ＆ドロップ、マウス選択・クリップボード操作を検証します。

use egui::{Event, ImeEvent, Key, Modifiers, Pos2};
use vivivi_app::{App, KeyCode, KeyModifiers};
use vivivi_core::{CharEncoding, NewlineType};
use vivivi_gui::{
    ParticleManager, ViviviGuiApp, colors, egui_key_to_app_key, extract_deleted_line_segment,
};
use vivivi_vi::ViMode;

/// シナリオ 1: Vi モード遷移と ASCII 文字入力 (`i` -> テキスト入力 -> `Esc`) の統合検証。
#[test]
fn test_gui_100g() {
    let lines = (1..=200)
        .map(|i| format!("line {}", i))
        .collect::<Vec<_>>()
        .join("\n");
    let core = App::new(&lines, None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(core);

    gui.process_egui_events(
        &[
            Event::Key {
                key: Key::Num1,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            },
            Event::Text("1".to_string()),
        ],
        Modifiers::NONE,
    );

    gui.process_egui_events(
        &[
            Event::Key {
                key: Key::Num0,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            },
            Event::Text("0".to_string()),
        ],
        Modifiers::NONE,
    );

    gui.process_egui_events(
        &[
            Event::Key {
                key: Key::Num0,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            },
            Event::Text("0".to_string()),
        ],
        Modifiers::NONE,
    );

    gui.process_egui_events(
        &[
            Event::Key {
                key: Key::G,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::SHIFT,
            },
            Event::Text("G".to_string()),
        ],
        Modifiers::SHIFT,
    );

    println!("GUI CURSOR LINE: {}", gui.core.cursor_pos().line);
    assert_eq!(gui.core.cursor_pos().line, 99);
}
#[test]
fn test_public_gui_vi_mode_and_text_input_scenario() {
    let core = App::new("hello\nworld", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(core);

    assert_eq!(gui.core.mode(), ViMode::Normal);

    // Normal モードで 'i' を入力 -> Insert モードへ遷移
    gui.process_egui_events(&[Event::Text("i".to_string())], Modifiers::NONE);
    assert_eq!(gui.core.mode(), ViMode::Insert);

    // Insert モードで文字列 "rust " を入力
    gui.process_egui_events(&[Event::Text("rust ".to_string())], Modifiers::NONE);
    assert_eq!(gui.core.buffer.get_line(0).unwrap(), "rust hello");

    // Escape キーで Normal モードへ戻る
    gui.process_egui_events(
        &[Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
        Modifiers::NONE,
    );
    assert_eq!(gui.core.mode(), ViMode::Normal);
}

/// シナリオ 2: 日本語 IME の Preedit（未確定変換中）の保持、変換中の Backspace 保護、および Commit 確定入力。
#[test]
fn test_public_gui_japanese_ime_preedit_and_commit_scenario() {
    let core = App::new("", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(core);

    // Insert モードへ入る
    gui.process_egui_events(&[Event::Text("i".to_string())], Modifiers::NONE);
    assert_eq!(gui.core.mode(), ViMode::Insert);

    // 1. IME Preedit ("にほんご") の受信 -> バッファにはまだ書き込まれず ime_preedit に保持される
    gui.process_egui_events(
        &[Event::Ime(ImeEvent::Preedit {
            text: "にほんご".to_string(),
            active_range_chars: None,
        })],
        Modifiers::NONE,
    );
    assert_eq!(gui.ime_preedit, "にほんご");
    assert_eq!(gui.core.buffer.get_line(0).unwrap(), "");

    // 2. IME 変換中（preedit 非空）の Backspace キーは OS 側の変換編集用として無視され、バッファを破壊しない
    gui.process_egui_events(
        &[Event::Key {
            key: Key::Backspace,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
        Modifiers::NONE,
    );
    assert_eq!(gui.ime_preedit, "にほんご");

    // 3. IME Commit ("日本語") の受信 -> preedit がクリアされ、確定文字列がバッファへ挿入される
    gui.process_egui_events(
        &[Event::Ime(ImeEvent::Commit("日本語".to_string()))],
        Modifiers::NONE,
    );
    assert!(gui.ime_preedit.is_empty());
    assert_eq!(gui.core.buffer.get_line(0).unwrap(), "日本語");
}

/// シナリオ 3: egui 標準の TextEdit を使わず、共通パーサーへ直接流し込む Ex コマンドライン (`:3`, `:sp`, `:vsp`, `:undo`, `:redo`) の検証。
#[test]
fn test_public_gui_ex_command_line_and_window_split_scenario() {
    let core = App::new(
        "line1\nline2\nline3\nline4",
        None,
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    let mut gui = ViviviGuiApp::from_core(core);

    // ':' で CommandLine モードへ遷移
    gui.process_egui_events(&[Event::Text(":".to_string())], Modifiers::NONE);
    assert_eq!(gui.core.mode(), ViMode::CommandLine);

    // '3' と Enter で 3行目（0-indexed: 2）へジャンプ
    gui.process_egui_events(
        &[
            Event::Text("3".to_string()),
            Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            },
        ],
        Modifiers::NONE,
    );
    assert_eq!(gui.core.mode(), ViMode::Normal);
    assert_eq!(gui.core.cursor_pos().line, 2);

    // ':vsp' で垂直分割を実行
    gui.core.execute_ex("vsp");
    assert_eq!(gui.core.windows.len(), 2);

    // 1文字削除 ('x') 後に ':undo' と ':redo' が動作することを検証
    gui.process_egui_events(&[Event::Text("x".to_string())], Modifiers::NONE);
    assert_eq!(gui.core.buffer.get_line(2).unwrap(), "ine3");

    gui.core.execute_ex("undo");
    assert_eq!(gui.core.buffer.get_line(2).unwrap(), "line3");

    gui.core.execute_ex("redo");
    assert_eq!(gui.core.buffer.get_line(2).unwrap(), "ine3");
}

/// シナリオ 4: 文字削除 (`x`, `dd`) 時の落下パーティクル生成と 0.5秒経過後の省電力リアクティブ待機復帰。
#[test]
fn test_public_gui_particle_spawn_and_power_saving_lifecycle() {
    let core = App::new("Rust\nEditor", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(core);

    // 初期状態ではパーティクルは空（0% CPU リアクティブ待機）
    assert!(!gui.particles.is_active());
    assert_eq!(gui.particles.len(), 0);

    // Normal モードで 'x' を押して先頭文字 'R' を削除 -> パーティクルがスポーンする
    gui.process_egui_events(&[Event::Text("x".to_string())], Modifiers::NONE);
    assert_eq!(gui.core.buffer.get_line(0).unwrap(), "ust");
    assert!(gui.particles.is_active());
    assert_eq!(gui.particles.len(), 1);

    // 0.25秒経過時点ではまだ生存しており再描画対象（update は 1ステップ最大 0.05秒クランプのため分割更新）
    for _ in 0..5 {
        gui.particles.update(0.05);
    }
    assert!(gui.particles.is_active());

    // さらに 0.30秒経過（合計 0.55秒 > 0.5秒）で全パーティクルが消滅し、省電力待機へ戻る
    for _ in 0..6 {
        gui.particles.update(0.05);
    }
    assert!(!gui.particles.is_active());
    assert_eq!(gui.particles.len(), 0);
}

/// シナリオ 5: キー変換関数 (`egui_key_to_app_key`) および差分抽出 (`extract_deleted_line_segment`) の公開API仕様検証。
#[test]
fn test_public_key_conversion_and_diff_extraction_api() {
    // 修飾なしの通常文字は Event::Text で処理されるため None
    assert!(egui_key_to_app_key(Key::H, Modifiers::NONE).is_none());

    // Ctrl+R (Redo) は変換される
    let ctrl_r = egui_key_to_app_key(Key::R, Modifiers::CTRL).expect("Ctrl+R should map");
    assert_eq!(ctrl_r.code, KeyCode::Char('r'));
    assert!(ctrl_r.modifiers.contains(KeyModifiers::CONTROL));

    // Shift+Ctrl+W は大文字 'W' として変換される
    let ctrl_shift_w = egui_key_to_app_key(
        Key::W,
        Modifiers {
            ctrl: true,
            shift: true,
            ..Modifiers::NONE
        },
    )
    .expect("Ctrl+Shift+W should map");
    assert_eq!(ctrl_shift_w.code, KeyCode::Char('W'));

    // 行内差分抽出の公開API検証
    let (col, deleted) =
        extract_deleted_line_segment("hello world", "hello ").expect("diff should be found");
    assert_eq!(col, 6);
    assert_eq!(deleted, vec!['w', 'o', 'r', 'l', 'd']);

    // ParticleManager の直接操作とクリア
    let mut pm = ParticleManager::new();
    for ch in ['A', 'B', 'C'] {
        pm.spawn_char(ch, Pos2::new(10.0, 20.0), colors::ACCENT_RED);
    }
    assert_eq!(pm.len(), 3);
    pm.clear();
    assert!(pm.is_empty());
}

/// シナリオ 7: OS からのドラッグ＆ドロップファイル処理の検証
#[test]
fn test_public_gui_drag_and_drop_scenario() {
    let temp_dir = std::env::temp_dir();
    let file1 = temp_dir.join("vivivi_dnd_test1.txt");
    let file2 = temp_dir.join("vivivi_dnd_test2.txt");

    std::fs::write(&file1, "Hello from D&D 1").unwrap();
    std::fs::write(&file2, "Hello from D&D 2").unwrap();

    // 1. 新規無名空バッファの場合: 最初のファイルは既存タブを置き換えて開く
    let core = App::new("", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(core);

    #[derive(Debug)]
    struct MockDroppedFile(std::path::PathBuf);
    impl egui::DroppedFile for MockDroppedFile {
        fn path(&self) -> &std::path::Path {
            &self.0
        }
        fn bytes(&self) -> Result<Vec<u8>, String> {
            std::fs::read(&self.0).map_err(|e| e.to_string())
        }
    }

    let dropped1: egui::DroppedFileHandle = std::sync::Arc::new(MockDroppedFile(file1.clone()));

    gui.handle_drag_and_drop_files(&[dropped1]);
    assert_eq!(gui.core.tabs.len(), 1);
    assert_eq!(gui.core.file_path, Some(file1.clone()));
    assert_eq!(gui.core.buffer.to_string(), "Hello from D&D 1");

    // 2. 既にファイルを開いている状態でさらにドロップ: 新規タブとして開く
    let dropped2: egui::DroppedFileHandle = std::sync::Arc::new(MockDroppedFile(file2.clone()));

    gui.handle_drag_and_drop_files(&[dropped2]);
    assert_eq!(gui.core.tabs.len(), 2);
    assert_eq!(gui.core.file_path, Some(file2.clone()));
    assert_eq!(gui.core.buffer.to_string(), "Hello from D&D 2");

    // クリーンアップ
    let _ = std::fs::remove_file(file1);
    let _ = std::fs::remove_file(file2);
}

/// シナリオ 12: フラットデザイン化（Line Height 1.3〜1.5、角丸 2.0px、Iビームカーソル）の検証
#[test]
fn test_public_gui_flat_design_and_ibeam_cursor() {
    let core = App::new("test content", None, CharEncoding::Utf8, NewlineType::Lf);
    let gui = ViviviGuiApp::from_core(core);

    // Line Height が 1.3〜1.5倍の範囲（21.0 / 15.0 = 1.4）
    let ratio = gui.line_height / gui.font_size;
    assert!(
        (1.3..=1.5).contains(&ratio),
        "Line Height はフォントサイズの 1.3〜1.5倍 (現在: {ratio})"
    );

    let ctx = egui::Context::default();
    vivivi_gui::theme::setup_visuals(&ctx);

    // Visuals の角丸が 2.0px に統一されていることの検証
    let corner = ctx.global_style().visuals.widgets.inactive.corner_radius;
    assert_eq!(corner.nw, 2);
    assert_eq!(corner.ne, 2);
    assert_eq!(corner.sw, 2);
    assert_eq!(corner.se, 2);
}

/// シナリオ 16: GUI ワードラップ (`:set wrap`) 有効時、長い行が折り返されカーソル矩形の Y 座標が下段へ移動すること。
#[test]
fn test_gui_word_wrap_wraps_long_line_and_cursor_position() {
    let long_line = "a".repeat(220);
    let core = App::new(&long_line, None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(core);
    gui.sidebar_open = false;
    gui.minimap_open = false;
    gui.core.cursor.pos.line = 0;
    gui.core.cursor.pos.col = 200;

    let ctx = egui::Context::default();
    let make_input = || egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            Pos2::ZERO,
            egui::vec2(640.0, 480.0),
        )),
        ..Default::default()
    };

    // 1. wrap OFF のときは同一論理行の 1 行目 (origin.y) にカーソルが留まる
    gui.core.wrap = false;
    let _ = {
        let mut __out = ctx.run_ui(make_input(), |ui| {
            gui.render_central_panel(ui);
        });
        __out.textures_delta.clear();
        __out
    };
    let nowrap_cursor = gui
        .last_cursor_rect
        .expect("nowrap 時もカーソル矩形が計算されること");
    assert!(
        (nowrap_cursor.top() - gui.last_active_text_origin.y).abs() < 1.0,
        "nowrap 時は 1 行目の Y に描画されるべき: top={}, origin_y={}",
        nowrap_cursor.top(),
        gui.last_active_text_origin.y
    );

    // 2. `:set wrap` で有効化すると折り返されてカーソルが 2 行目以降 (origin.y + line_height 以上) へ移る
    gui.core.execute_ex("set wrap");
    assert!(gui.core.wrap);
    let _ = {
        let mut __out = ctx.run_ui(make_input(), |ui| {
            gui.render_central_panel(ui);
        });
        __out.textures_delta.clear();
        __out
    };
    let wrap_cursor = gui
        .last_cursor_rect
        .expect("wrap 時もカーソル矩形が計算されること");
    assert!(
        wrap_cursor.top() >= gui.last_active_text_origin.y + gui.line_height,
        "wrap 有効時の長い行の後半カーソルは下段に折り返されるべき: top={}, origin_y={}, line_height={}",
        wrap_cursor.top(),
        gui.last_active_text_origin.y,
        gui.line_height
    );
}

/// シナリオ 21: カーソル形状（Auto/Block/Beam/Underline）と角丸設定の描画反映検証
#[test]
fn test_gui_cursor_shape_and_corner_radius_customization() {
    let core = App::new("abcdef", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(core);
    gui.sidebar_open = false;
    gui.minimap_open = false;

    assert_eq!(
        gui.core.config.appearance.gui.cursor_shape,
        vivivi_app::CursorShape::Auto
    );
    assert_eq!(gui.core.config.appearance.gui.cursor_corner_radius, 0.0);

    let ctx = egui::Context::default();
    let render_once = |gui: &mut ViviviGuiApp| {
        let _ = {
            let mut __out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        Pos2::ZERO,
                        egui::vec2(640.0, 480.0),
                    )),
                    ..Default::default()
                },
                |ui| gui.render_central_panel(ui),
            );
            __out.textures_delta.clear();
            __out
        };
    };

    // Normal モードでも Beam を選択すれば縦線幅 (2.0px) になる
    gui.core.execute_ex("set cursor_shape=beam");
    render_once(&mut gui);
    let beam_rect = gui
        .last_cursor_rect
        .expect("Beam カーソル矩形が描画されること");
    assert!((beam_rect.width() - 2.0).abs() < 0.1);

    // Block を選択すれば文字幅以上のブロック矩形になる
    gui.core.execute_ex("set cursor_shape=block");
    gui.core.execute_ex("set cursor_radius=2.0");
    render_once(&mut gui);
    let block_rect = gui
        .last_cursor_rect
        .expect("Block カーソル矩形が描画されること");
    assert!(block_rect.width() >= gui.last_char_width - 0.5);

    // Underline も正常に描画される
    gui.core.execute_ex("set cursor_shape=underline");
    render_once(&mut gui);
    assert!(gui.last_cursor_rect.is_some());
}

/// シナリオ 22: マウス左ドラッグによる範囲選択（Visual 移行）・単一クリック解除・Shift+クリック選択の検証
#[test]
fn test_gui_mouse_drag_and_shift_click_selection() {
    let core = App::new(
        "hello world\nsecond line",
        None,
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    let mut gui = ViviviGuiApp::from_core(core);
    gui.sidebar_open = false;
    gui.minimap_open = false;

    let ctx = egui::Context::default();
    let run_events = |gui: &mut ViviviGuiApp, mut events: Vec<Event>, modifiers: Modifiers| {
        events.insert(0, Event::ModifiersChanged(modifiers));
        let _ = {
            let mut __out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        Pos2::ZERO,
                        egui::vec2(640.0, 480.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| gui.render_central_panel(ui),
            );
            __out.textures_delta.clear();
            __out
        };
    };

    // 初回描画でテキスト原点座標と文字幅を確定
    run_events(&mut gui, vec![], Modifiers::NONE);
    let origin = gui.last_active_text_origin;
    let cw = gui.last_char_width;

    // 1. 0行目1列目で左押下 -> 5列目までドラッグ
    let start_pos = Pos2::new(origin.x + cw * 1.5, origin.y + 4.0);
    let drag_pos = Pos2::new(origin.x + cw * 5.5, origin.y + 4.0);
    run_events(
        &mut gui,
        vec![
            Event::PointerMoved(start_pos),
            Event::PointerButton {
                pos: start_pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
        Modifiers::NONE,
    );
    run_events(
        &mut gui,
        vec![Event::PointerMoved(drag_pos)],
        Modifiers::NONE,
    );

    assert_eq!(gui.core.mode(), ViMode::Visual);
    assert_eq!(
        gui.core.cursor.anchor,
        Some(vivivi_core::CursorPosition::new(0, 1))
    );
    assert_eq!(
        gui.core.cursor_pos(),
        vivivi_core::CursorPosition::new(0, 5)
    );

    // ボタンを離したあと別位置を単一クリックすると選択が解除される
    run_events(
        &mut gui,
        vec![Event::PointerButton {
            pos: drag_pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
        Modifiers::NONE,
    );
    let click_pos = Pos2::new(origin.x + cw * 2.5, origin.y + 4.0);
    run_events(
        &mut gui,
        vec![
            Event::PointerMoved(click_pos),
            Event::PointerButton {
                pos: click_pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
        Modifiers::NONE,
    );
    run_events(
        &mut gui,
        vec![Event::PointerButton {
            pos: click_pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
        Modifiers::NONE,
    );
    assert_eq!(gui.core.mode(), ViMode::Normal);
    assert_eq!(gui.core.cursor.anchor, None);
    assert_eq!(
        gui.core.cursor_pos(),
        vivivi_core::CursorPosition::new(0, 2)
    );

    // 2. Shift+クリックで現在位置 (0, 2) から (0, 7) まで範囲選択
    let shift_pos = Pos2::new(origin.x + cw * 7.5, origin.y + 4.0);
    run_events(
        &mut gui,
        vec![
            Event::PointerMoved(shift_pos),
            Event::PointerButton {
                pos: shift_pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::SHIFT,
            },
        ],
        Modifiers::SHIFT,
    );
    assert_eq!(gui.core.mode(), ViMode::Visual);
    assert_eq!(
        gui.core.cursor.anchor,
        Some(vivivi_core::CursorPosition::new(0, 2))
    );
    assert_eq!(
        gui.core.cursor_pos(),
        vivivi_core::CursorPosition::new(0, 7)
    );
}

/// シナリオ 23: `Event::Copy` / `Event::Cut` / `Ctrl+C` の安全なコピー・切り取りと非終了検証
#[test]
fn test_gui_copy_cut_events_and_ctrl_c_safety() {
    let core = App::new(
        "hello world\nsecond line",
        None,
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    let mut gui = ViviviGuiApp::from_core(core);
    gui.core
        .vi
        .set_clipboard_provider(vivivi_app::tui::clipboard::MockClipboard::new_shared());

    // 1. 未選択状態で Ctrl+C を押してもアプリが終了しないこと
    gui.process_egui_events(
        &[Event::Key {
            key: Key::C,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::CTRL,
        }],
        Modifiers::CTRL,
    );
    assert!(!gui.core.should_quit);

    // 2. Visual 選択中に Event::Copy でクリップボードへコピーされ選択解除されること
    gui.core.vi.set_mode(ViMode::Visual);
    gui.core.cursor.anchor = Some(vivivi_core::CursorPosition::new(0, 0));
    gui.core.cursor.pos = vivivi_core::CursorPosition::new(0, 4);
    gui.process_egui_events(&[Event::Copy], Modifiers::CTRL);
    assert_eq!(gui.core.mode(), ViMode::Normal);
    assert_eq!(gui.core.cursor.anchor, None);
    assert_eq!(gui.core.get_clipboard_text().as_deref(), Some("hello"));

    // 3. Visual 選択中に Event::Cut でクリップボードへコピー＋削除されること
    gui.core.vi.set_mode(ViMode::Visual);
    gui.core.cursor.anchor = Some(vivivi_core::CursorPosition::new(0, 0));
    gui.core.cursor.pos = vivivi_core::CursorPosition::new(0, 5);
    gui.process_egui_events(&[Event::Cut], Modifiers::CTRL);
    assert_eq!(gui.core.mode(), ViMode::Normal);
    assert_eq!(gui.core.get_clipboard_text().as_deref(), Some("hello "));
    assert_eq!(gui.core.buffer.get_line(0).as_deref(), Some("world"));
}

/// シナリオ 24: ダブルクリックによる単語選択とトリプルクリックによる行選択の検証
#[test]
fn test_gui_double_and_triple_click_selection() {
    let core = App::new(
        "hello world\nsecond line",
        None,
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    let mut gui = ViviviGuiApp::from_core(core);
    gui.sidebar_open = false;
    gui.minimap_open = false;

    let ctx = egui::Context::default();
    let run_events = |gui: &mut ViviviGuiApp, events: Vec<Event>, time: f64| {
        let _ = {
            let mut __out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        Pos2::ZERO,
                        egui::vec2(640.0, 480.0),
                    )),
                    time: Some(time),
                    events,
                    ..Default::default()
                },
                |ui| gui.render_central_panel(ui),
            );
            __out.textures_delta.clear();
            __out
        };
    };

    run_events(&mut gui, vec![], 0.0);
    let origin = gui.last_active_text_origin;
    let cw = gui.last_char_width;
    let click_pos = Pos2::new(origin.x + cw * 7.5, origin.y + 4.0); // "world" 上

    let mut t = 1.0;
    let click = |gui: &mut ViviviGuiApp, t_val: f64| {
        run_events(
            gui,
            vec![
                Event::PointerMoved(click_pos),
                Event::PointerButton {
                    pos: click_pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                },
            ],
            t_val,
        );
        run_events(
            gui,
            vec![Event::PointerButton {
                pos: click_pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
            t_val + 0.02,
        );
    };

    // 1. ダブルクリックで単語 "world" (6..=10) が選択される
    click(&mut gui, t);
    t += 0.1;
    click(&mut gui, t);
    assert_eq!(gui.core.mode(), ViMode::Visual);
    assert_eq!(
        gui.core.cursor.anchor,
        Some(vivivi_core::CursorPosition::new(0, 6))
    );
    assert_eq!(
        gui.core.cursor_pos(),
        vivivi_core::CursorPosition::new(0, 10)
    );

    // 2. トリプルクリックで行全体が選択される
    t += 0.1;
    click(&mut gui, t);
    assert_eq!(gui.core.mode(), ViMode::VisualLine);
    assert_eq!(
        gui.core.cursor.anchor,
        Some(vivivi_core::CursorPosition::new(0, 0))
    );
    assert_eq!(
        gui.core.cursor_pos(),
        vivivi_core::CursorPosition::new(0, 10)
    );
}

#[test]
fn test_gui_ctrl_v_visual_block_no_double_toggle() {
    use egui::{Event, Key, Modifiers};
    use vivivi_vi::ViMode;

    let app = App::new(
        "alpha\nbeta\ngamma",
        None,
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    let mut gui = ViviviGuiApp::from_core(app);
    assert_eq!(gui.core.mode(), ViMode::Normal);

    let ctrl = Modifiers {
        ctrl: true,
        ..Default::default()
    };
    let ctrl_v_key = Event::Key {
        key: Key::V,
        physical_key: Some(Key::V),
        pressed: true,
        repeat: false,
        modifiers: ctrl,
    };

    // Windows 実機と同様に、同一フレームで Event::Paste と Event::Key(Ctrl+V) が両方届いても
    // 二重トグルされずに VisualBlock モードへ遷移すること
    gui.process_egui_events(
        &[Event::Paste("clip_text".to_string()), ctrl_v_key.clone()],
        ctrl,
    );
    assert_eq!(gui.core.mode(), ViMode::VisualBlock);

    // VisualBlock 中にもう一度 Ctrl+V を押すと、クリップボード文字列を誤送出せず Normal へ復帰すること
    gui.process_egui_events(&[Event::Paste("clip_text".to_string()), ctrl_v_key], ctrl);
    assert_eq!(gui.core.mode(), ViMode::Normal);
    assert_eq!(gui.core.buffer.to_string(), "alpha\nbeta\ngamma");
}

#[test]
fn test_gui_alt_menu_keyboard_navigation_and_action() {
    use egui::{Event, Key, Modifiers};

    let app = App::new("hello", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(app);
    let ctx = egui::Context::default();

    let run = |gui: &mut ViviviGuiApp, mut events: Vec<Event>, modifiers: Modifiers| {
        events.insert(0, Event::ModifiersChanged(modifiers));
        let raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::pos2(0.0, 0.0),
                egui::vec2(1024.0, 768.0),
            )),
            events,
            ..Default::default()
        };
        let _ = {
            let mut __out = ctx.run_ui(raw, |ui| {
                let ctx = &ui.ctx().clone();
                gui.process_frame_inputs(ctx);
                gui.render_top_panel(ui);
                gui.render_central_panel(ui);
            });
            __out.textures_delta.clear();
            __out
        };
    };

    let key_press = |key: Key, modifiers: Modifiers| Event::Key {
        key,
        physical_key: Some(key),
        pressed: true,
        repeat: false,
        modifiers,
    };

    let alt = Modifiers {
        alt: true,
        ..Default::default()
    };

    // 1. Alt 単押し（押下 → 解放）でメニューバーがアクティブになり File (0) にフォーカスが当たる
    assert!(!gui.is_menu_bar_active());
    run(&mut gui, vec![], alt);
    run(&mut gui, vec![], Modifiers::NONE);
    assert!(gui.is_menu_bar_active());
    assert_eq!(gui.menu_bar_selected_top(), 0);
    assert!(!gui.is_menu_dropdown_open());

    // 2. 右矢印で Edit (1) へ移動し、下矢印でドロップダウン展開
    run(
        &mut gui,
        vec![key_press(Key::ArrowRight, Modifiers::NONE)],
        Modifiers::NONE,
    );
    assert_eq!(gui.menu_bar_selected_top(), 1);
    run(
        &mut gui,
        vec![key_press(Key::ArrowDown, Modifiers::NONE)],
        Modifiers::NONE,
    );
    assert!(gui.is_menu_dropdown_open());

    // 3. 左矢印で File (0) に戻り、Enter で先頭項目 ("New Tab") を実行するとタブが増えてメニューが閉じる
    run(
        &mut gui,
        vec![key_press(Key::ArrowLeft, Modifiers::NONE)],
        Modifiers::NONE,
    );
    assert_eq!(gui.menu_bar_selected_top(), 0);
    assert_eq!(gui.core.tabs.len(), 1);
    run(
        &mut gui,
        vec![key_press(Key::Enter, Modifiers::NONE)],
        Modifiers::NONE,
    );
    assert_eq!(gui.core.tabs.len(), 2);
    assert!(!gui.is_menu_bar_active());
    assert!(!gui.is_menu_dropdown_open());

    // 4. Alt+V で一発で View (2) のドロップダウンが開き、Esc 2回で閉じる
    run(&mut gui, vec![key_press(Key::V, alt)], alt);
    assert!(gui.is_menu_bar_active());
    assert_eq!(gui.menu_bar_selected_top(), 2);
    assert!(gui.is_menu_dropdown_open());

    run(
        &mut gui,
        vec![key_press(Key::Escape, Modifiers::NONE)],
        Modifiers::NONE,
    );
    assert!(gui.is_menu_bar_active());
    assert!(!gui.is_menu_dropdown_open());

    run(
        &mut gui,
        vec![key_press(Key::Escape, Modifiers::NONE)],
        Modifiers::NONE,
    );
    assert!(!gui.is_menu_bar_active());

    // 5. ドロップダウン展開中に外側をクリックしてもデッドロックせず正常に閉じること
    run(&mut gui, vec![key_press(Key::W, alt)], alt);
    assert!(gui.is_menu_dropdown_open());
    run(
        &mut gui,
        vec![Event::PointerButton {
            pos: egui::pos2(800.0, 500.0),
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }],
        Modifiers::NONE,
    );
    assert!(!gui.is_menu_bar_active());
    assert!(!gui.is_menu_dropdown_open());
}

#[test]
fn test_gui_open_file_and_folder_path() {
    let temp_dir =
        std::env::temp_dir().join(format!("vivivi_gui_open_test_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp_dir);
    std::fs::create_dir_all(&temp_dir).unwrap();
    let sample_file = temp_dir.join("sample.txt");
    std::fs::write(&sample_file, "opened from menu").unwrap();

    let app = App::new("", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(app);
    gui.sidebar_open = false;

    // ファイルを開く：空・無名タブにそのまま読み込まれる
    gui.open_file_path(sample_file.clone());
    assert_eq!(gui.core.buffer.to_string(), "opened from menu");
    assert_eq!(gui.core.file_path.as_deref(), Some(sample_file.as_path()));

    // フォルダを開く：サイドバーが Files タブで開き、カレントディレクトリが切り替わる
    gui.open_folder_path(temp_dir.clone());
    assert!(gui.sidebar_open);
    assert_eq!(gui.sidebar_tab, vivivi_gui::SidebarTab::Files);
    assert_eq!(gui.current_dir, temp_dir);

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_gui_one_point_tips_dialog_lifecycle() {
    let app = App::new("hello", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(app);
    assert!(!gui.core.show_tips_dialog);
    assert!(!gui.is_any_modal_open());

    // :tips コマンドで OnePointTips ダイアログが開く
    gui.core.execute_ex("tips");
    assert!(gui.core.show_tips_dialog);
    assert!(gui.is_any_modal_open());
    assert_eq!(gui.core.tips_index, 0);

    // 次へ・前へで循環ナビゲーションできる
    gui.core.next_tip();
    assert_eq!(gui.core.tips_index, 1);
    gui.core.prev_tip();
    assert_eq!(gui.core.tips_index, 0);

    // モーダル描画がパニックせず完了し、close_all_modals で閉じること
    let ctx = egui::Context::default();
    let _ = {
        let mut __out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let ctx = &ui.ctx().clone();
            gui.render_modals(ctx);
        });
        __out.textures_delta.clear();
        __out
    };
    gui.close_all_modals();
    assert!(!gui.core.show_tips_dialog);
}

#[test]
fn test_gui_visual_block_insert_and_replace_and_filer_confirm_delete() {
    use egui::{Event, Key, Modifiers};
    use vivivi_vi::ViMode;

    // 1. 矩形選択一括編集 (Ctrl+V → j j → I → "// " → Esc)
    let app = App::new("aaa\nbbb\nccc", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(app);

    let ctrl = Modifiers {
        ctrl: true,
        ..Default::default()
    };
    gui.process_egui_events(
        &[Event::Key {
            key: Key::V,
            physical_key: Some(Key::V),
            pressed: true,
            repeat: false,
            modifiers: ctrl,
        }],
        ctrl,
    );
    assert_eq!(gui.core.mode(), ViMode::VisualBlock);

    gui.process_egui_events(&[Event::Text("j".to_string())], Modifiers::NONE);
    gui.process_egui_events(&[Event::Text("j".to_string())], Modifiers::NONE);
    gui.process_egui_events(&[Event::Text("I".to_string())], Modifiers::NONE);
    assert_eq!(gui.core.mode(), ViMode::Insert);

    for ch in ["/", "/", " "] {
        gui.process_egui_events(&[Event::Text(ch.to_string())], Modifiers::NONE);
    }
    gui.process_egui_events(
        &[Event::Key {
            key: Key::Escape,
            physical_key: Some(Key::Escape),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
        Modifiers::NONE,
    );
    assert_eq!(gui.core.mode(), ViMode::Normal);
    assert_eq!(gui.core.buffer.to_string(), "// aaa\n// bbb\n// ccc");

    // 2. :filer で d を押すと削除確認ダイアログが開き、n でキャンセルできること
    gui.core.execute_ex("filer");
    assert!(gui.core.show_filer);
    assert!(!gui.core.filer_confirm_delete);

    gui.process_egui_events(&[Event::Text("d".to_string())], Modifiers::NONE);
    assert!(gui.core.filer_confirm_delete);

    gui.process_egui_events(&[Event::Text("n".to_string())], Modifiers::NONE);
    assert!(!gui.core.filer_confirm_delete);
}

#[test]
fn test_gui_from_core_sets_current_dir_to_initial_file_parent() {
    let temp_dir = std::env::temp_dir().join(format!(
        "vivivi_gui_initial_file_parent_test_{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&temp_dir);
    std::fs::create_dir_all(&temp_dir).unwrap();
    let sample_file = temp_dir.join("README.md");
    std::fs::write(&sample_file, "# Hello").unwrap();

    // 絶対パスの初期ファイルを指定して起動した場合、current_dir がその親ディレクトリになること
    let app = App::new(
        "# Hello",
        Some(sample_file.clone()),
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    let gui = ViviviGuiApp::from_core(app);
    assert_eq!(gui.current_dir, temp_dir);
    assert!(gui.cached_files.contains(&sample_file));

    // まだ存在しない新規ファイルでも、親ディレクトリが実在すればそのフォルダが開くこと
    let new_file = temp_dir.join("new_note.md");
    let app_new = App::new("", Some(new_file), CharEncoding::Utf8, NewlineType::Lf);
    let gui_new = ViviviGuiApp::from_core(app_new);
    assert_eq!(gui_new.current_dir, temp_dir);

    // 親ディレクトリが実在しないダミーパスの場合はプロセスのカレントディレクトリへフォールバックすること
    let fallback_dir = std::env::current_dir().unwrap();
    let missing_file = temp_dir.join("nonexistent_subdir").join("ghost.md");
    let app_missing = App::new("", Some(missing_file), CharEncoding::Utf8, NewlineType::Lf);
    let gui_missing = ViviviGuiApp::from_core(app_missing);
    assert_eq!(gui_missing.current_dir, fallback_dir);

    let _ = std::fs::remove_dir_all(&temp_dir);
}
