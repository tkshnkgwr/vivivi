//! `MANUAL_TEST_GUIDE.md` 全項目監査で発見・修正した不具合の E2E 回帰テストスイート。

use egui::{Event, ImeEvent, Key, Modifiers};
use vivivi_app::App;
use vivivi_core::{CharEncoding, NewlineType};
use vivivi_gui::ViviviGuiApp;
use vivivi_vi::ViMode;

fn run_gui_frame(gui: &mut ViviviGuiApp, ctx: &egui::Context, events: Vec<Event>) {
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
            gui.process_frame_inputs(ui.ctx());
            gui.render_top_panel(ui);
            gui.render_central_panel(ui);
            gui.render_modals(ui.ctx());
        });
        __out.textures_delta.clear();
        __out
    };
}

#[test]
fn test_e2e_wrap_ime_tab_at_col0_no_zero_div_panic() {
    let app = App::new("\thello\tworld", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(app);
    gui.core.wrap = true;
    gui.core.vi.set_mode(ViMode::Insert);
    gui.core.cursor.pos.col = 0;

    let ctx = egui::Context::default();
    // 行頭 (col == 0) かつタブ含む行で wrap + IME Preedit が入ってもゼロ除算パニックしないこと
    run_gui_frame(
        &mut gui,
        &ctx,
        vec![Event::Ime(ImeEvent::Preedit {
            text: "にほんご".to_string(),
            active_range_chars: None,
        })],
    );
    assert_eq!(gui.ime_preedit, "にほんご");
}

#[test]
fn test_e2e_visual_mode_parser_state_machine_not_bypassed() {
    // 1. Visual モード中の r + d が削除に横取りされず文字 'd' での置換になること
    let app = App::new("abc\ndef", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(app);
    for s in ["v", "l", "r", "d"] {
        gui.process_egui_events(&[Event::Text(s.to_string())], Modifiers::NONE);
    }
    assert_eq!(gui.core.buffer.to_string(), "ddc\ndef");

    // 2. Visual モード中の vi< がインデント ShiftLeft に横取りされず <> 内を選択すること
    let app2 = App::new("foo<bar>baz", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui2 = ViviviGuiApp::from_core(app2);
    gui2.core.cursor.pos.col = 5; // 'a' inside <bar>
    for s in ["v", "i", "<", "d"] {
        gui2.process_egui_events(&[Event::Text(s.to_string())], Modifiers::NONE);
    }
    assert_eq!(gui2.core.buffer.to_string(), "foo<>baz");
}

#[test]
fn test_e2e_linewise_yank_paste_and_dd_without_trailing_newline() {
    let app = App::new("line1\nline2", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(app);

    // 1. 最終行で yy → 先頭行で P しても改行なしで結合されないこと
    gui.core.cursor.pos.line = 1;
    for s in ["y", "y"] {
        gui.process_egui_events(&[Event::Text(s.to_string())], Modifiers::NONE);
    }
    gui.core.cursor.pos.line = 0;
    gui.process_egui_events(&[Event::Text("P".to_string())], Modifiers::NONE);
    assert_eq!(gui.core.buffer.to_string(), "line2\nline1\nline2");

    // 2. 最終行で p しても改行なしで結合されないこと
    gui.core.cursor.pos.line = 2;
    gui.process_egui_events(&[Event::Text("p".to_string())], Modifiers::NONE);
    assert_eq!(gui.core.buffer.to_string(), "line2\nline1\nline2\nline2");

    // 3. 最終行で dd すると手前の改行ごと消え、空行が残らないこと
    gui.core.cursor.pos.line = 3;
    for s in ["d", "d"] {
        gui.process_egui_events(&[Event::Text(s.to_string())], Modifiers::NONE);
    }
    assert_eq!(gui.core.buffer.to_string(), "line2\nline1\nline2");

    // 4. 空行で x を押しても改行が消えて次行と結合されないこと
    let app2 = App::new("\nnext", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui2 = ViviviGuiApp::from_core(app2);
    gui2.process_egui_events(&[Event::Text("x".to_string())], Modifiers::NONE);
    assert_eq!(gui2.core.buffer.to_string(), "\nnext");
}

#[test]
fn test_e2e_unnamed_wq_blocked_and_multitab_qa_no_false_e37() {
    // 1. 無題バッファで :wq を実行しても保存できず終了しないこと（データ消失防止）
    let mut app = App::new("unsaved", None, CharEncoding::Utf8, NewlineType::Lf);
    app.buffer.insert_text(7, "!");
    assert!(app.buffer.is_modified());
    app.execute_ex("wq");
    assert!(!app.should_quit);

    // 2. 複数タブ編集→切替→戻って :w → :qa で偽 E37 が出ず終了できること
    let temp_path =
        std::env::temp_dir().join(format!("vivivi_qa_sync_test_{}.txt", std::process::id()));
    std::fs::write(&temp_path, "initial").unwrap();
    let mut app2 = App::new(
        "initial",
        Some(temp_path.clone()),
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    app2.buffer.insert_text(7, "_edit");
    app2.new_tab(None);
    app2.prev_tab();
    app2.execute_ex("w");
    assert!(!app2.buffer.is_modified());
    app2.execute_ex("qa");
    assert!(app2.should_quit);
    let _ = std::fs::remove_file(&temp_path);
}

#[test]
fn test_e2e_hex_mode_colon_escape_and_dirty_preservation() {
    let app = App::new("ABCD", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(app);

    gui.core.execute_ex("hex");
    assert!(gui.core.is_hex_mode);

    // 1. Hex ペインで 1 ニブル編集
    gui.process_egui_events(&[Event::Text("5".to_string())], Modifiers::NONE);

    // 2. Hex ペインから `:` でコマンドラインへ遷移し `:text` で脱出できること
    gui.process_egui_events(&[Event::Text(":".to_string())], Modifiers::NONE);
    assert_eq!(gui.core.mode(), ViMode::CommandLine);
    for ch in ["t", "e", "x", "t"] {
        gui.process_egui_events(&[Event::Text(ch.to_string())], Modifiers::NONE);
    }
    gui.process_egui_events(
        &[Event::Key {
            key: Key::Enter,
            physical_key: Some(Key::Enter),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
        Modifiers::NONE,
    );
    assert!(!gui.core.is_hex_mode);
    // 編集フラグが維持されていること（E37 保護）
    assert!(gui.core.buffer.is_modified());
}

#[test]
fn test_e2e_trim_ro_guards_and_windows_preset_paste() {
    // 1. :trim? がバッファを変更しないこと、:2,3trim zenkaku が動作すること
    let mut app = App::new("a　\nb　\nc　", None, CharEncoding::Utf8, NewlineType::Lf);
    app.execute_ex("trim?");
    assert_eq!(app.buffer.to_string(), "a　\nb　\nc　");
    app.execute_ex("2,3trim zenkaku");
    assert_eq!(app.buffer.to_string(), "a　\nb\nc");

    // 2. Read-Only 中は :sort / :trim がブロックされること
    app.set_read_only(true);
    app.execute_ex("sort");
    assert_eq!(app.buffer.to_string(), "a　\nb\nc");

    // 3. Windows プリセット時の Normal モード Event::Paste("dd") で行削除暴走しないこと
    let app2 = App::new("keep_me\nsecond", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(app2);
    gui.core.config.keymap.preset = "windows".to_string();
    gui.process_egui_events(&[Event::Paste("dd".to_string())], Modifiers::NONE);
    assert!(gui.core.buffer.to_string().contains("keep_me"));
}

#[test]
fn test_e2e_filer_confirm_delete_esc_keeps_filer_open() {
    let app = App::new("hello", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(app);

    gui.core.execute_ex("filer");
    assert!(gui.core.show_filer);
    gui.process_egui_events(&[Event::Text("d".to_string())], Modifiers::NONE);
    assert!(gui.core.filer_confirm_delete);

    // GUI で Esc を押すと削除確認ダイアログのみキャンセルされ、ファイラー自体は開いたままになること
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
    assert!(!gui.core.filer_confirm_delete);
    assert!(gui.core.show_filer);
}

#[test]
fn test_e2e_wrap_after_goto_bottom_mouse_wheel_up_does_not_snap_back() {
    // 折り返される長い行を含む 80 行のテキストを生成
    let long_line = "abcdefghijklmnopqrstuvwxyz0123456789 ".repeat(8);
    let content = (0..80)
        .map(|i| format!("{i:02}: {long_line}"))
        .collect::<Vec<_>>()
        .join("\n");
    let app = App::new(&content, None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(app);
    let ctx = egui::Context::default();

    // 1. :se nowrap → G で最下部へ移動 → :se wrap へ切替
    gui.core.execute_ex("se nowrap");
    assert!(!gui.core.wrap);
    gui.process_egui_events(&[Event::Text("G".to_string())], Modifiers::NONE);
    assert_eq!(gui.core.cursor.pos.line, 79);
    run_gui_frame(&mut gui, &ctx, vec![]);

    gui.core.execute_ex("se wrap");
    assert!(gui.core.wrap);
    run_gui_frame(&mut gui, &ctx, vec![]);

    let editor_center = gui
        .last_editor_rect
        .expect("エディタ描画領域が算出されていること")
        .center();
    let initial_scroll = gui.core.scroll.0;
    assert!(initial_scroll > 0);

    // 2. マウスホイール上スクロール → 次フレーム描画で位置が引き戻されないこと（3 回連続で単調減少）
    let mut prev_scroll = initial_scroll;
    for _ in 0..3 {
        run_gui_frame(
            &mut gui,
            &ctx,
            vec![
                Event::PointerMoved(editor_center),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Line,
                    delta: egui::vec2(0.0, 3.0),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Wheel,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
        let after_wheel_scroll = gui.core.scroll.0;
        assert!(
            after_wheel_scroll < prev_scroll,
            "上ホイールで scroll.0 が減ること: before={prev_scroll}, after={after_wheel_scroll}"
        );

        // イベントなしの次フレーム描画でソフトラップ補正に押し戻されないこと
        run_gui_frame(&mut gui, &ctx, vec![Event::PointerMoved(editor_center)]);
        assert_eq!(
            gui.core.scroll.0, after_wheel_scroll,
            "次フレームでスクロール位置が元に戻らないこと"
        );
        prev_scroll = after_wheel_scroll;
    }

    // 3. マウスホイール下スクロールも正常に下に移動できること
    let before_down = gui.core.scroll.0;
    run_gui_frame(
        &mut gui,
        &ctx,
        vec![
            Event::PointerMoved(editor_center),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta: egui::vec2(0.0, -3.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    assert!(gui.core.scroll.0 > before_down);
}

#[test]
fn test_e2e_nowrap_horizontal_scrollbar_visibility_drag_and_wrap_toggle() {
    let long_line = "0123456789abcdefghijklmnopqrstuvwxyz".repeat(7);
    let content = format!("short\n{long_line}");
    let app = App::new(&content, None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(app);
    let ctx = egui::Context::default();

    // 1. :se wrap 時は横スクロールバーを表示しない
    gui.core.execute_ex("se wrap");
    run_gui_frame(&mut gui, &ctx, vec![]);
    assert!(gui.last_h_scrollbar_rect.is_none());

    // 2. :se nowrap 時は横スクロールバーを表示する
    gui.core.execute_ex("se nowrap");
    run_gui_frame(&mut gui, &ctx, vec![]);
    let h_sb_rect = gui
        .last_h_scrollbar_rect
        .expect(":se nowrap 時は last_h_scrollbar_rect が記録されること");
    assert!(h_sb_rect.height() >= 10.0);
    assert_eq!(gui.core.cursor.pos.line, 0);
    assert_eq!(gui.core.cursor.pos.col, 0);

    // 3. 短い行にカーソルがあるまま横スクロールバー右端付近をクリックして右スクロール
    let click_pos = egui::pos2(h_sb_rect.right() - 20.0, h_sb_rect.center().y);
    run_gui_frame(
        &mut gui,
        &ctx,
        vec![
            Event::PointerMoved(click_pos),
            Event::PointerButton {
                pos: click_pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
            Event::PointerButton {
                pos: click_pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    let scrolled_col = gui.core.scroll.1;
    assert!(
        scrolled_col > 0,
        "横スクロールバー右端クリックで scroll.1 > 0 になること: {scrolled_col}"
    );

    // 4. 次フレーム描画でも adjust_scroll に引き戻されず手動横スクロール位置が維持される
    run_gui_frame(&mut gui, &ctx, vec![]);
    assert_eq!(gui.core.scroll.1, scrolled_col);

    // 5. :se wrap に戻すと横スクロールバーが消え、scroll.1 も 0 に戻る
    gui.core.execute_ex("se wrap");
    run_gui_frame(&mut gui, &ctx, vec![]);
    assert!(gui.last_h_scrollbar_rect.is_none());
    assert_eq!(gui.core.scroll.1, 0);
}
