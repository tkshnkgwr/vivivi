//! ivivi-gui ミニマップ・3レーン Overview Ruler・Zed 風 Git 統合・アイコンテーマ統合テスト。

use egui::{Event, Modifiers, Pos2};
use vivivi_app::App;
use vivivi_core::{CharEncoding, NewlineType};
use vivivi_gui::{SidebarTab, ViviviGuiApp};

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
    let _ = {
        let mut __out = ctx_short.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(800.0, 600.0),
                )),
                ..Default::default()
            },
            |ui| short_gui.render_central_panel(ui),
        );
        __out.textures_delta.clear();
        __out
    };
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
        let _ = {
            let mut __out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        Pos2::ZERO,
                        egui::vec2(800.0, 600.0),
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

/// シナリオ 21: Files ツリーのファイル行を右クリックしてコンテキストメニューから「新しいタブで開く」を実行できること。
#[test]
fn test_gui_sidebar_files_context_menu_open_in_new_tab() {
    let temp_dir = std::env::temp_dir().join(format!(
        "vivivi_gui_tree_ctx_menu_test_{}",
        std::process::id()
    ));
    let first_file = temp_dir.join("a_first.txt");
    let second_file = temp_dir.join("b_second.txt");
    let _ = std::fs::remove_dir_all(&temp_dir);
    std::fs::create_dir_all(&temp_dir).expect("一時テストディレクトリの作成に失敗");
    std::fs::write(&first_file, "first content\n").expect("1つ目のファイル書込に失敗");
    std::fs::write(&second_file, "second content\n").expect("2つ目のファイル書込に失敗");

    let mut core = App::new("", None, CharEncoding::Utf8, NewlineType::Lf);
    core.open_file(first_file.clone())
        .expect("1つ目のファイル読込に失敗");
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
    assert_eq!(gui.core.tabs.len(), 1);
    assert_eq!(gui.core.file_path.as_ref(), Some(&first_file));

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
        let mut out = ctx.run_ui(raw_input, |ui| {
            gui.render_sidebar(ui);
        });
        out.textures_delta.clear();
        out
    };

    // 初回描画
    let _ = run_frame(&mut gui, vec![]);

    // 最初の行 (`..`) の中央 Y 座標を特定
    let hover_x = 120.0;
    let mut first_row_y = None;
    for y_px in 40..220 {
        let y = y_px as f32;
        let out = run_frame(&mut gui, vec![Event::PointerMoved(egui::pos2(hover_x, y))]);
        if out.platform_output.cursor_icon == egui::CursorIcon::PointingHand {
            first_row_y = Some(y + 11.0);
            break;
        }
    }
    let up_y = first_row_y.expect("`..` 行の位置を特定できるべき");

    // `..` の 1 行下 (+22px) が `a_first.txt`、2 行下 (+44px) が `b_second.txt`
    let second_pos = egui::pos2(hover_x, up_y + 44.0);

    // 1. `b_second.txt` を右クリックしてコンテキストメニューを開く
    let _ = run_frame(
        &mut gui,
        vec![
            Event::PointerMoved(second_pos),
            Event::PointerButton {
                pos: second_pos,
                button: egui::PointerButton::Secondary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    let _ = run_frame(
        &mut gui,
        vec![Event::PointerButton {
            pos: second_pos,
            button: egui::PointerButton::Secondary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    );

    // ポップアップを描画させる
    let _ = run_frame(&mut gui, vec![]);

    // 2. コンテキストメニュー先頭の「📑 新しいタブで開く」をクリック
    let menu_item_pos = egui::pos2(second_pos.x + 30.0, second_pos.y + 14.0);
    let _ = run_frame(
        &mut gui,
        vec![
            Event::PointerMoved(menu_item_pos),
            Event::PointerButton {
                pos: menu_item_pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    let _ = run_frame(
        &mut gui,
        vec![Event::PointerButton {
            pos: menu_item_pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    );

    // 3. 新しいタブが追加され、1つ目のタブを維持しつつ 2つ目のタブで `b_second.txt` が開かれたことを検証
    assert_eq!(
        gui.core.tabs.len(),
        2,
        "右クリック「新しいタブで開く」でタブ数が 2 に増えるべき"
    );
    assert_eq!(gui.core.active_tab, 1);
    assert_eq!(gui.core.file_path.as_ref(), Some(&second_file));
    assert_eq!(gui.core.buffer.to_string(), "second content\n");
    assert_eq!(gui.core.tabs[0].file_path.as_ref(), Some(&first_file));

    let _ = std::fs::remove_dir_all(&temp_dir);
}

/// シナリオ 22: GUI ステータスバーのアップデート通知（Failed / Checking / ReadyToApply）描画と未保存再起動ガード。
#[test]
fn test_gui_update_status_badges_and_unsaved_restart_guard() {
    let mut core = App::new("initial\n", None, CharEncoding::Utf8, NewlineType::Lf);
    core.buffer.insert_text(0, "dirty ");
    assert!(core.has_any_unsaved_changes());

    let mut gui = ViviviGuiApp::from_core(core);
    let status_handle = gui.core.update_manager.status_handle();

    // 1. Failed 状態の描画とポーリング通知
    gui.core
        .update_notify_enabled
        .store(true, std::sync::atomic::Ordering::Relaxed);
    *status_handle.lock().unwrap() =
        moult_update::UpdateStatus::Failed("network timeout".to_string());
    assert!(gui.core.poll_update_status());
    assert!(
        gui.core
            .status_message
            .as_deref()
            .is_some_and(|m| m.contains("network timeout")),
        "手動更新失敗時は status_message に詳細が表示されるべき: {:?}",
        gui.core.status_message
    );

    let ctx = egui::Context::default();
    let render_bottom = |gui: &mut ViviviGuiApp| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(1280.0, 800.0),
                )),
                ..Default::default()
            },
            |ui| {
                gui.render_bottom_panel(ui);
            },
        );
        out.textures_delta.clear();
    };
    render_bottom(&mut gui);

    // 2. Checking 状態の描画
    *status_handle.lock().unwrap() = moult_update::UpdateStatus::Checking;
    render_bottom(&mut gui);

    // 3. ReadyToApply 状態でも未保存変更がある場合は apply_update_and_restart が E37 で安全に拒否される
    *status_handle.lock().unwrap() = moult_update::UpdateStatus::ReadyToApply {
        release: moult_update::ReleaseInfo {
            version: "9.9.9".to_string(),
            tag_name: "v9.9.9".to_string(),
            name: "v9.9.9".to_string(),
            body: String::new(),
            html_url: "https://example.invalid".to_string(),
            assets: vec![],
            published_at: None,
        },
        staging_dir: std::env::temp_dir(),
    };
    render_bottom(&mut gui);
    let err = gui
        .core
        .apply_update_and_restart()
        .expect_err("未保存変更がある場合は再起動が拒否されるべき");
    assert!(
        err.contains("E37"),
        "未保存再起動ガードは E37 を返すべき: {err}"
    );
}

/// シナリオ 23: GUI 全体での Zed 風 Git 統合（ツリー色分け・タブ色分け・ステータスバー・ガター Diff・Hunk ポップアップ）描画検証。
#[test]
fn test_gui_zed_git_integration_rendering_and_hunk_modal() {
    let mut core = App::new(
        "line1\nline2_modified\nline3\nline4_added\n",
        Some(std::path::PathBuf::from("demo.rs")),
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    let mut statuses = std::collections::HashMap::new();
    let demo_path = std::path::PathBuf::from("demo.rs");
    statuses.insert(
        vivivi_modes::normalize_git_path(&demo_path),
        vivivi_modes::GitFileStatus::Modified,
    );
    core.git_snapshot = Some(vivivi_modes::GitRepoSnapshot {
        repo_root: std::env::current_dir().unwrap(),
        branch: "feature/git-ui".to_string(),
        file_statuses: statuses,
        ignored_paths: std::collections::HashSet::new(),
        dirty_dirs: std::collections::HashSet::new(),
        total_added_lines: 2,
        total_deleted_lines: 1,
    });
    core.git_head_lines = Some(vec![
        "line1".to_string(),
        "line2".to_string(),
        "line3".to_string(),
    ]);
    core.recompute_git_diff();
    assert_eq!(core.git_hunks.len(), 2);
    core.open_git_hunk_popup();
    assert!(core.show_git_hunk_popup);

    let mut gui = ViviviGuiApp::from_core(core);
    assert!(gui.is_any_modal_open());

    let ctx = egui::Context::default();
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(1280.0, 800.0),
            )),
            ..Default::default()
        },
        |ui| {
            gui.render_top_panel(ui);
            gui.render_bottom_panel(ui);
            gui.render_sidebar(ui);
            gui.render_central_panel(ui);
            gui.render_modals(ui.ctx());
        },
    );
    out.textures_delta.clear();

    gui.close_all_modals();
    assert!(!gui.core.show_git_hunk_popup);
}

/// シナリオ 24: Minimap と右端縦スクロールバー（Overview Ruler）への Git 差分表示およびクリック連動スクロール検証。
#[test]
fn test_gui_minimap_and_vertical_scrollbar_git_diff_overview() {
    let mut head_lines: Vec<String> = (1..=120).map(|i| format!("line {i}")).collect();
    let mut current_lines = head_lines.clone();
    // 10行目を変更、60行目付近に追加、100行目を削除
    current_lines[9] = "line 10 modified".to_string();
    current_lines.insert(60, "line 60.5 added".to_string());
    current_lines.remove(100);
    let content = format!("{}\n", current_lines.join("\n"));

    let mut core = App::new(
        &content,
        Some(std::path::PathBuf::from("overview_demo.rs")),
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    core.git_head_lines = Some(std::mem::take(&mut head_lines));
    core.recompute_git_diff();
    assert!(
        core.git_hunks.len() >= 3,
        "変更・追加・削除の3ハンクが検出されるべき: {}",
        core.git_hunks.len()
    );

    let mut gui = ViviviGuiApp::from_core(core);
    gui.minimap_open = true;
    gui.core.config.appearance.gui.show_minimap = true;

    let ctx = egui::Context::default();
    let run_canvas = |gui: &mut ViviviGuiApp, events: Vec<egui::Event>| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(1000.0, 480.0),
                )),
                events,
                ..Default::default()
            },
            |ui| {
                gui.render_central_panel(ui);
            },
        );
        out.textures_delta.clear();
    };

    // 1. Minimap ON 時: Minimap と縦スクロールバーの両方が右端に配置されること
    run_canvas(&mut gui, vec![]);
    let mm_rect = gui
        .last_minimap_rect
        .expect("Minimap ON 時は last_minimap_rect が記録されるべき");
    let sb_rect = gui
        .last_scrollbar_rect
        .expect("last_scrollbar_rect が記録されるべき");
    assert!(sb_rect.left() >= mm_rect.right() - 0.5);
    assert!(sb_rect.width() >= 10.0);

    // 2. Minimap OFF 時でも縦スクロールバー（Overview Ruler）が常設され、下部クリックでスクロールすること
    gui.minimap_open = false;
    gui.core.config.appearance.gui.show_minimap = false;
    run_canvas(&mut gui, vec![]);
    assert!(gui.last_minimap_rect.is_none());
    let sb_rect_off = gui
        .last_scrollbar_rect
        .expect("Minimap OFF 時も縦スクロールバーが描画されるべき");
    assert_eq!(gui.core.scroll.0, 0);

    let click_pos = Pos2::new(sb_rect_off.center().x, sb_rect_off.bottom() - 24.0);
    run_canvas(
        &mut gui,
        vec![
            egui::Event::PointerMoved(click_pos),
            egui::Event::PointerButton {
                pos: click_pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    run_canvas(
        &mut gui,
        vec![egui::Event::PointerButton {
            pos: click_pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    assert!(
        gui.core.scroll.0 > 20,
        "スクロールバー下部クリックで下方向へスクロールするべき: scroll={}",
        gui.core.scroll.0
    );
}

/// シナリオ 25: Overview Ruler（縦スクロールバー＆Minimap）の検索ヒット・ブックマーク・LSP診断マーカー統合検証。
#[test]
fn test_gui_overview_ruler_search_bookmarks_and_lsp_diagnostics() {
    let lines: Vec<String> = (0..60)
        .map(|i| {
            if i == 5 || i == 25 || i == 50 {
                format!("line {i}: needle_token")
            } else {
                format!("line {i}: normal text")
            }
        })
        .collect();
    let content = format!("{}\n", lines.join("\n"));
    let file_path = std::path::PathBuf::from("ruler_multi_demo.rs");

    let mut core = App::new(
        &content,
        Some(file_path.clone()),
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    // 1. 検索を実行してハイライト有効化
    core.feed_vi_char('/');
    for ch in "needle_token\n".chars() {
        core.feed_vi_char(ch);
    }
    assert!(core.active_search_regex().is_some());

    // 2. ブックマーク（Vi マーク 'a'）を 15 行目へ設定
    core.vi.marks.insert(
        'a',
        (
            String::new(),
            vivivi_core::CursorPosition { line: 15, col: 0 },
        ),
    );

    // 3. LSP 診断（エラー・警告）を登録
    let mut lsp_mgr = vivivi_modes::LspManager::default();
    let uri = vivivi_app::tui::app::path_to_file_uri(&file_path);
    lsp_mgr.set_diagnostics(
        uri,
        vec![
            vivivi_modes::LspDiagnostic {
                range: vivivi_modes::LspRange {
                    start: vivivi_modes::LspPosition {
                        line: 10,
                        character: 0,
                    },
                    end: vivivi_modes::LspPosition {
                        line: 10,
                        character: 5,
                    },
                },
                severity: Some(vivivi_modes::DiagnosticSeverity::Error),
                source: Some("rustc".to_string()),
                message: "simulated error".to_string(),
            },
            vivivi_modes::LspDiagnostic {
                range: vivivi_modes::LspRange {
                    start: vivivi_modes::LspPosition {
                        line: 30,
                        character: 0,
                    },
                    end: vivivi_modes::LspPosition {
                        line: 30,
                        character: 5,
                    },
                },
                severity: Some(vivivi_modes::DiagnosticSeverity::Warning),
                source: Some("clippy".to_string()),
                message: "simulated warning".to_string(),
            },
        ],
    );
    core.lsp_manager = Some(lsp_mgr);

    let mut gui = ViviviGuiApp::from_core(core);
    gui.minimap_open = true;
    gui.core.config.appearance.gui.show_minimap = true;

    let ctx = egui::Context::default();
    let run_frame = |gui: &mut ViviviGuiApp| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(1000.0, 500.0),
                )),
                ..Default::default()
            },
            |ui| {
                gui.render_central_panel(ui);
            },
        );
        out.textures_delta.clear();
    };

    run_frame(&mut gui);
    let sb_rect = gui
        .last_scrollbar_rect
        .expect("3レーン縦スクロールバー矩形が記録されるべき");
    assert!(sb_rect.width() >= 14.0);

    // :noh でハイライトを消すと再描画時に安全にクリアされること
    gui.core.execute_ex("noh");
    assert!(gui.core.active_search_regex().is_none());
    run_frame(&mut gui);
}

/// シナリオ 26: 全 9 種類のファイルアイコンテーマ切り替え（サイドバー・タブバー・設定ライブプレビュー・TOML永続化）検証。
#[test]
fn test_gui_all_nine_icon_themes_render_and_serialize() {
    use vivivi_app::config::{AppConfig, IconTheme};

    assert_eq!(IconTheme::ALL.len(), 9);

    let core = App::new(
        "fn main() {}\n",
        Some(std::path::PathBuf::from("src/main.rs")),
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    let mut gui = ViviviGuiApp::from_core(core);
    gui.sidebar_open = true;
    gui.cached_files = vec![
        std::path::PathBuf::from("src"),
        std::path::PathBuf::from("Cargo.toml"),
        std::path::PathBuf::from("README.md"),
        std::path::PathBuf::from("config.json"),
        std::path::PathBuf::from(".gitignore"),
        std::path::PathBuf::from("app.ts"),
    ];
    gui.settings_dialog.open(&gui.core.config);
    gui.settings_dialog.active_category = vivivi_gui::SettingsCategory::Appearance;

    let tmp_cfg = std::env::temp_dir().join(format!(
        "vivivi_icon_theme_roundtrip_{}.toml",
        std::process::id()
    ));
    let ctx = egui::Context::default();
    for theme in IconTheme::ALL {
        // TOML 保存・読込ラウンドトリップ検証
        let mut cfg = AppConfig::default();
        cfg.appearance.gui.icon_theme = theme;
        cfg.save_to(&tmp_cfg)
            .expect("IconTheme 含む AppConfig の保存に成功すべき");
        let parsed = AppConfig::load_or_default(Some(&tmp_cfg));
        assert_eq!(parsed.appearance.gui.icon_theme, theme);

        // GUI 全体（トップタブバー・サイドバー・設定ダイアログ内プレビュー）の描画検証
        gui.core.config.appearance.gui.icon_theme = theme;
        gui.settings_dialog.draft_config.appearance.gui.icon_theme = theme;
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(1280.0, 800.0),
                )),
                ..Default::default()
            },
            |ui| {
                gui.render_top_panel(ui);
                gui.render_sidebar(ui);
                gui.render_settings_dialog(ui.ctx());
            },
        );
        out.textures_delta.clear();
    }
}

/// サイドバー Git パネル（閲覧専用）の変更ファイル一覧・簡易 Diff プレビュー描画検証。
#[test]
fn test_gui_sidebar_git_panel_renders_changed_files_and_quick_diff() {
    let temp_dir = std::env::temp_dir().join(format!(
        "vivivi_gui_sidebar_git_test_{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&temp_dir);
    std::fs::create_dir_all(&temp_dir).expect("一時テストディレクトリ作成に失敗");

    let run_git = |args: &[&str]| {
        let status = std::process::Command::new("git")
            .args(args)
            .current_dir(&temp_dir)
            .env("GIT_AUTHOR_NAME", "Test")
            .env("GIT_AUTHOR_EMAIL", "test@example.com")
            .env("GIT_COMMITTER_NAME", "Test")
            .env("GIT_COMMITTER_EMAIL", "test@example.com")
            .status()
            .expect("git 実行に失敗");
        assert!(status.success(), "git {args:?} failed");
    };

    run_git(&["init", "-q"]);
    let file = temp_dir.join("hello.txt");
    std::fs::write(&file, "line1\nline2\nline3\n").expect("元ファイル書込");
    run_git(&["add", "hello.txt"]);
    run_git(&["commit", "-q", "-m", "initial"]);

    // 1行変更して差分を発生させる
    std::fs::write(&file, "line1\nline2_edited\nline3\n").expect("編集後ファイル書込");

    let mut core = App::new("", None, CharEncoding::Utf8, NewlineType::Lf);
    core.open_file(file.clone()).expect("ファイル読込");
    core.refresh_git_sync(Some(temp_dir.clone()));

    let mut gui = ViviviGuiApp::from_core(core);
    gui.sidebar_open = true;
    gui.sidebar_tab = SidebarTab::Git;
    gui.sidebar_width = 280.0;
    gui.current_dir = temp_dir.clone();

    let ctx = egui::Context::default();
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(1280.0, 800.0),
            )),
            ..Default::default()
        },
        |ui| {
            gui.render_sidebar(ui);
        },
    );
    out.textures_delta.clear();

    assert!(gui.core.git_snapshot.is_some());

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_gui_sidebar_git_panel_narrow_width_shows_total_diff_counts() {
    let mut core = App::new("", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut statuses = std::collections::HashMap::new();
    let dummy_file = std::path::PathBuf::from("Docs/VeryLongFileName.md");
    statuses.insert(
        vivivi_modes::normalize_git_path(&dummy_file),
        vivivi_modes::GitFileStatus::Modified,
    );
    core.git_snapshot = Some(vivivi_modes::GitRepoSnapshot {
        repo_root: std::env::current_dir().unwrap(),
        branch: "feature/very-long-branch-name-for-narrow-sidebar".to_string(),
        file_statuses: statuses,
        ignored_paths: std::collections::HashSet::new(),
        dirty_dirs: std::collections::HashSet::new(),
        total_added_lines: 42,
        total_deleted_lines: 7,
    });

    let mut gui = ViviviGuiApp::from_core(core);
    gui.sidebar_open = true;
    gui.sidebar_tab = SidebarTab::Git;
    gui.sidebar_width = 160.0;

    let ctx = egui::Context::default();
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(1280.0, 800.0),
            )),
            ..Default::default()
        },
        |ui| {
            gui.render_sidebar(ui);
        },
    );
    out.textures_delta.clear();

    let mut texts = Vec::new();
    fn collect_texts(shape: &egui::epaint::Shape, out: &mut Vec<String>) {
        match shape {
            egui::epaint::Shape::Text(t) => out.push(t.galley.text().to_string()),
            egui::epaint::Shape::Vec(list) => {
                for s in list {
                    collect_texts(s, out);
                }
            }
            _ => {}
        }
    }
    for clipped in &out.shapes {
        collect_texts(&clipped.shape, &mut texts);
    }

    assert!(
        texts.iter().any(|t| t == "+42"),
        "狭幅でも合計追加行数 +42 が描画されること: {texts:?}"
    );
    assert!(
        texts.iter().any(|t| t == "-7"),
        "狭幅でも合計削除行数 -7 が描画されること: {texts:?}"
    );
}

/// シナリオ: PNG 画像および SVG ファイルの中央ペインビューア表示と SVG ソース編集切替。
#[test]
fn test_gui_image_viewer_renders_png_and_toggles_svg_source_mode() {
    let temp_dir = std::env::temp_dir().join(format!(
        "vivivi_gui_image_viewer_test_{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&temp_dir);
    std::fs::create_dir_all(&temp_dir).expect("一時ディレクトリ作成");

    // 1x1 赤色 PNG の最小バイナリ
    let png_bytes: &[u8] = &[
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F,
        0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0xF8,
        0xCF, 0xC0, 0xF0, 0x1F, 0x00, 0x05, 0x00, 0x01, 0xFF, 0x89, 0x99, 0x3D, 0x1D, 0x00, 0x00,
        0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
    ];
    let png_path = temp_dir.join("sample.png");
    std::fs::write(&png_path, png_bytes).expect("PNG 書込");

    let svg_path = temp_dir.join("sample.svg");
    let svg_src = r##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20"><rect width="40" height="20" fill="#00aaff"/></svg>"##;
    std::fs::write(&svg_path, svg_src).expect("SVG 書込");

    let mut core = App::new("", None, CharEncoding::Utf8, NewlineType::Lf);
    core.open_file(png_path.clone()).expect("PNG を開く");
    let mut gui = ViviviGuiApp::from_core(core);
    let ctx = egui::Context::default();

    // 1. PNG 表示でテクスチャが生成され、ツールバーに解像度が表示されること
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(1024.0, 720.0),
            )),
            ..Default::default()
        },
        |ui| {
            gui.render_central_panel(ui);
        },
    );
    assert!(
        !out.textures_delta.set.is_empty(),
        "PNG 表示時にテクスチャがアップロードされること"
    );
    out.textures_delta.clear();

    // 2. SVG は既定でプレビュー表示され、ソース編集切替で通常エディタ矩形が記録されること
    gui.core.open_file(svg_path.clone()).expect("SVG を開く");
    gui.last_editor_rect = None;
    let mut out_svg = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(1024.0, 720.0),
            )),
            ..Default::default()
        },
        |ui| {
            gui.render_central_panel(ui);
        },
    );
    assert!(
        !out_svg.textures_delta.set.is_empty(),
        "SVG プレビュー表示時にテクスチャがアップロードされること"
    );
    assert!(
        gui.last_editor_rect.is_none(),
        "SVG プレビュー中はテキストエディタを描画しないこと"
    );
    out_svg.textures_delta.clear();

    gui.image_viewer.set_svg_source_mode(svg_path.clone(), true);
    let mut out_edit = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(1024.0, 720.0),
            )),
            ..Default::default()
        },
        |ui| {
            gui.render_central_panel(ui);
        },
    );
    assert!(
        gui.last_editor_rect.is_some(),
        "SVG ソース編集モード時は通常エディタが描画されること"
    );
    out_edit.textures_delta.clear();

    // 3. バッファ変更後にプレビューへ戻すと再ラスタライズされること
    let updated_svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="40"><circle cx="40" cy="20" r="15" fill="#ff5500"/></svg>"##;
    gui.core.buffer = vivivi_core::TextBuffer::from_text(updated_svg);
    gui.image_viewer.set_svg_source_mode(svg_path, false);
    let mut out_svg2 = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(1024.0, 720.0),
            )),
            ..Default::default()
        },
        |ui| {
            gui.render_central_panel(ui);
        },
    );
    assert!(
        !out_svg2.textures_delta.set.is_empty(),
        "SVG 内容更新後にプレビューへ戻すと再テクスチャ化されること"
    );
    out_svg2.textures_delta.clear();

    let _ = std::fs::remove_dir_all(&temp_dir);
}

/// 回帰テスト: Git 変更ファイル一覧をマウスホイールでスクロールした際、
/// 次フレーム以降で選択中ファイルの位置へ強制的に引き戻されないことを検証する。
#[test]
fn test_gui_git_changed_files_scroll_does_not_snap_back_to_selection() {
    let repo_root =
        std::env::temp_dir().join(format!("vivivi_gui_git_scroll_reg_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&repo_root);
    std::fs::create_dir_all(&repo_root).expect("一時ディレクトリ作成");

    let mut statuses = std::collections::HashMap::new();
    for i in 0..30 {
        let path = repo_root.join(format!("file_{i:02}.rs"));
        std::fs::write(&path, format!("fn f{i}() {{}}\n")).expect("テストファイル書込");
        statuses.insert(path, vivivi_modes::GitFileStatus::Modified);
    }

    let mut core = App::new("fn main() {}\n", None, CharEncoding::Utf8, NewlineType::Lf);
    core.git_snapshot = Some(vivivi_modes::GitRepoSnapshot {
        repo_root: repo_root.clone(),
        branch: "main".to_string(),
        file_statuses: statuses,
        ignored_paths: std::collections::HashSet::new(),
        dirty_dirs: std::collections::HashSet::new(),
        total_added_lines: 30,
        total_deleted_lines: 0,
    });

    let mut gui = ViviviGuiApp::from_core(core);
    gui.sidebar_open = true;
    gui.sidebar_tab = SidebarTab::Git;
    gui.sidebar_width = 260.0;

    let ctx = egui::Context::default();
    let find_text_y = |shapes: &[egui::epaint::ClippedShape], needle: &str| -> Option<f32> {
        for clipped in shapes {
            if let egui::Shape::Text(text_shape) = &clipped.shape
                && text_shape.galley.text() == needle
            {
                return Some(text_shape.pos.y);
            }
        }
        None
    };

    let run_frame = |gui: &mut ViviviGuiApp, events: Vec<Event>| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(1280.0, 800.0),
                )),
                events,
                ..Default::default()
            },
            |ui| {
                gui.render_sidebar(ui);
            },
        );
        out.textures_delta.clear();
        out
    };

    // 初期描画（先頭 file_00.rs が自動選択される）
    let out_init = run_frame(&mut gui, vec![]);
    let init_y0 = find_text_y(&out_init.shapes, "file_00.rs")
        .expect("初期状態で file_00.rs が描画されているべき");
    let _ = run_frame(&mut gui, vec![]);

    // 一覧領域上にポインタを置いて下方向へホイールスクロール
    let list_pos = egui::pos2(120.0, init_y0 + 40.0);
    let _ = run_frame(
        &mut gui,
        vec![
            Event::PointerMoved(list_pos),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -240.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    let out_scrolled = run_frame(&mut gui, vec![Event::PointerMoved(list_pos)]);
    let scrolled_y0 = find_text_y(&out_scrolled.shapes, "file_00.rs")
        .expect("スクロール後も file_00.rs の描画座標を取得できるべき");
    assert!(
        scrolled_y0 < init_y0 - 40.0,
        "マウスホイールで下方向へスクロールできているべき: init={init_y0}, scrolled={scrolled_y0}"
    );

    // その後さらに複数フレーム描画しても先頭（選択中アイテム）に引き戻されないこと
    // （egui のスムーススクロール補間でさらに下方向へ進むことは許容し、初期位置側へ戻らないことを検証）
    let mut final_y0 = scrolled_y0;
    for _ in 0..4 {
        let out_after = run_frame(&mut gui, vec![]);
        final_y0 = find_text_y(&out_after.shapes, "file_00.rs")
            .expect("後続フレームでも file_00.rs の描画座標を取得できるべき");
    }
    assert!(
        final_y0 <= scrolled_y0 + 2.0 && final_y0 < init_y0 - 40.0,
        "選択変更がないのにスクロール位置が選択行へ引き戻されてはいけない: init={init_y0}, scrolled={scrolled_y0}, final={final_y0}"
    );

    let _ = std::fs::remove_dir_all(&repo_root);
}
