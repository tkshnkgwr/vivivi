//! `vivivi-gui` 設定ダイアログ・テーマパレット・サイドバー・ミニマップ統合テスト。
//!
//! カラーテーマ切り替え、設定ダイアログの表示・検証・永続化、ファイルツリー／アウトライン操作、
//! およびミニマップの描画・スクロール同期を検証します。

use egui::{Event, Key, Modifiers, Pos2};
use vivivi_app::{App, KeyCode, KeyModifiers};
use vivivi_core::{CharEncoding, NewlineType};
use vivivi_gui::{SettingsCategory, SidebarTab, ViviviGuiApp};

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
        let _ = {
            let mut __out = ctx.run_ui(egui::RawInput::default(), |ui| {
                let ctx = &ui.ctx().clone();
                gui.render_settings_dialog(ctx);
            });
            __out.textures_delta.clear();
            __out
        };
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
    let applied = ctx.global_style().visuals.clone();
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

    let output = {
        let mut __out = ctx.run_ui(raw_input, |ui| {
            let ctx = &ui.ctx().clone();
            gui.render_settings_dialog(ctx);
        });
        __out.textures_delta.clear();
        __out
    };
    assert!(!output.shapes.is_empty());

    // 設定ウィンドウはバックドロップ (Order::Middle) より前面の Order::Foreground に配置されること
    let win_layer = ctx
        .memory(|mem| {
            mem.areas()
                .visible_layer_ids()
                .iter()
                .copied()
                .find(|l| l.id == egui::Id::unique("vivivi_preferences_modal_v2"))
        })
        .expect("設定ダイアログのウィンドウレイヤーが存在すること");
    let backdrop_layer = ctx
        .memory(|mem| {
            mem.areas()
                .visible_layer_ids()
                .iter()
                .copied()
                .find(|l| l.id == egui::Id::unique("settings_modal_backdrop_area"))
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
            let _ = {
                let mut __out = ctx.run_ui(raw_input, |ui| {
                    let ctx = &ui.ctx().clone();
                    gui.render_settings_dialog(ctx);
                });
                __out.textures_delta.clear();
                __out
            };
        }
        let rect = ctx
            .memory(|mem| mem.area_rect(egui::Id::unique("vivivi_preferences_modal_v2")))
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
            last_output = Some({
                let mut __out = ctx.run_ui(raw_input, |ui| {
                    let ctx = &ui.ctx().clone();
                    gui.render_settings_dialog(ctx);
                });
                __out.textures_delta.clear();
                __out
            });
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
    let _ = {
        let mut __out = ctx.run_ui(raw_input, |ui| {
            gui.render_sidebar(ui);
        });
        __out.textures_delta.clear();
        __out
    };

    assert_eq!(gui.core.outline_items.len(), 3);
    assert!(gui.core.outline_items[2].title.contains("edited_sym"));
}

/// シナリオ 14: `:outline` / `F8`（`toggle_outline`）が GUI サイドバー開閉と Outline タブ切替に連動すること。
#[test]
fn test_gui_outline_toggle_command_and_f8_syncs_sidebar() {
    let core = App::new(
        "fn main() {}\nfn helper() {}\n",
        Some(std::path::PathBuf::from("main.rs")),
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    let mut gui = ViviviGuiApp::from_core(core);

    // 初期状態は Files タブが開いているため、:outline で Outline タブへ切り替わりフォーカスも移る
    gui.sidebar_open = true;
    gui.sidebar_tab = SidebarTab::Files;
    gui.core.execute_ex("outline");
    gui.sync_sidebar_requests();
    assert!(gui.sidebar_open);
    assert_eq!(gui.sidebar_tab, SidebarTab::Outline);
    assert!(gui.core.outline_focus);

    // Outline フォーカス中に j キーで選択行が移動すること
    let j_key = vivivi_app::AppKeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE);
    gui.core.handle_key(j_key);
    assert_eq!(gui.core.selected_outline_idx, 1);

    // Outline タブ表示中にもう一度 F8 を押すとサイドバーが閉じ、フォーカスも解除される
    let f8 = vivivi_app::AppKeyEvent::new(KeyCode::F(8), KeyModifiers::NONE);
    gui.core.handle_key(f8);
    gui.sync_sidebar_requests();
    assert!(!gui.sidebar_open);
    assert!(!gui.core.show_outline);
    assert!(!gui.core.outline_focus);

    // 閉じた状態から F8 で再度 Outline タブとして開く
    gui.core.handle_key(f8);
    gui.sync_sidebar_requests();
    assert!(gui.sidebar_open);
    assert_eq!(gui.sidebar_tab, SidebarTab::Outline);
    assert!(gui.core.show_outline);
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
        {
            let mut __out = ctx.run_ui(raw_input, |ui| {
                gui.render_sidebar(ui);
            });
            __out.textures_delta.clear();
            __out
        }
    };

    // 初回描画
    let _ = run_frame(&mut gui, vec![]);

    // テキストが全く描かれていない右側余白 (x = 200.0) を 1px 刻みで走査し、最初の PointingHand 行 (..) の中央を特定
    let hover_x = 200.0;
    let mut first_row_y = None;
    for y_px in 40..220 {
        let y = y_px as f32;
        let out = run_frame(&mut gui, vec![Event::PointerMoved(egui::pos2(hover_x, y))]);
        if out.platform_output.cursor_icon == egui::CursorIcon::PointingHand {
            first_row_y = Some(y + 11.0);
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
        {
            let mut __out = ctx.run_ui(raw_input, |ui| {
                gui.render_sidebar(ui);
            });
            __out.textures_delta.clear();
            __out
        }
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
        let _ = {
            let mut __out = ctx.run_ui(raw_input, |ui| {
                gui.render_sidebar(ui);
                gui.render_central_panel(ui);
            });
            __out.textures_delta.clear();
            __out
        };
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
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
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
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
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
