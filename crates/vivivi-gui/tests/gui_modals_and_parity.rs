//! `vivivi-gui` モーダルウィンドウ・Hex/LSP/Tree-sitter・TUI/GUIパリティ統合テスト。
//!
//! ヘルプ・Markdownプレビュー・印刷プレビュー・外部コマンドダイアログ・ファイラー・Hex・LSP・
//! 折り畳み・CSV・IME座標の TUI/GUI 一貫性を検証します。

use egui::{Event, Key, Modifiers, Pos2};
use vivivi_app::App;
use vivivi_core::{CharEncoding, NewlineType};
use vivivi_gui::ViviviGuiApp;
use vivivi_vi::ViMode;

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
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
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
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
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
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: Modifiers::NONE,
        }],
        Modifiers::NONE,
    );
    assert!(gui.core.scroll.0 > scrolled_pos);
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
        let _ = {
            let mut __out = ctx.run_ui(raw_input, |ui| {
                let ctx = &ui.ctx().clone();
                gui.render_modals(ctx);
            });
            __out.textures_delta.clear();
            __out
        };
    }

    let rect = ctx
        .memory(|mem| mem.area_rect(egui::Id::unique("vivivi_help_modal_v3")))
        .expect("ヘルプモーダルの矩形が取得できること");
    assert!(
        rect.width() >= 1200.0,
        "ヘルプモーダル幅が従来の 620px の約2倍（1240px 基準）であること: width={}",
        rect.width()
    );
    assert!(
        rect.height() >= 750.0,
        "ヘルプ／Markdownプレビューモーダル高さが 900px 画面で十分大きく確保されること: height={}",
        rect.height()
    );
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
    let _ = {
        let mut __out = ctx.run_ui(raw_input, |ui| {
            let ctx = &ui.ctx().clone();
            gui.render_modals(ctx);
        });
        __out.textures_delta.clear();
        __out
    };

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
    let _ = {
        let mut __out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let ctx = &ui.ctx().clone();
            gui.render_modals(ctx);
        });
        __out.textures_delta.clear();
        __out
    };

    gui.process_egui_events(&[Event::Text("m".to_string())], Modifiers::NONE);
    assert!(!gui.core.help_markdown_preview);
    let _ = {
        let mut __out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let ctx = &ui.ctx().clone();
            gui.render_modals(ctx);
        });
        __out.textures_delta.clear();
        __out
    };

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
fn test_gui_and_tui_mdp_scroll_reaches_very_bottom_in_short_window() {
    use egui::{Event, Modifiers};
    use vivivi_app::tui::ui::help::render_markdown_preview_lines;

    // 見出し・コードブロック・テーブルを多く含み、プレビュー展開後の高さ/行数が
    // 生 Markdown 行数より大きく膨らむドキュメントを作成
    let mut md_parts = Vec::new();
    for i in 1..=12 {
        md_parts.push(format!("# セクション {i}"));
        md_parts.push(format!("## サブ見出し {i}"));
        md_parts.push("```rust".to_string());
        md_parts.push(format!("let x = {i};"));
        md_parts.push("```".to_string());
        md_parts.push("| ColA | ColB |".to_string());
        md_parts.push("| --- | --- |".to_string());
        md_parts.push(format!("| A{i} | B{i} |"));
    }
    md_parts.push("FINAL_BOTTOM_MARKER_LINE".to_string());
    let md_text = md_parts.join("\n");

    // 1. TUI 側: :mdp で展開後行数まで G キーで到達できること
    let mut tui_app = App::new(
        &md_text,
        Some(std::path::PathBuf::from("long_doc.md")),
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    tui_app.execute_ex("mdp");
    assert!(tui_app.show_help);
    let raw_last = tui_app.help_lines.len().saturating_sub(1);
    let rendered_last = render_markdown_preview_lines(&tui_app.help_lines, 80)
        .len()
        .saturating_sub(1);
    assert!(
        rendered_last > raw_last,
        "テーブル・コード枠で展開後行数が元行数より増える前提"
    );
    assert_eq!(tui_app.effective_help_max_scroll(), rendered_last);

    // 2. GUI 側: 縦の小さいウィンドウ (800x480) で描画し、実測高さベースの最大スクロールで末尾まで到達できること
    let mut gui = ViviviGuiApp::from_core(tui_app);
    let ctx = egui::Context::default();
    let run_frame = |gui: &mut ViviviGuiApp| {
        let raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 480.0),
            )),
            ..Default::default()
        };
        let mut out = ctx.run_ui(raw, |ctx| {
            gui.render_modals(ctx);
        });
        out.textures_delta.clear();
    };

    run_frame(&mut gui);
    run_frame(&mut gui);

    let measured_max = gui
        .core
        .help_max_scroll
        .expect("GUI 描画後に実測最大スクロール行数が設定されるべき");
    assert!(
        measured_max > 0,
        "縦の小さい初期ウィンドウではスクロール可能であるべき"
    );

    // G キー (末尾ジャンプ) で実測最大スクロール位置まで移動し、次フレームで切り詰められないこと
    gui.process_egui_events(&[Event::Text("G".to_string())], Modifiers::SHIFT);
    assert_eq!(gui.core.help_scroll, measured_max);
    run_frame(&mut gui);
    run_frame(&mut gui);
    assert!(
        gui.core.help_scroll + 1 >= measured_max,
        "末尾到達後に生行数上限で押し戻されないこと (scroll={}, max={})",
        gui.core.help_scroll,
        measured_max
    );
}

#[test]
fn test_gui_preview_modal_keyboard_scroll_and_pdf_export() {
    use egui::{Event, Modifiers};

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
    let _ = {
        let mut __out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let ctx = &ui.ctx().clone();
            gui.render_modals(ctx);
        });
        __out.textures_delta.clear();
        __out
    };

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
    let _ = {
        let mut __out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let ctx = &ui.ctx().clone();
            gui.render_modals(ctx);
        });
        __out.textures_delta.clear();
        __out
    };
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
    let _ = {
        let mut __out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let ctx = &ui.ctx().clone();
            gui.render_modals(ctx);
        });
        __out.textures_delta.clear();
        __out
    };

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
    let _ = {
        let mut __out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let ctx = &ui.ctx().clone();
            gui.render_modals(ctx);
        });
        __out.textures_delta.clear();
        __out
    };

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
    use egui::{Event, Modifiers};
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
    let _ = {
        let mut __out = ctx.run_ui(egui::RawInput::default(), |ui| {
            gui.render_central_panel(ui);
        });
        __out.textures_delta.clear();
        __out
    };

    // 右矢印1回で offset 0 -> 1（二重発火して 2 にならないこと）
    let right_ev = Event::Key {
        key: Key::ArrowRight,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    let _ = {
        let mut __out = ctx.run_ui(
            egui::RawInput {
                events: vec![right_ev],
                ..Default::default()
            },
            |ui| {
                gui.render_central_panel(ui);
            },
        );
        __out.textures_delta.clear();
        __out
    };
    assert_eq!(gui.core.hex_cursor.offset, 1);

    // 下矢印1回で offset 1 -> 17（二重発火して 33 にならないこと）
    let down_ev = Event::Key {
        key: Key::ArrowDown,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    let _ = {
        let mut __out = ctx.run_ui(
            egui::RawInput {
                events: vec![down_ev],
                ..Default::default()
            },
            |ui| {
                gui.render_central_panel(ui);
            },
        );
        __out.textures_delta.clear();
        __out
    };
    assert_eq!(gui.core.hex_cursor.offset, 17);

    // Tab 1回で Hex -> Ascii（二重発火で元に戻らないこと）
    let tab_ev = Event::Key {
        key: Key::Tab,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    let _ = {
        let mut __out = ctx.run_ui(
            egui::RawInput {
                events: vec![tab_ev],
                ..Default::default()
            },
            |ui| {
                gui.render_central_panel(ui);
            },
        );
        __out.textures_delta.clear();
        __out
    };
    assert_eq!(gui.core.hex_cursor.pane, HexPane::Ascii);

    // Esc で Hex モードが強制終了しないこと
    let esc_ev = Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    let _ = {
        let mut __out = ctx.run_ui(
            egui::RawInput {
                events: vec![esc_ev],
                ..Default::default()
            },
            |ui| {
                gui.render_central_panel(ui);
            },
        );
        __out.textures_delta.clear();
        __out
    };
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
    let _ = {
        let mut __out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let ctx = &ui.ctx().clone();
            gui.render_modals(ctx);
        });
        __out.textures_delta.clear();
        __out
    };
}

#[test]
fn test_gui_batch_b_config_sync_shortcuts_and_ro_protection() {
    use egui::{Event, Modifiers};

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
    let _ = {
        let mut __out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let ctx = &ui.ctx().clone();
            gui.apply_dialog_config(ctx);
        });
        __out.textures_delta.clear();
        __out
    };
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
    let _ = {
        let mut __out = ctx.run_ui(egui::RawInput::default(), |ui| {
            gui.render_central_panel(ui);
        });
        __out.textures_delta.clear();
        __out
    };

    // 可視行 1 (折り畳みヘッダ 0 の直下 = "}" の論理行 4) をクリック
    let click_pos = Pos2::new(
        gui.last_active_text_origin.x + gui.last_char_width,
        gui.last_active_text_origin.y + 1.5 * gui.line_height,
    );
    let _ = {
        let mut __out = ctx.run_ui(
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
            |ui| {
                gui.render_central_panel(ui);
            },
        );
        __out.textures_delta.clear();
        __out
    };
    let _ = {
        let mut __out = ctx.run_ui(
            egui::RawInput {
                events: vec![Event::PointerButton {
                    pos: click_pos,
                    button: PointerButton::Primary,
                    pressed: false,
                    modifiers: Modifiers::NONE,
                }],
                ..Default::default()
            },
            |ui| {
                gui.render_central_panel(ui);
            },
        );
        __out.textures_delta.clear();
        __out
    };
    assert_eq!(gui.core.cursor.pos.line, 4);

    // 2. コマンドライン入力中の IME 座標が本文ではなく bottom_bar のコマンドライン矩形になること
    gui.process_egui_events(&[Event::Text(":".to_string())], Modifiers::NONE);
    assert_eq!(gui.core.mode(), ViMode::CommandLine);
    let output = {
        let mut __out = ctx.run_ui(egui::RawInput::default(), |ui| {
            gui.render_bottom_panel(ui);
            gui.render_central_panel(ui);
        });
        __out.textures_delta.clear();
        __out
    };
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
    let _ = {
        let mut __out = ctx.run_ui(egui::RawInput::default(), |ui| {
            tab_gui.render_central_panel(ui);
            tab_gui.render_bottom_panel(ui);
        });
        __out.textures_delta.clear();
        __out
    };

    // CSV モード非アクティブ行選択＆クリック描画も安全に通ること
    tab_gui.core.execute_ex("csv");
    tab_gui.core.cursor.pos = vivivi_core::CursorPosition::new(0, 0);
    tab_gui.process_egui_events(&[Event::Text("v".to_string())], Modifiers::NONE);
    tab_gui.core.cursor.pos = vivivi_core::CursorPosition::new(1, 3);
    let _ = {
        let mut __out = ctx.run_ui(egui::RawInput::default(), |ui| {
            tab_gui.render_central_panel(ui);
        });
        __out.textures_delta.clear();
        __out
    };

    // 4. is_large_file_mode = true 時はミニマップ領域が None（構築スキップ）になること
    tab_gui.minimap_open = true;
    tab_gui.core.is_large_file_mode = true;
    let _ = {
        let mut __out = ctx.run_ui(egui::RawInput::default(), |ui| {
            tab_gui.render_central_panel(ui);
        });
        __out.textures_delta.clear();
        __out
    };
    assert!(tab_gui.last_minimap_rect.is_none());
}

/// GUI 固有の IME ガード・JIS キー変換・IME 自動復元設定のデフォルト値を検証する。
#[test]
fn test_gui_ime_guards_jis_keys_and_auto_restore_config() {
    use egui::ImeEvent;
    use vivivi_app::{KeyCode, KeyModifiers};
    use vivivi_gui::egui_key_to_app_key;

    let app = App::new("hello", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(app);

    // 1. ime_auto_restore のデフォルト値が true であること
    assert!(gui.core.config.appearance.gui.ime_auto_restore);

    // 2. IME 変換中（ime_preedit 非空）に F6 / F7 / Tab を押してもモーダルが開かず文字も貫通しないこと
    gui.process_egui_events(&[Event::Text("i".to_string())], Modifiers::NONE);
    assert_eq!(gui.core.mode(), ViMode::Insert);
    gui.process_egui_events(
        &[Event::Ime(ImeEvent::Preedit {
            text: "にほんご".to_string(),
            active_range_chars: None,
        })],
        Modifiers::NONE,
    );
    assert_eq!(gui.ime_preedit, "にほんご");

    let key_event = |key: Key| Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    gui.process_egui_events(
        &[key_event(Key::F6), key_event(Key::F7), key_event(Key::Tab)],
        Modifiers::NONE,
    );
    assert!(!gui.is_any_modal_open());
    assert!(!gui.core.show_clipboard_hist);
    assert_eq!(gui.core.buffer.to_string(), "hello");

    // 3. ImeEvent::Commit と同一フレーム内に Key::Enter が来ても不要な改行が挿入されないこと
    let lines_before = gui.core.buffer.line_count();
    gui.process_egui_events(
        &[
            Event::Ime(ImeEvent::Commit("日本語".to_string())),
            key_event(Key::Enter),
        ],
        Modifiers::NONE,
    );
    assert!(gui.ime_preedit.is_empty());
    assert_eq!(gui.core.buffer.line_count(), lines_before);
    assert_eq!(gui.core.buffer.to_string(), "日本語hello");

    // 4. Event::WindowFocused(false) で ime_preedit がクリアされること
    gui.process_egui_events(
        &[Event::Ime(ImeEvent::Preedit {
            text: "へんかん".to_string(),
            active_range_chars: None,
        })],
        Modifiers::NONE,
    );
    assert!(!gui.ime_preedit.is_empty());
    gui.process_egui_events(&[Event::WindowFocused(false)], Modifiers::NONE);
    assert!(gui.ime_preedit.is_empty());

    // 5. egui_key_to_app_key で Key::Num6 + SHIFT が '^' に誤変換されないこと（CONTROL 時のみ '^'）
    assert!(egui_key_to_app_key(Key::Num6, Modifiers::SHIFT).is_none());
    let alt_shift_6 = egui_key_to_app_key(Key::Num6, Modifiers::ALT | Modifiers::SHIFT)
        .expect("Alt+Shift+6 は変換されること");
    assert_eq!(alt_shift_6.code, KeyCode::Char('6'));
    let ctrl_6 =
        egui_key_to_app_key(Key::Num6, Modifiers::CTRL).expect("Ctrl+6 は '^' に変換されること");
    assert_eq!(ctrl_6.code, KeyCode::Char('^'));
    assert!(ctrl_6.modifiers.contains(KeyModifiers::CONTROL));
}

#[test]
fn test_gui_save_as_modal_changes_encoding_and_newline() {
    use egui::{Event, Key, Modifiers};

    let tmp_dir = std::env::temp_dir().join(format!("vivivi_save_as_e2e_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp_dir);
    let out_sjis = tmp_dir.join("saved_sjis_crlf.txt");
    let out_utf8bom = tmp_dir.join("saved_utf8bom_cr.txt");
    let _ = std::fs::remove_file(&out_sjis);
    let _ = std::fs::remove_file(&out_utf8bom);

    let core = App::new(
        "こんにちは\n世界",
        None,
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    let mut gui = ViviviGuiApp::from_core(core);
    gui.current_dir = tmp_dir.clone();

    // 1. Ctrl+Shift+S で「名前を付けて保存」モーダルが開くこと
    let ctrl_shift = Modifiers {
        ctrl: true,
        shift: true,
        ..Default::default()
    };
    gui.process_egui_events(
        &[Event::Key {
            key: Key::S,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: ctrl_shift,
        }],
        ctrl_shift,
    );
    assert!(gui.save_as_dialog.open);
    assert!(gui.is_any_modal_open());
    assert_eq!(gui.save_as_dialog.encoding, CharEncoding::Utf8);
    assert_eq!(gui.save_as_dialog.newline, NewlineType::Lf);

    // 2. モーダル描画が安全に行われ、Shift_JIS + CRLF へ変更して保存できること
    let ctx = egui::Context::default();
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1024.0, 768.0),
            )),
            ..Default::default()
        },
        |ui| {
            gui.render_modals(ui.ctx());
        },
    );
    out.textures_delta.clear();

    gui.save_as_dialog.path_input = out_sjis.to_string_lossy().into_owned();
    gui.save_as_dialog.encoding = CharEncoding::ShiftJis;
    gui.save_as_dialog.newline = NewlineType::Crlf;
    assert!(gui.execute_save_as_from_dialog());
    assert!(!gui.save_as_dialog.open);
    assert_eq!(gui.core.file_path.as_deref(), Some(out_sjis.as_path()));
    assert_eq!(gui.core.encoding, CharEncoding::ShiftJis);
    assert_eq!(gui.core.newline, NewlineType::Crlf);

    let bytes_sjis = std::fs::read(&out_sjis).expect("Shift_JIS ファイルが保存されているべき");
    let expected_sjis = vivivi_core::encode_text(
        "こんにちは\n世界",
        CharEncoding::ShiftJis,
        NewlineType::Crlf,
    );
    assert_eq!(bytes_sjis, expected_sjis);

    // 3. 続けて UTF-8 (BOM) + CR で別名保存できること
    gui.open_save_as_dialog();
    assert_eq!(gui.save_as_dialog.encoding, CharEncoding::ShiftJis);
    assert_eq!(gui.save_as_dialog.newline, NewlineType::Crlf);
    gui.save_as_dialog.path_input = out_utf8bom.to_string_lossy().into_owned();
    gui.save_as_dialog.encoding = CharEncoding::Utf8Bom;
    gui.save_as_dialog.newline = NewlineType::Cr;
    assert!(gui.execute_save_as_from_dialog());

    let bytes_bom = std::fs::read(&out_utf8bom).expect("UTF-8 BOM ファイルが保存されているべき");
    assert!(bytes_bom.starts_with(&[0xEF, 0xBB, 0xBF]));
    assert!(bytes_bom.contains(&b'\r') && !bytes_bom.contains(&b'\n'));

    let _ = std::fs::remove_dir_all(&tmp_dir);
}

/// 回帰テスト: 2ペイン・ファイラーでカーソル移動を繰り返してもウィンドウサイズが肥大化しないこと。
#[test]
fn test_gui_filer_window_size_does_not_grow_on_cursor_move() {
    let tmp_dir =
        std::env::temp_dir().join(format!("vivivi_gui_filer_size_reg_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp_dir);
    std::fs::create_dir_all(&tmp_dir).expect("一時ディレクトリ作成");
    for i in 0..25 {
        std::fs::write(tmp_dir.join(format!("item_{i:02}.txt")), "x").expect("ファイル作成");
    }

    let mut core = App::new("hello\n", None, CharEncoding::Utf8, NewlineType::Lf);
    core.open_filer(Some(&tmp_dir));
    assert!(core.show_filer);

    let mut gui = ViviviGuiApp::from_core(core);
    let ctx = egui::Context::default();
    let run_frame = |gui: &mut ViviviGuiApp| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(1280.0, 800.0),
                )),
                ..Default::default()
            },
            |ui| {
                gui.render_modals(ui.ctx());
            },
        );
        out.textures_delta.clear();
    };

    // 初期レイアウトを安定させる
    run_frame(&mut gui);
    run_frame(&mut gui);

    let filer_window_id = egui::Id::unique("vivivi_filer_modal");
    let initial_rect = ctx
        .memory(|m| m.area_rect(filer_window_id))
        .expect("ファイラーウィンドウの矩形が取得できるべき");

    // カーソル移動を 15 回繰り返して毎フレーム再描画
    for _ in 0..15 {
        gui.process_egui_events(&[Event::Text("j".to_string())], Modifiers::NONE);
        run_frame(&mut gui);
    }

    let final_rect = ctx
        .memory(|m| m.area_rect(filer_window_id))
        .expect("カーソル移動後もファイラーウィンドウの矩形が取得できるべき");

    assert!(
        (final_rect.width() - initial_rect.width()).abs() < 1.0,
        "カーソル移動でファイラー幅が拡大してはいけない: initial={}, final={}",
        initial_rect.width(),
        final_rect.width()
    );
    assert!(
        (final_rect.height() - initial_rect.height()).abs() < 1.0,
        "カーソル移動でファイラー高さが拡大してはいけない: initial={}, final={}",
        initial_rect.height(),
        final_rect.height()
    );

    let _ = std::fs::remove_dir_all(&tmp_dir);
}
