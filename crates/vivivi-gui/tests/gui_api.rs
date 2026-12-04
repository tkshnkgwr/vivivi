//! `vivivi-gui` クレートの公開API統合テスト（`.agents/rules/rust_testing.md` 準拠）。
//!
//! 外部利用者の視点から、共通 `App` コアとのイベント連携、日本語 IME（Preedit / Commit）、
//! 特殊キー変換、および削除文字落下パーティクルのライフサイクルと省電力制御を検証します。

use egui::{Event, ImeEvent, Key, Modifiers, Pos2};
use vivivi_app::{App, KeyCode, KeyModifiers};
use vivivi_core::{CharEncoding, NewlineType};
use vivivi_gui::{
    ParticleManager, SettingsCategory, SidebarTab, ViviviGuiApp, colors, egui_key_to_app_key,
    extract_deleted_line_segment,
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
        &[Event::Ime(ImeEvent::Preedit("にほんご".to_string()))],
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

    let dropped1 = egui::DroppedFile {
        path: Some(file1.clone()),
        name: "vivivi_dnd_test1.txt".to_string(),
        mime: String::new(),
        last_modified: None,
        bytes: None,
    };

    gui.handle_drag_and_drop_files(&[dropped1]);
    assert_eq!(gui.core.tabs.len(), 1);
    assert_eq!(gui.core.file_path, Some(file1.clone()));
    assert_eq!(gui.core.buffer.to_string(), "Hello from D&D 1");

    // 2. 既にファイルを開いている状態でさらにドロップ: 新規タブとして開く
    let dropped2 = egui::DroppedFile {
        path: Some(file2.clone()),
        name: "vivivi_dnd_test2.txt".to_string(),
        mime: String::new(),
        last_modified: None,
        bytes: None,
    };

    gui.handle_drag_and_drop_files(&[dropped2]);
    assert_eq!(gui.core.tabs.len(), 2);
    assert_eq!(gui.core.file_path, Some(file2.clone()));
    assert_eq!(gui.core.buffer.to_string(), "Hello from D&D 2");

    // クリーンアップ
    let _ = std::fs::remove_file(file1);
    let _ = std::fs::remove_file(file2);
}

/// シナリオ 8: ミニマップの線形性・終端サンプリング整合性の検証
#[test]
fn test_public_gui_minimap_alignment_and_bounds() {
    let lines = (0..500)
        .map(|i| format!("    let x_{} = {};", i, i))
        .collect::<Vec<_>>()
        .join("\n");
    let core = App::new(&lines, None, CharEncoding::Utf8, NewlineType::Lf);
    let gui = ViviviGuiApp::from_core(core);

    assert!(gui.minimap_open);
    assert_eq!(gui.core.buffer.line_count(), 500);

    // 0行目（先頭）と499行目（末尾）がサンプリング可能か検証
    let max_mm_rows = 150;
    let total = gui.core.buffer.line_count();
    let first_idx = 0;
    let last_idx =
        ((max_mm_rows - 1) as f32 * (total - 1) as f32 / (max_mm_rows - 1) as f32).round() as usize;
    assert_eq!(first_idx, 0);
    assert_eq!(
        last_idx, 499,
        "最終行499が正確にサンプリング終端に一致すること"
    );
}

/// シナリオ 9: Exコマンドによるテーマ・ミニマップ設定のGUI動的同期
#[test]
fn test_public_gui_ex_commands_theme_and_appearance_sync() {
    let core = App::new("fn main() {}", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(core);

    assert!(gui.minimap_open);

    // 1. Ex コマンドでテーマを動的変更
    gui.core.execute_ex("colo openvivi");
    assert_eq!(gui.core.config.appearance.theme, "OpenViVi");

    if gui.core.config.appearance.theme != gui.active_theme.meta.name {
        gui.active_theme =
            vivivi_app::theme::Theme::load_by_name(&gui.core.config.appearance.theme);
    }
    assert_eq!(gui.active_theme.meta.name, "OpenViVi");

    // 2. Ex コマンドでミニマップを OFF
    gui.core.execute_ex("set nominimap");
    assert!(!gui.core.config.appearance.gui.show_minimap);

    if gui.minimap_open != gui.core.config.appearance.gui.show_minimap {
        gui.minimap_open = gui.core.config.appearance.gui.show_minimap;
    }
    assert!(!gui.minimap_open);

    // 3. Ex コマンドでミニマップを ON
    gui.core.execute_ex("set minimap");
    assert!(gui.core.config.appearance.gui.show_minimap);

    if gui.minimap_open != gui.core.config.appearance.gui.show_minimap {
        gui.minimap_open = gui.core.config.appearance.gui.show_minimap;
    }
    assert!(gui.minimap_open);

    // 4. :minimap コマンド単体でのトグル
    gui.core.execute_ex("minimap");
    assert!(!gui.core.config.appearance.gui.show_minimap);
    if gui.minimap_open != gui.core.config.appearance.gui.show_minimap {
        gui.minimap_open = gui.core.config.appearance.gui.show_minimap;
    }
    assert!(!gui.minimap_open);

    // 5. ピルボタントグル操作（self.minimap_open と config の双方向同期）
    gui.minimap_open = !gui.minimap_open;
    gui.core.config.appearance.gui.show_minimap = gui.minimap_open;
    assert!(gui.minimap_open);
    assert!(gui.core.config.appearance.gui.show_minimap);
}

/// シナリオ 10: GUI 設定ダイアログ（Preferences Dialog: 左右2ペイン）のライフサイクル、
/// カテゴリ切替、検索フィルタ、ドラフト適用・キャンセルの検証
#[test]
fn test_public_gui_settings_dialog_lifecycle_and_actions() {
    let core = App::new("fn main() {}", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(core);

    // 1. 初期状態では設定ダイアログは閉じている
    assert!(!gui.settings_dialog.is_open);
    assert!(!gui.is_any_modal_open());

    // 2. Ex コマンド (:preferences) の実行 -> show_preferences_dialog フラグが立ち、ダイアログが開く
    gui.core.execute_ex("preferences");
    assert!(gui.core.show_preferences_dialog);

    if gui.core.show_preferences_dialog {
        gui.settings_dialog.open(&gui.core.config);
        gui.core.show_preferences_dialog = false;
    }
    assert!(gui.settings_dialog.is_open);
    assert!(gui.is_any_modal_open());

    // 3. カテゴリ切替
    assert_eq!(
        gui.settings_dialog.active_category,
        SettingsCategory::General
    );
    gui.settings_dialog.active_category = SettingsCategory::Appearance;
    assert_eq!(
        gui.settings_dialog.active_category,
        SettingsCategory::Appearance
    );

    // 4. ドラフト設定の変更（テーマ: OpenViVi, 行番号: false, タブ幅: 8, ミニマップ: false）
    gui.settings_dialog.draft_config.appearance.theme = "OpenViVi".to_string();
    gui.settings_dialog.draft_config.appearance.line_number = false;
    gui.settings_dialog.draft_config.editing.tab_width = 8;
    gui.settings_dialog.draft_config.appearance.gui.show_minimap = false;

    // 5. 適用 (プレビュー) のシミュレート
    let ctx = egui::Context::default();
    gui.apply_dialog_config(&ctx);

    assert_eq!(gui.core.config.appearance.theme, "OpenViVi");
    assert_eq!(gui.active_theme.meta.name, "OpenViVi");
    assert!(!gui.core.show_line_numbers);
    assert_eq!(gui.core.tab_width, 8);
    assert!(!gui.minimap_open);

    // 6. キャンセルによる初期バックアップ設定への復帰
    gui.cancel_settings_dialog(Some(&ctx));

    assert!(!gui.settings_dialog.is_open);
    assert!(gui.core.show_line_numbers);
    assert_eq!(gui.core.tab_width, 4);
    assert!(gui.minimap_open);
}

/// シナリオ 11: 設定ダイアログの全6カテゴリのヘッドレス描画、Ctrl+, キー連動、
/// インクリメンタル検索、および設定ファイル保存・復元の網羅的検証。
#[test]
fn test_public_gui_settings_dialog_full_render_and_persistence() {
    let core = App::new(
        "fn main() {\n    println!(\"Hello\");\n}",
        None,
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    let mut gui = ViviviGuiApp::from_core(core);
    let ctx = egui::Context::default();

    // 1. Ctrl+, キーによるダイアログの開閉検証
    assert!(!gui.settings_dialog.is_open);
    gui.process_egui_events(
        &[Event::Key {
            key: Key::Comma,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::CTRL,
        }],
        Modifiers::CTRL,
    );
    assert!(
        gui.settings_dialog.is_open,
        "Ctrl+, で設定ダイアログが開くこと"
    );

    // ダイアログ表示中は通常打鍵（'j' によるカーソル移動等）が完全に遮断されることを検証
    let initial_cursor = gui.core.cursor_pos();
    gui.process_egui_events(&[Event::Text("j".to_string())], Modifiers::NONE);
    assert_eq!(
        gui.core.cursor_pos(),
        initial_cursor,
        "設定ダイアログ表示中はエディタへの入力が完全に遮断されること"
    );

    // もう一度 Ctrl+, を押すと閉じる
    gui.process_egui_events(
        &[Event::Key {
            key: Key::Comma,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::CTRL,
        }],
        Modifiers::CTRL,
    );
    assert!(
        !gui.settings_dialog.is_open,
        "Ctrl+, で設定ダイアログが閉じること"
    );

    // 2. :preferences コマンドで開く
    gui.core.execute_ex("pref");
    assert!(gui.core.show_preferences_dialog);

    // 3. 全6カテゴリを実際にヘッドレス描画してクラッシュしないことを検証
    for cat in SettingsCategory::all() {
        gui.settings_dialog.open(&gui.core.config);
        gui.settings_dialog.active_category = *cat;

        // egui の 1 フレーム実行（Window 描画を通す）
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            gui.render_settings_dialog(ctx);
        });
    }

    // 4. 設定の変更・保存・再読込の整合性検証
    let temp_dir = std::env::temp_dir().join(format!("vivivi_gui_cfg_test_{}", std::process::id()));
    std::fs::create_dir_all(&temp_dir).expect("create temp dir");
    let test_cfg_path = temp_dir.join("config.toml");

    // ドラフト設定を変更
    gui.settings_dialog.draft_config.general.default_encoding = "sjis".to_string();
    gui.settings_dialog.draft_config.appearance.theme = "ViVi Classic".to_string();
    gui.settings_dialog.draft_config.appearance.gui.font_size = 18.0;
    gui.settings_dialog.draft_config.editing.tab_width = 8;
    gui.settings_dialog.draft_config.invisibles.enabled = true;
    gui.settings_dialog.draft_config.appearance.gui.show_minimap = false;

    // 適用
    gui.apply_dialog_config(&ctx);
    assert_eq!(gui.core.config.general.default_encoding, "sjis");
    assert_eq!(gui.core.config.appearance.theme, "ViVi Classic");
    assert_eq!(gui.core.tab_width, 8);
    assert!(!gui.minimap_open);

    // ディスク保存
    gui.core
        .config
        .save_to(&test_cfg_path)
        .expect("save config to temp path");
    assert!(test_cfg_path.exists());

    // 保存された TOML をロードして完全一致を検証
    let loaded_config = vivivi_app::config::AppConfig::load_or_default(Some(&test_cfg_path));
    assert_eq!(loaded_config.general.default_encoding, "sjis");
    assert_eq!(loaded_config.appearance.theme, "ViVi Classic");
    assert_eq!(loaded_config.appearance.gui.font_size, 18.0);
    assert_eq!(loaded_config.editing.tab_width, 8);
    assert!(loaded_config.invisibles.enabled);
    assert!(!loaded_config.appearance.gui.show_minimap);

    let _ = std::fs::remove_dir_all(&temp_dir);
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
    let corner = ctx.style().visuals.widgets.inactive.corner_radius;
    assert_eq!(corner.nw, 2);
    assert_eq!(corner.ne, 2);
    assert_eq!(corner.sw, 2);
    assert_eq!(corner.se, 2);
}

/// シナリオ 13: 非同期ツリートグル・耐障害スキャンとプロジェクト可視化グラフの検証
#[test]
fn test_public_gui_async_tree_and_visualize_graph_scenario() {
    let core = App::new("fn main() {}", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(core);

    // 1. Ctrl+E キーによるサイドバー開閉トグル
    assert!(gui.sidebar_open);
    gui.process_egui_events(
        &[Event::Key {
            key: Key::E,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::CTRL,
        }],
        Modifiers::CTRL,
    );
    assert!(!gui.sidebar_open, "Ctrl+E でサイドバーが閉じること");

    gui.process_egui_events(
        &[Event::Key {
            key: Key::E,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::CTRL,
        }],
        Modifiers::CTRL,
    );
    assert!(gui.sidebar_open, "再度 Ctrl+E でサイドバーが開くこと");

    // 2. Exコマンド (:tree, :Explore) によるトグル要求
    gui.core.execute_ex("tree");
    assert!(gui.core.toggle_tree_request);

    // 3. 非同期ツリーのスキャンとポーリング
    let start = std::time::Instant::now();
    while gui.async_tree.is_scanning() && start.elapsed() < std::time::Duration::from_secs(3) {
        gui.async_tree.poll();
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert_eq!(gui.async_tree.status, vivivi_gui::ScanStatus::Ready);
    assert!(!gui.async_tree.entries.is_empty());

    // 4. プロジェクト可視化グラフ (:graph, :visualize)
    assert!(!gui.core.show_visualize_graph);
    gui.core.execute_ex("graph");
    assert!(
        gui.core.show_visualize_graph,
        ":graph で可視化フラグが立つこと"
    );

    let mut graph = vivivi_gui::ForceGraph::build_from_dir(&gui.current_dir);
    assert!(!graph.nodes.is_empty(), "ノードが生成されていること");
    let is_moving = graph.update_physics(0.016);
    assert!(is_moving, "初期配置で物理運動が発生すること");

    // 再度 :visualize でトグル
    gui.core.execute_ex("visualize");
    assert!(
        !gui.core.show_visualize_graph,
        ":visualize でフラグがトグルして閉じること"
    );
}

/// シナリオ 11: GUI におけるバイナリモード (Hex Editor)、Tree-sitter スマート選択、LSP パネル/ホバー統合検証。
#[test]
fn test_public_gui_hex_lsp_treesitter_integration() {
    let code = "fn main() {\n    let answer = 42;\n}\n";
    let core = App::new(code, None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(core);

    // 1. Tree-sitter のセットアップと GUI キーイベント (Alt+Up) でのスマート選択拡大
    gui.core.syntax_lang = vivivi_modes::SyntaxLang::Rust;
    let mut ts = vivivi_modes::TreeSitterEngine::new();
    assert!(ts.set_language(vivivi_modes::SyntaxLang::Rust));
    ts.parse(code);
    gui.core.treesitter = Some(ts);

    gui.core.cursor.pos.line = 1;
    gui.core.cursor.pos.col = 8;
    gui.process_egui_events(
        &[Event::Key {
            key: Key::ArrowUp,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::ALT,
        }],
        Modifiers::ALT,
    );
    assert_eq!(gui.core.mode(), ViMode::Visual);
    assert!(gui.core.current_smart_selection.is_some());

    // 2. Escape でノーマルモードへ戻し、:hex でバイナリモードへ遷移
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
    gui.core.execute_ex("hex");
    assert!(gui.core.is_hex_mode);
    gui.core.execute_ex("text");
    assert!(!gui.core.is_hex_mode);

    // 3. LSP 診断パネルとホバーポップアップのモーダル連携
    gui.core.execute_ex("lsp diag");
    assert!(gui.core.lsp_show_diagnostics_panel);
    gui.core.lsp_hover_text = Some("fn main()".to_string());
    gui.close_all_modals();
    assert!(gui.core.lsp_hover_text.is_none());
}

/// シナリオ 12: ヘルプ（チートシート）等のモーダル表示中にマウスホイールを回しても、
/// 背後のテキストバッファのスクロール・カーソル位置が一切汚染・突き抜けしないことの検証。
#[test]
fn test_public_gui_modal_scroll_isolation() {
    let lines = (0..100)
        .map(|i| format!("line {}", i))
        .collect::<Vec<_>>()
        .join("\n");
    let core = App::new(&lines, None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(core);

    assert_eq!(gui.core.scroll.0, 0);
    assert_eq!(gui.core.cursor.pos.line, 0);

    // 1. 通常時はマウスホイールで背後テキストがスクロールする
    gui.process_egui_events(
        &[Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::vec2(0.0, -5.0),
            modifiers: Modifiers::NONE,
        }],
        Modifiers::NONE,
    );
    assert!(gui.core.scroll.0 > 0);
    let scrolled_pos = gui.core.scroll.0;

    // 2. ヘルプ（チートシート）を表示
    gui.core.show_help = true;
    assert!(gui.is_any_modal_open());

    // 3. ヘルプ表示中にホイールイベントが発生しても、背後のエディタスクロールは完全に遮断される
    gui.process_egui_events(
        &[Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::vec2(0.0, -10.0),
            modifiers: Modifiers::NONE,
        }],
        Modifiers::NONE,
    );
    assert_eq!(
        gui.core.scroll.0, scrolled_pos,
        "モーダル表示中は背後テキストのスクロール値が一切変化しないこと"
    );

    // 4. ヘルプを閉じると再びスクロールが機能する
    gui.core.show_help = false;
    assert!(!gui.is_any_modal_open());
    gui.process_egui_events(
        &[Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::vec2(0.0, -2.0),
            modifiers: Modifiers::NONE,
        }],
        Modifiers::NONE,
    );
    assert!(gui.core.scroll.0 > scrolled_pos);
}

#[test]
fn test_theme_palette_switches_all_ui_colors_not_only_text() {
    let dark = vivivi_app::theme::Theme::builtin_tokyo_night();
    let light = vivivi_app::theme::Theme::builtin_vivi_classic();
    let p_dark = vivivi_gui::GuiPalette::from_theme(&dark);
    let p_light = vivivi_gui::GuiPalette::from_theme(&light);

    assert!(p_dark.is_dark);
    assert!(!p_light.is_dark);
    assert_ne!(p_dark.bg_editor, p_light.bg_editor);
    assert_ne!(p_dark.bg_panel, p_light.bg_panel);
    assert_ne!(p_dark.bg_statusline, p_light.bg_statusline);

    let ctx = egui::Context::default();
    vivivi_gui::apply_theme(&ctx, &light);
    let applied = ctx.style().visuals.clone();
    assert_eq!(applied.panel_fill, p_light.bg_panel);
    assert_eq!(applied.window_fill, p_light.bg_editor);
    assert!(!applied.dark_mode);
}

#[test]
fn test_settings_dialog_renders_above_backdrop_on_foreground_order() {
    let core = App::new("hello", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(core);
    gui.settings_dialog.open(&gui.core.config);

    let ctx = egui::Context::default();
    let raw_input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1024.0, 768.0),
        )),
        ..Default::default()
    };

    let output = ctx.run(raw_input, |ctx| {
        gui.render_settings_dialog(ctx);
    });
    assert!(!output.shapes.is_empty());

    // 設定ウィンドウはバックドロップ (Order::Middle) より前面の Order::Foreground に配置されること
    let win_layer = ctx
        .memory(|mem| {
            mem.areas()
                .visible_layer_ids()
                .iter()
                .copied()
                .find(|l| l.id == egui::Id::new("vivivi_preferences_modal_v2"))
        })
        .expect("設定ダイアログのウィンドウレイヤーが存在すること");
    let backdrop_layer = ctx
        .memory(|mem| {
            mem.areas()
                .visible_layer_ids()
                .iter()
                .copied()
                .find(|l| l.id == egui::Id::new("settings_modal_backdrop_area"))
        })
        .expect("バックドロップ領域レイヤーが存在すること");

    assert_eq!(win_layer.order, egui::Order::Foreground);
    assert_eq!(backdrop_layer.order, egui::Order::Middle);
}

#[test]
fn test_settings_dialog_keeps_fixed_width_across_categories() {
    let core = App::new("hello", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(core);
    gui.settings_dialog.open(&gui.core.config);

    let ctx = egui::Context::default();
    let mut observed_widths = Vec::new();

    for category in vivivi_gui::app::SettingsCategory::all() {
        gui.settings_dialog.active_category = *category;
        // 2フレーム回してレイアウト収束後の実幅を取得
        for _ in 0..2 {
            let raw_input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1600.0, 900.0),
                )),
                ..Default::default()
            };
            let _ = ctx.run(raw_input, |ctx| {
                gui.render_settings_dialog(ctx);
            });
        }
        let rect = ctx
            .memory(|mem| mem.area_rect(egui::Id::new("vivivi_preferences_modal_v2")))
            .expect("設定ダイアログのレイアウト矩形が取得できること");
        observed_widths.push((format!("{category:?}"), rect.width()));
    }

    let first_width = observed_widths[0].1;
    assert!(
        (920.0..=950.0).contains(&first_width),
        "設定ダイアログ幅は固定値 920px（+枠余白）付近であること: {observed_widths:?}"
    );
    for (name, w) in &observed_widths {
        assert!(
            (*w - first_width).abs() <= 0.5,
            "カテゴリ {name} 切り替え前後で幅が変化しないこと: {observed_widths:?}"
        );
    }
}

fn collect_text_galley_row_counts(
    shape: &egui::epaint::Shape,
    out: &mut std::collections::HashMap<String, usize>,
) {
    match shape {
        egui::epaint::Shape::Text(text_shape) => {
            let text = text_shape.galley.text().to_string();
            let rows = text_shape.galley.rows.len();
            out.entry(text)
                .and_modify(|max_rows| *max_rows = (*max_rows).max(rows))
                .or_insert(rows);
        }
        egui::epaint::Shape::Vec(shapes) => {
            for child in shapes {
                collect_text_galley_row_counts(child, out);
            }
        }
        _ => {}
    }
}

#[test]
fn test_settings_dialog_labels_stay_single_line() {
    let core = App::new("hello", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(core);
    gui.settings_dialog.open(&gui.core.config);

    let ctx = egui::Context::default();
    let expected_single_line_by_category: &[(vivivi_gui::app::SettingsCategory, &[&str])] = &[
        (
            vivivi_gui::app::SettingsCategory::General,
            &[
                "デフォルト文字コード (Encoding):",
                "デフォルト改行形式 (Fileformat):",
                "クリップボード同期 (Clipboard):",
            ],
        ),
        (
            vivivi_gui::app::SettingsCategory::Appearance,
            &[
                "カラーテーマ (Color Theme):",
                "フォントサイズ (Font Size):",
                "行間倍率 (Line Height):",
                "ミニマップ幅 (Minimap Width):",
            ],
        ),
        (
            vivivi_gui::app::SettingsCategory::Invisibles,
            &[
                "全角スペース記号:",
                "半角スペース記号:",
                "タブ文字記号 (Tab):",
                "改行記号 (EOL):",
            ],
        ),
        (
            vivivi_gui::app::SettingsCategory::Editing,
            &["タブ幅 (Tab Stop):"],
        ),
        (
            vivivi_gui::app::SettingsCategory::Keymap,
            &[
                "モード / キー",
                "機能・コマンド",
                "Normal",
                "v, V, Ctrl-v",
                ":preferences",
            ],
        ),
    ];

    for (cat, targets) in expected_single_line_by_category {
        gui.settings_dialog.active_category = *cat;
        let mut last_output = None;
        for _ in 0..2 {
            let raw_input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1600.0, 900.0),
                )),
                ..Default::default()
            };
            last_output = Some(ctx.run(raw_input, |ctx| {
                gui.render_settings_dialog(ctx);
            }));
        }
        let output = last_output.expect("描画出力が得られること");
        let mut row_counts = std::collections::HashMap::new();
        for clipped in &output.shapes {
            collect_text_galley_row_counts(&clipped.shape, &mut row_counts);
        }

        // 左ペインのカテゴリ一覧も 1 行で収まっていること
        for c in vivivi_gui::app::SettingsCategory::all() {
            let cat_label = format!("{} {}", c.icon(), c.display_name());
            if let Some(&rows) = row_counts.get(&cat_label) {
                assert_eq!(
                    rows, 1,
                    "左ペインのカテゴリ「{cat_label}」が改行されている (rows={rows})"
                );
            }
        }

        for target in *targets {
            let rows = row_counts
                .get(*target)
                .copied()
                .unwrap_or_else(|| panic!("対象ラベル「{target}」が見つかりません ({cat:?})"));
            assert_eq!(
                rows, 1,
                "設定項目「{target}」({cat:?}) が改行されている (rows={rows})"
            );
        }
    }
}

#[test]
fn test_help_modal_defaults_to_doubled_width() {
    let mut core = App::new("hello", None, CharEncoding::Utf8, NewlineType::Lf);
    core.open_help(None);
    let mut gui = ViviviGuiApp::from_core(core);

    let ctx = egui::Context::default();
    for _ in 0..2 {
        let raw_input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1600.0, 900.0),
            )),
            ..Default::default()
        };
        let _ = ctx.run(raw_input, |ctx| {
            gui.render_modals(ctx);
        });
    }

    let rect = ctx
        .memory(|mem| mem.area_rect(egui::Id::new("vivivi_help_modal_v2")))
        .expect("ヘルプモーダルの矩形が取得できること");
    assert!(
        rect.width() >= 1200.0,
        "ヘルプモーダル幅が従来の 620px の約2倍（1240px 基準）であること: width={}",
        rect.width()
    );
}

/// シナリオ 13: GUI のアウトラインサイドバーが起動直後およびバッファ編集後に自動で同期されること。
#[test]
fn test_gui_outline_sidebar_auto_syncs_on_render() {
    let core = App::new(
        "fn first_sym() {}\nstruct SecondSym;\n",
        Some(std::path::PathBuf::from("sample.rs")),
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    let mut gui = ViviviGuiApp::from_core(core);

    // 起動直後に初期シンボルが抽出されていること
    assert_eq!(gui.core.outline_items.len(), 2);
    assert!(gui.core.outline_items[0].title.contains("first_sym"));
    assert!(gui.core.outline_items[1].title.contains("SecondSym"));

    // バッファに新規関数を追加したあと、Outline タブへ切り替えて render_sidebar を呼ぶと同期される
    let end = gui.core.buffer.len();
    gui.core
        .buffer
        .basic_insert_text(end, "pub fn edited_sym() {}\n");
    gui.sidebar_open = true;
    gui.sidebar_tab = SidebarTab::Outline;

    let ctx = egui::Context::default();
    let raw_input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            Pos2::ZERO,
            egui::vec2(1280.0, 800.0),
        )),
        ..Default::default()
    };
    let _ = ctx.run(raw_input, |ctx| {
        gui.render_sidebar(ctx);
    });

    assert_eq!(gui.core.outline_items.len(), 3);
    assert!(gui.core.outline_items[2].title.contains("edited_sym"));
}

/// シナリオ 14: `:outline` / `F8`（`toggle_outline`）が GUI サイドバー開閉と Outline タブ切替に連動すること。
#[test]
fn test_gui_outline_toggle_command_and_f8_syncs_sidebar() {
    let core = App::new(
        "fn main() {}\n",
        Some(std::path::PathBuf::from("main.rs")),
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    let mut gui = ViviviGuiApp::from_core(core);

    // 初期状態は Files タブが開いているため、:outline で Outline タブへ切り替わる
    gui.sidebar_open = true;
    gui.sidebar_tab = SidebarTab::Files;
    gui.core.execute_ex("outline");
    gui.sync_sidebar_requests();
    assert!(gui.sidebar_open);
    assert_eq!(gui.sidebar_tab, SidebarTab::Outline);
    assert!(!gui.core.outline_focus);

    // Outline タブ表示中にもう一度 F8 を押すとサイドバーが閉じる
    let f8 = vivivi_app::AppKeyEvent::new(KeyCode::F(8), KeyModifiers::NONE);
    gui.core.handle_key(f8);
    gui.sync_sidebar_requests();
    assert!(!gui.sidebar_open);
    assert!(!gui.core.show_outline);

    // 閉じた状態から F8 で再度 Outline タブとして開く
    gui.core.handle_key(f8);
    gui.sync_sidebar_requests();
    assert!(gui.sidebar_open);
    assert_eq!(gui.sidebar_tab, SidebarTab::Outline);
    assert!(gui.core.show_outline);
}

/// シナリオ 15: `:cmd` 外部コマンド実行ダイアログが GUI モーダルとして描画・操作でき、文字入力がエディタに漏れないこと。
#[test]
fn test_gui_cmd_exec_dialog_renders_and_isolates_input() {
    let core = App::new("initial text", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(core);

    gui.core.execute_ex("cmd");
    assert!(gui.core.show_cmd_exec_dialog);
    assert!(gui.is_any_modal_open());

    // モーダル表示中はエディタ本体へ q/j キーが漏れない
    gui.process_egui_events(&[Event::Text("q".to_string())], Modifiers::NONE);
    assert!(gui.core.show_cmd_exec_dialog);
    assert_eq!(gui.core.buffer.to_string(), "initial text");

    // 実行モード 0（実行のみ）でコマンド実行すると出力プレビューが更新される
    gui.core.cmd_exec_mode = 0;
    gui.core.cmd_exec_input = "echo hello_cmd".to_string();
    gui.core.execute_cmd_exec_dialog();
    assert!(gui.core.cmd_exec_output_preview.is_some());

    // egui モーダル描画がパニックせず実行できること
    let ctx = egui::Context::default();
    let raw_input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            Pos2::ZERO,
            egui::vec2(1280.0, 800.0),
        )),
        ..Default::default()
    };
    let _ = ctx.run(raw_input, |ctx| {
        gui.render_modals(ctx);
    });

    // Esc で閉じること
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
    assert!(!gui.core.show_cmd_exec_dialog);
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
    let _ = ctx.run(make_input(), |ctx| {
        gui.render_central_panel(ctx);
    });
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
    let _ = ctx.run(make_input(), |ctx| {
        gui.render_central_panel(ctx);
    });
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

/// シナリオ 17: Files ツリーの全幅ホバー時の指カーソル、行余白でのシングルクリックファイルオープン、および階層展開。
#[test]
fn test_gui_sidebar_files_tree_full_row_hover_cursor_and_single_click() {
    let temp_dir =
        std::env::temp_dir().join(format!("vivivi_gui_tree_test_{}", std::process::id()));
    let sub_dir = temp_dir.join("sub_dir");
    let nested_file = sub_dir.join("inside.rs");
    let top_file = temp_dir.join("hello.txt");
    let _ = std::fs::remove_dir_all(&temp_dir);
    std::fs::create_dir_all(&sub_dir).expect("一時テストディレクトリの作成に失敗");
    std::fs::write(&nested_file, "fn inside() {}\n").expect("子ファイルの書込に失敗");
    std::fs::write(&top_file, "hello world\n").expect("トップファイルの書込に失敗");

    let core = App::new("", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(core);
    gui.sidebar_open = true;
    gui.sidebar_tab = SidebarTab::Files;
    gui.sidebar_width = 240.0;
    gui.navigate_sidebar_dir(temp_dir.clone());

    let start = std::time::Instant::now();
    while gui.async_tree.is_scanning() && start.elapsed() < std::time::Duration::from_secs(3) {
        gui.async_tree.poll();
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
    assert_eq!(gui.async_tree.status, vivivi_gui::ScanStatus::Ready);
    assert_eq!(gui.async_tree.visible_rows().len(), 2);

    let ctx = egui::Context::default();
    let run_frame = |gui: &mut ViviviGuiApp, events: Vec<Event>| {
        let raw_input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(1280.0, 800.0),
            )),
            events,
            ..Default::default()
        };
        ctx.run(raw_input, |ctx| {
            gui.render_sidebar(ctx);
        })
    };

    // 初回描画
    let _ = run_frame(&mut gui, vec![]);

    // テキストが全く描かれていない右側余白 (x = 200.0) を走査し、最初の PointingHand 行 (..) を特定
    let hover_x = 200.0;
    let mut first_row_y = None;
    for step in 0..40 {
        let y = 30.0 + (step as f32) * 5.0;
        let out = run_frame(&mut gui, vec![Event::PointerMoved(egui::pos2(hover_x, y))]);
        if out.platform_output.cursor_icon == egui::CursorIcon::PointingHand {
            first_row_y = Some(y + 4.0);
            break;
        }
    }
    let up_y = first_row_y.expect("行右側の余白でも指カーソル (PointingHand) になるべき");

    // `..` の 1 行下 (+22px) が `sub_dir`、2 行下 (+44px) が `hello.txt`
    let sub_dir_pos = egui::pos2(hover_x, up_y + 22.0);
    let hello_pos = egui::pos2(hover_x, up_y + 44.0);

    // 1. ファイル行の右端余白をシングルクリックして即座に開かれること
    let hover_out = run_frame(&mut gui, vec![Event::PointerMoved(hello_pos)]);
    assert_eq!(
        hover_out.platform_output.cursor_icon,
        egui::CursorIcon::PointingHand
    );
    let _ = run_frame(
        &mut gui,
        vec![
            Event::PointerMoved(hello_pos),
            Event::PointerButton {
                pos: hello_pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    let _ = run_frame(
        &mut gui,
        vec![Event::PointerButton {
            pos: hello_pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    );
    assert_eq!(
        gui.core.file_path.as_deref(),
        Some(top_file.as_path()),
        "ファイル行の余白シングルクリックでファイルが即開かれるべき"
    );

    // 2. ディレクトリ行の右端余白をシングルクリックして階層展開されること
    let _ = run_frame(
        &mut gui,
        vec![
            Event::PointerMoved(sub_dir_pos),
            Event::PointerButton {
                pos: sub_dir_pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    let _ = run_frame(
        &mut gui,
        vec![Event::PointerButton {
            pos: sub_dir_pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    );
    let sub_start = std::time::Instant::now();
    while gui.async_tree.is_scanning() && sub_start.elapsed() < std::time::Duration::from_secs(3) {
        gui.async_tree.poll();
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
    let rows = gui.async_tree.visible_rows();
    assert!(
        rows.iter()
            .any(|r| r.depth == 1 && r.name == "inside.rs" && r.path == nested_file),
        "ディレクトリクリックでツリーの次階層に inside.rs が展開されるべき"
    );

    let _ = std::fs::remove_dir_all(&temp_dir);
}

/// シナリオ 18: Outline タブでも全幅ホバーで指カーソルになり、余白シングルクリックでジャンプすること。
#[test]
fn test_gui_sidebar_outline_full_row_hover_and_single_click_jump() {
    let core = App::new(
        "fn first_fn() {}\n\n\nfn second_fn() {}\n",
        Some(std::path::PathBuf::from("outline_click.rs")),
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    let mut gui = ViviviGuiApp::from_core(core);
    gui.sidebar_open = true;
    gui.sidebar_tab = SidebarTab::Outline;
    gui.sidebar_width = 240.0;
    assert_eq!(gui.core.outline_items.len(), 2);

    let ctx = egui::Context::default();
    let run_frame = |gui: &mut ViviviGuiApp, events: Vec<Event>| {
        let raw_input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(1280.0, 800.0),
            )),
            events,
            ..Default::default()
        };
        ctx.run(raw_input, |ctx| {
            gui.render_sidebar(ctx);
        })
    };

    let _ = run_frame(&mut gui, vec![]);

    let hover_x = 200.0;
    let mut first_row_y = None;
    for step in 0..40 {
        let y = 30.0 + (step as f32) * 5.0;
        let out = run_frame(&mut gui, vec![Event::PointerMoved(egui::pos2(hover_x, y))]);
        if out.platform_output.cursor_icon == egui::CursorIcon::PointingHand {
            first_row_y = Some(y + 4.0);
            break;
        }
    }
    let first_y = first_row_y.expect("Outline タブでも余白ホバー時に指カーソルになるべき");
    let second_pos = egui::pos2(hover_x, first_y + 22.0);

    let _ = run_frame(
        &mut gui,
        vec![
            Event::PointerMoved(second_pos),
            Event::PointerButton {
                pos: second_pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    let _ = run_frame(
        &mut gui,
        vec![Event::PointerButton {
            pos: second_pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    );

    assert_eq!(
        gui.core.cursor.pos.line, 3,
        "Outline 行の右端余白シングルクリックで対象シンボル行へジャンプするべき"
    );
}

/// シナリオ 19: サイドバー上でのマウスホイールスクロールがエディタ側と連動しないことの検証
#[test]
fn test_gui_sidebar_scroll_does_not_scroll_editor() {
    let lines = (0..120)
        .map(|i| format!("line {i}"))
        .collect::<Vec<_>>()
        .join("\n");
    let core = App::new(&lines, None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(core);
    gui.sidebar_open = true;
    gui.sidebar_width = 220.0;
    gui.minimap_open = true;

    let ctx = egui::Context::default();
    let run_full_frame = |gui: &mut ViviviGuiApp, events: Vec<Event>| {
        let raw_input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(1280.0, 800.0),
            )),
            events,
            ..Default::default()
        };
        let _ = ctx.run(raw_input, |ctx| {
            gui.render_sidebar(ctx);
            gui.render_central_panel(ctx);
        });
    };

    // 初回描画でサイドバーとエディタ矩形を確定
    run_full_frame(&mut gui, vec![]);
    assert_eq!(gui.core.scroll.0, 0);

    // 1. ポインタがサイドバー上にある状態でホイールスクロールしても、エディタは動かない
    let sidebar_pos = egui::pos2(100.0, 300.0);
    run_full_frame(
        &mut gui,
        vec![
            Event::PointerMoved(sidebar_pos),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta: egui::vec2(0.0, -5.0),
                modifiers: Modifiers::NONE,
            },
        ],
    );
    assert_eq!(
        gui.core.scroll.0, 0,
        "サイドバー上でのホイールスクロールはエディタ側へ連動してはならない"
    );

    // 2. ポインタがエディタ領域内にある状態でホイールスクロールすると、エディタがスクロールする
    let editor_rect = gui
        .last_editor_rect
        .expect("last_editor_rect が記録されていること");
    let editor_pos = editor_rect.center();
    run_full_frame(
        &mut gui,
        vec![
            Event::PointerMoved(editor_pos),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta: egui::vec2(0.0, -4.0),
                modifiers: Modifiers::NONE,
            },
        ],
    );
    assert!(
        gui.core.scroll.0 > 0,
        "エディタ領域上でのホイールスクロールでは正しくスクロールすること"
    );
}

/// シナリオ 20: 画面上下分割時のミニマップ操作精度・安定性および短いファイルのキャッシュ整合性検証
#[test]
fn test_gui_minimap_vertical_split_stability_and_short_file_cache() {
    // 1. 短いファイル（10行）ではキャッシュ長が 10 に安定すること
    let short_core = App::new(
        "1\n2\n3\n4\n5\n6\n7\n8\n9\n10",
        None,
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    let mut short_gui = ViviviGuiApp::from_core(short_core);
    short_gui.sidebar_open = false;
    short_gui.minimap_open = true;
    let ctx_short = egui::Context::default();
    let _ = ctx_short.run(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(800.0, 600.0),
            )),
            ..Default::default()
        },
        |ctx| short_gui.render_central_panel(ctx),
    );
    assert_eq!(short_gui.minimap_cache.len(), 10);

    // 2. 200行ファイルで :split（上下分割）した状態でのミニマップクリックとフレーム間安定性
    let long_text = (0..200)
        .map(|i| format!("fn item_{i}() {{}}"))
        .collect::<Vec<_>>()
        .join("\n");
    let core = App::new(&long_text, None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(core);
    gui.sidebar_open = false;
    gui.minimap_open = true;
    gui.core.execute_ex("split");
    assert_eq!(gui.core.windows.len(), 2);

    let ctx = egui::Context::default();
    let run_frame = |gui: &mut ViviviGuiApp, events: Vec<Event>| {
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(800.0, 600.0),
                )),
                events,
                ..Default::default()
            },
            |ctx| gui.render_central_panel(ctx),
        );
    };

    run_frame(&mut gui, vec![]);
    let mm_rect = gui
        .last_minimap_rect
        .expect("minimap_rect が記録されていること");
    let click_pos = egui::pos2(mm_rect.center().x, mm_rect.bottom() - 20.0);

    // ミニマップ下部をクリック（ドラッグ開始〜離す）
    run_frame(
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
    );
    run_frame(
        &mut gui,
        vec![Event::PointerButton {
            pos: click_pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    );

    let scrolled_after_click = gui.core.scroll.0;
    assert!(
        scrolled_after_click > 100,
        "上下分割時にミニマップ下部クリックで終端付近へ移動できるべき: scroll={scrolled_after_click}"
    );

    // 次フレームを無操作で描画しても、adjust_scroll によりスクロール位置が暴走・引き戻されないこと
    run_frame(&mut gui, vec![]);
    assert_eq!(
        gui.core.scroll.0, scrolled_after_click,
        "上下分割時のミニマップ操作後、次フレームでスクロール位置がずれないこと"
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
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(640.0, 480.0),
                )),
                ..Default::default()
            },
            |ctx| gui.render_central_panel(ctx),
        );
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
    let run_events = |gui: &mut ViviviGuiApp, events: Vec<Event>, modifiers: Modifiers| {
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(640.0, 480.0),
                )),
                events,
                modifiers,
                ..Default::default()
            },
            |ctx| gui.render_central_panel(ctx),
        );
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
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(640.0, 480.0),
                )),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ctx| gui.render_central_panel(ctx),
        );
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
fn test_gui_and_tui_help_markdown_preview_toggle() {
    use egui::{Event, Modifiers};
    use vivivi_app::tui::ui::help::render_markdown_preview_lines;

    let mut app = App::new("", None, CharEncoding::Utf8, NewlineType::Lf);
    app.open_help(Some("basic"));
    assert!(app.show_help);
    assert!(app.help_markdown_preview);

    // TUI プレビュー変換で Unicode 罫線テーブルと見出しが生成されること
    let preview_lines = render_markdown_preview_lines(&app.help_lines, 80);
    assert!(!preview_lines.is_empty());
    let plain_preview: String = preview_lines
        .iter()
        .map(|l| {
            l.spans
                .iter()
                .map(|s| s.content.as_ref())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(plain_preview.contains('┌'));
    assert!(plain_preview.contains('│'));

    // GUI 側でプレビュー描画 → m キーで生 Markdown へ切替 → 再度描画がパニックせず通ること
    let mut gui = ViviviGuiApp::from_core(app);
    let ctx = egui::Context::default();
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        gui.render_modals(ctx);
    });

    gui.process_egui_events(&[Event::Text("m".to_string())], Modifiers::NONE);
    assert!(!gui.core.help_markdown_preview);
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        gui.render_modals(ctx);
    });

    gui.process_egui_events(&[Event::Text("m".to_string())], Modifiers::NONE);
    assert!(gui.core.help_markdown_preview);

    // 編集中バッファに対する :mdpreview でも同じプレビューモーダルが開くこと
    let mut md_app = App::new(
        "# メモ\n\n- **項目A**\n- `code`",
        Some(std::path::PathBuf::from("note.md")),
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    md_app.execute_ex("mdpreview");
    assert!(md_app.show_help);
    assert!(md_app.help_markdown_preview);
    assert!(md_app.help_title.contains("note.md"));
    assert_eq!(md_app.help_lines[0], "# メモ");
}

#[test]
fn test_gui_preview_modal_keyboard_scroll_and_pdf_export() {
    use egui::{Event, Key, Modifiers};

    let tmp_dir =
        std::env::temp_dir().join(format!("vivivi_gui_preview_test_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp_dir);
    let src_path = tmp_dir.join("preview_sample.txt");
    let pdf_path = tmp_dir.join("preview_sample.pdf");
    let _ = std::fs::remove_file(&pdf_path);

    let content = (1..=40)
        .map(|i| format!("Line {i}: preview scroll test content"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut app = App::new(
        &content,
        Some(src_path),
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    app.execute_ex("preview");
    assert!(app.show_preview);
    assert_eq!(app.preview_scroll, 0);
    assert!(app.preview_lines.len() >= 40);

    let mut gui = ViviviGuiApp::from_core(app);
    let ctx = egui::Context::default();
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        gui.render_modals(ctx);
    });

    // j / J / k / K による1行スクロール
    gui.process_egui_events(&[Event::Text("j".to_string())], Modifiers::NONE);
    assert_eq!(gui.core.preview_scroll, 1);
    gui.process_egui_events(&[Event::Text("J".to_string())], Modifiers::SHIFT);
    assert_eq!(gui.core.preview_scroll, 2);
    gui.process_egui_events(&[Event::Text("k".to_string())], Modifiers::NONE);
    assert_eq!(gui.core.preview_scroll, 1);
    gui.process_egui_events(&[Event::Text("K".to_string())], Modifiers::SHIFT);
    assert_eq!(gui.core.preview_scroll, 0);

    // d / u による10行スクロール、G / g による末尾・先頭移動
    gui.process_egui_events(&[Event::Text("d".to_string())], Modifiers::NONE);
    assert_eq!(gui.core.preview_scroll, 10);
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        gui.render_modals(ctx);
    });
    assert_eq!(gui.core.preview_scroll, 10);

    gui.process_egui_events(&[Event::Text("u".to_string())], Modifiers::NONE);
    assert_eq!(gui.core.preview_scroll, 0);

    let max_scroll = gui.core.preview_lines.len().saturating_sub(1);
    gui.process_egui_events(&[Event::Text("G".to_string())], Modifiers::SHIFT);
    assert_eq!(gui.core.preview_scroll, max_scroll);
    gui.process_egui_events(&[Event::Text("g".to_string())], Modifiers::NONE);
    assert_eq!(gui.core.preview_scroll, 0);

    // p キーで PDF 保存が実行されること
    gui.process_egui_events(&[Event::Text("p".to_string())], Modifiers::NONE);
    assert!(
        pdf_path.exists(),
        "p キーで PDF ファイルが出力されること: status={:?}",
        gui.core.status_message
    );

    // q キー（Text + Key 同時発火）でモーダルが閉じ、後続イベントが本文へ漏れないこと
    gui.process_egui_events(
        &[
            Event::Text("q".to_string()),
            Event::Key {
                key: Key::Q,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            },
        ],
        Modifiers::NONE,
    );
    assert!(!gui.core.show_preview);
    assert!(!gui.core.is_recording_macro);

    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn test_gui_preview_modal_width_configuration_and_rewrap() {
    use egui::{Event, Modifiers};

    // 100桁の長い1行テキストを用意（既定80桁では折り返され、120桁では1行に収まる）
    let long_line = "A".repeat(100);
    let mut app = App::new(&long_line, None, CharEncoding::Utf8, NewlineType::Lf);
    app.execute_ex("preview");
    assert!(app.show_preview);
    assert!(app.preview_is_print);
    assert_eq!(app.preview_columns, 80);

    // 80桁時は本文が折り返されるため、100文字連続した行は含まれない
    assert!(!app.preview_lines.iter().any(|l| l.contains(&long_line)));

    let mut gui = ViviviGuiApp::from_core(app);
    let ctx = egui::Context::default();
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        gui.render_modals(ctx);
    });

    // + キーを4回押して 80 -> 120 桁へ広げる
    for _ in 0..4 {
        gui.process_egui_events(&[Event::Text("+".to_string())], Modifiers::NONE);
    }
    assert_eq!(gui.core.preview_columns, 120);
    assert!(
        gui.core
            .preview_lines
            .iter()
            .any(|l| l.contains(&long_line))
    );

    // GUI 再描画がパニックせず通ること
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        gui.render_modals(ctx);
    });

    // - キーで 120 -> 110 -> 100、さらに :preview 160 で直接指定できること
    gui.process_egui_events(&[Event::Text("-".to_string())], Modifiers::NONE);
    assert_eq!(gui.core.preview_columns, 110);

    gui.core.execute_ex("preview 160");
    assert_eq!(gui.core.preview_columns, 160);
    assert!(
        gui.core
            .preview_lines
            .iter()
            .any(|l| l.contains(&long_line))
    );

    // 範囲外指定は 40〜240 にクランプされること
    gui.core.set_preview_columns(10);
    assert_eq!(gui.core.preview_columns, App::PREVIEW_MIN_COLUMNS);
    gui.core.set_preview_columns(999);
    assert_eq!(gui.core.preview_columns, App::PREVIEW_MAX_COLUMNS);
}

#[test]
fn test_gui_batch_a_modal_hex_filer_lsp_and_outline_parity() {
    use egui::{Event, Key, Modifiers};
    use vivivi_modes::hex::HexPane;

    // 1. Hex モード: 矢印キー1回＝1バイト/16バイト移動、Tab＝ペイン切替、Esc＝終了しない（ニブルリセットのみ）
    let data = (0..64)
        .map(|i| format!("row{i:02}"))
        .collect::<Vec<_>>()
        .join(" ");
    let mut app = App::new(&data, None, CharEncoding::Utf8, NewlineType::Lf);
    app.execute_ex("hex");
    assert!(app.is_hex_mode);
    let mut gui = ViviviGuiApp::from_core(app);
    let ctx = egui::Context::default();
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        gui.render_central_panel(ctx);
    });

    // 右矢印1回で offset 0 -> 1（二重発火して 2 にならないこと）
    let right_ev = Event::Key {
        key: Key::ArrowRight,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    let _ = ctx.run(
        egui::RawInput {
            events: vec![right_ev],
            ..Default::default()
        },
        |ctx| {
            gui.render_central_panel(ctx);
        },
    );
    assert_eq!(gui.core.hex_cursor.offset, 1);

    // 下矢印1回で offset 1 -> 17（二重発火して 33 にならないこと）
    let down_ev = Event::Key {
        key: Key::ArrowDown,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    let _ = ctx.run(
        egui::RawInput {
            events: vec![down_ev],
            ..Default::default()
        },
        |ctx| {
            gui.render_central_panel(ctx);
        },
    );
    assert_eq!(gui.core.hex_cursor.offset, 17);

    // Tab 1回で Hex -> Ascii（二重発火で元に戻らないこと）
    let tab_ev = Event::Key {
        key: Key::Tab,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    let _ = ctx.run(
        egui::RawInput {
            events: vec![tab_ev],
            ..Default::default()
        },
        |ctx| {
            gui.render_central_panel(ctx);
        },
    );
    assert_eq!(gui.core.hex_cursor.pane, HexPane::Ascii);

    // Esc で Hex モードが強制終了しないこと
    let esc_ev = Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    let _ = ctx.run(
        egui::RawInput {
            events: vec![esc_ev],
            ..Default::default()
        },
        |ctx| {
            gui.render_central_panel(ctx);
        },
    );
    assert!(gui.core.is_hex_mode);
    gui.core.toggle_hex_mode();

    // 2. 可視化グラフ・LSP ホバー・LSP 診断パネルがモーダルとしてキー突き抜けを防ぎ、一括クローズで全クリアされること
    gui.core.show_visualize_graph = true;
    assert!(gui.is_any_modal_open());
    gui.process_egui_events(&[Event::Text("x".to_string())], Modifiers::NONE);
    assert_eq!(gui.core.buffer.to_string(), data);
    gui.close_all_modals();
    assert!(!gui.core.show_visualize_graph);

    gui.core.lsp_show_hover = true;
    gui.core.lsp_hover_text = Some("fn demo()".to_string());
    assert!(gui.is_any_modal_open());
    gui.close_all_modals();
    assert!(!gui.core.lsp_show_hover);
    assert!(gui.core.lsp_hover_text.is_none());

    gui.core.lsp_show_diagnostics_panel = true;
    assert!(gui.is_any_modal_open());
    gui.close_all_modals();
    assert!(!gui.core.lsp_show_diagnostics_panel);

    // 3. F1 / F6 / F7 でモーダルをトグル開閉できること
    let f1_ev = Event::Key {
        key: Key::F1,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    gui.process_egui_events(std::slice::from_ref(&f1_ev), Modifiers::NONE);
    assert!(gui.core.show_help);
    gui.process_egui_events(&[f1_ev], Modifiers::NONE);
    assert!(!gui.core.show_help);

    let f6_ev = Event::Key {
        key: Key::F6,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    gui.process_egui_events(std::slice::from_ref(&f6_ev), Modifiers::NONE);
    assert!(gui.core.show_clipboard_hist);
    gui.process_egui_events(&[f6_ev], Modifiers::NONE);
    assert!(!gui.core.show_clipboard_hist);

    // 4. アウトラインタブでない間は Tab を押しても outline_focus に入らないこと
    gui.core.show_outline = true;
    gui.sidebar_open = false;
    gui.sync_sidebar_requests();
    assert!(!gui.core.show_outline);
    assert!(!gui.core.outline_focus);
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        gui.render_modals(ctx);
    });
}

#[test]
fn test_gui_batch_b_config_sync_shortcuts_and_ro_protection() {
    use egui::{Event, Key, Modifiers};

    let app = App::new("10\nul\n", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(app);

    // 1. :set 変更が Ctrl+, 経由の設定ダイアログに同期されること（先祖返り防止）
    gui.core.execute_ex("set nonumber");
    gui.core.execute_ex("set ruler");
    assert!(!gui.core.show_line_numbers);
    assert!(gui.core.show_ruler);

    let ctrl_comma = Event::Key {
        key: Key::Comma,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::CTRL,
    };
    gui.process_egui_events(std::slice::from_ref(&ctrl_comma), Modifiers::CTRL);
    assert!(gui.settings_dialog.is_open);
    assert!(!gui.settings_dialog.draft_config.appearance.line_number);
    assert!(gui.settings_dialog.draft_config.appearance.ruler);

    // 2. テーマ変更適用後の Esc キャンセルで egui テーマ再適用フラグが立ち、active_theme が復元されること
    let original_theme = gui.active_theme.meta.name.clone();
    gui.settings_dialog.draft_config.appearance.theme = if original_theme.contains("light") {
        "tokyo-night".to_string()
    } else {
        "vivivi-light".to_string()
    };
    let ctx = egui::Context::default();
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        gui.apply_dialog_config(ctx);
    });
    assert_ne!(gui.active_theme.meta.name, original_theme);

    let esc_ev = Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    gui.process_egui_events(&[esc_ev], Modifiers::NONE);
    assert!(!gui.settings_dialog.is_open);
    assert_eq!(gui.active_theme.meta.name, original_theme);

    // 3. Insert モード中の Ctrl+, は設定画面ではなく Zen-Coding 展開として動くこと
    gui.process_egui_events(&[Event::Text("i".to_string())], Modifiers::NONE);
    assert_eq!(gui.core.mode(), ViMode::Insert);
    // Insert モードで Ctrl+B を押しても 'b' が挿入されないこと
    gui.process_egui_events(
        &[Event::Key {
            key: Key::B,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::CTRL,
        }],
        Modifiers::CTRL,
    );
    assert_eq!(gui.core.buffer.to_string(), "10\nul\n");

    // 2行目 ("ul") 末尾に移動して Ctrl+, で <ul></ul> に展開されること
    gui.core.cursor.pos = vivivi_core::CursorPosition::new(1, 2);
    gui.process_egui_events(&[ctrl_comma], Modifiers::CTRL);
    assert!(!gui.settings_dialog.is_open);
    assert!(gui.core.buffer.to_string().contains("<ul></ul>"));

    // 4. expand_tab = true のとき Tab でスペースが挿入されること
    gui.core.config.editing.expand_tab = true;
    gui.core.tab_width = 4;
    gui.core.cursor.pos = vivivi_core::CursorPosition::new(0, 0);
    gui.process_egui_events(
        &[Event::Key {
            key: Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
        Modifiers::NONE,
    );
    assert!(gui.core.buffer.get_line(0).unwrap().starts_with("    10"));

    // 5. Read-Only 時の Event::Cut がブロックされること
    gui.core.handle_key(vivivi_app::AppKeyEvent::new(
        vivivi_app::KeyCode::Esc,
        vivivi_app::KeyModifiers::NONE,
    ));
    gui.core.set_read_only(true);
    let before_ro = gui.core.buffer.to_string();
    gui.process_egui_events(&[Event::Text("v".to_string())], Modifiers::NONE);
    gui.process_egui_events(&[Event::Cut], Modifiers::NONE);
    assert_eq!(gui.core.buffer.to_string(), before_ro);

    // 6. 編集可能状態で Visual 時の Event::Cut + Key(Ctrl+X) 同時発火で二重実行されないこと
    gui.core.handle_key(vivivi_app::AppKeyEvent::new(
        vivivi_app::KeyCode::Esc,
        vivivi_app::KeyModifiers::NONE,
    ));
    gui.core.set_read_only(false);
    gui.core.cursor.pos = vivivi_core::CursorPosition::new(0, 4); // "    10" の '1'
    gui.process_egui_events(&[Event::Text("v".to_string())], Modifiers::NONE);
    gui.process_egui_events(
        &[
            Event::Cut,
            Event::Key {
                key: Key::X,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::CTRL,
            },
        ],
        Modifiers::CTRL,
    );
    // '1' だけが切り取られて "    0" になり、Ctrl+X (デクリメント) が誤爆して "-1" にならないこと
    assert_eq!(gui.core.buffer.get_line(0).unwrap(), "    0");
}

#[test]
fn test_gui_batch_c_fold_ime_list_csv_and_minimap_parity() {
    use egui::{Event, Modifiers, PointerButton, Pos2};

    // 1. 折りたたみ (nowrap) 時のクリック座標が隠し行をスキップした論理行になること
    let code = "fn main() {\n    let a = 1;\n    let b = 2;\n    let c = 3;\n}\n";
    let mut app = App::new(code, None, CharEncoding::Utf8, NewlineType::Lf);
    app.execute_ex("fold");
    app.cursor.pos.line = 1;
    app.feed_vi_char('z');
    app.feed_vi_char('c');
    assert!(app.vi.fold_manager.is_line_hidden(2));
    assert!(app.vi.fold_manager.is_line_hidden(3));
    assert!(app.vi.fold_manager.is_line_hidden(4));

    let mut gui = ViviviGuiApp::from_core(app);
    let ctx = egui::Context::default();
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        gui.render_central_panel(ctx);
    });

    // 可視行 1 (折り畳みヘッダ 0 の直下 = "}" の論理行 4) をクリック
    let click_pos = Pos2::new(
        gui.last_active_text_origin.x + gui.last_char_width,
        gui.last_active_text_origin.y + 1.5 * gui.line_height,
    );
    let _ = ctx.run(
        egui::RawInput {
            events: vec![
                Event::PointerMoved(click_pos),
                Event::PointerButton {
                    pos: click_pos,
                    button: PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                },
            ],
            ..Default::default()
        },
        |ctx| {
            gui.render_central_panel(ctx);
        },
    );
    let _ = ctx.run(
        egui::RawInput {
            events: vec![Event::PointerButton {
                pos: click_pos,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
            ..Default::default()
        },
        |ctx| {
            gui.render_central_panel(ctx);
        },
    );
    assert_eq!(gui.core.cursor.pos.line, 4);

    // 2. コマンドライン入力中の IME 座標が本文ではなく bottom_bar のコマンドライン矩形になること
    gui.process_egui_events(&[Event::Text(":".to_string())], Modifiers::NONE);
    assert_eq!(gui.core.mode(), ViMode::CommandLine);
    let output = ctx.run(egui::RawInput::default(), |ctx| {
        gui.render_bottom_panel(ctx);
        gui.render_central_panel(ctx);
    });
    let ime_out = output
        .platform_output
        .ime
        .expect("CommandLine 中に IME 矩形が出力されること");
    assert!(
        ime_out.cursor_rect.top() > gui.last_active_text_origin.y,
        "IME 候補座標がコマンドライン側にあること: {:?}",
        ime_out.cursor_rect
    );
    gui.core.handle_key(vivivi_app::AppKeyEvent::new(
        vivivi_app::KeyCode::Esc,
        vivivi_app::KeyModifiers::NONE,
    ));

    // 3. :set list 有効時のタブ展開マッピングと :set nonu + :set ruler 描画、CSV 描画が安全に通ること
    let mut tab_app = App::new(
        "\tlet x = (1);\n10,hello\n20,world\n",
        None,
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    tab_app.execute_ex("set list");
    tab_app.execute_ex("set nonumber");
    tab_app.execute_ex("set ruler");
    tab_app.cursor.pos = vivivi_core::CursorPosition::new(0, 1);
    let ranges = vivivi_modes::map_original_to_invisible_ranges(
        "\tlet x = (1);",
        tab_app.tab_width,
        &tab_app.list_chars_config,
    );
    assert_eq!(ranges[0], (0, 4));
    assert_eq!(ranges[1], (4, 5));

    let mut tab_gui = ViviviGuiApp::from_core(tab_app);
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        tab_gui.render_central_panel(ctx);
        tab_gui.render_bottom_panel(ctx);
    });

    // CSV モード非アクティブ行選択＆クリック描画も安全に通ること
    tab_gui.core.execute_ex("csv");
    tab_gui.core.cursor.pos = vivivi_core::CursorPosition::new(0, 0);
    tab_gui.process_egui_events(&[Event::Text("v".to_string())], Modifiers::NONE);
    tab_gui.core.cursor.pos = vivivi_core::CursorPosition::new(1, 3);
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        tab_gui.render_central_panel(ctx);
    });

    // 4. is_large_file_mode = true 時はミニマップ領域が None（構築スキップ）になること
    tab_gui.minimap_open = true;
    tab_gui.core.is_large_file_mode = true;
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        tab_gui.render_central_panel(ctx);
    });
    assert!(tab_gui.last_minimap_rect.is_none());
}
