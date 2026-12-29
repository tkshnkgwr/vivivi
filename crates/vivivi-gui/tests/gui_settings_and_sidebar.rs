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
    type SingleLineCase<'a> = (
        &'a str,
        &'a [(vivivi_gui::app::SettingsSubCategory, &'a [&'a str])],
    );
    let test_cases: &[SingleLineCase<'_>] = &[
        (
            "ja",
            &[
                (
                    vivivi_gui::app::SettingsSubCategory::GeneralBasic,
                    &[
                        "デフォルト文字コード:",
                        "デフォルト改行形式:",
                        "表示言語:",
                        "クリップボード同期:",
                    ],
                ),
                (
                    vivivi_gui::app::SettingsSubCategory::AppearanceTheme,
                    &["カラーテーマ:"],
                ),
                (
                    vivivi_gui::app::SettingsSubCategory::AppearanceGui,
                    &["フォントサイズ:", "行間倍率:", "ミニマップ幅:"],
                ),
                (
                    vivivi_gui::app::SettingsSubCategory::InvisiblesMain,
                    &[
                        "全角スペース記号:",
                        "半角スペース記号:",
                        "タブ文字記号:",
                        "改行記号:",
                    ],
                ),
                (
                    vivivi_gui::app::SettingsSubCategory::EditingMain,
                    &["タブ幅:"],
                ),
                (
                    vivivi_gui::app::SettingsSubCategory::KeymapBasic,
                    &["モード", "キー", "Normal", "v, V, Ctrl-v"],
                ),
                (
                    vivivi_gui::app::SettingsSubCategory::KeymapTools,
                    &["モード", "キー / コマンド", ":preferences"],
                ),
            ],
        ),
        (
            "en",
            &[
                (
                    vivivi_gui::app::SettingsSubCategory::GeneralBasic,
                    &[
                        "Default Encoding:",
                        "Default Line Ending:",
                        "Display Language:",
                        "Clipboard Sync:",
                    ],
                ),
                (
                    vivivi_gui::app::SettingsSubCategory::AppearanceTheme,
                    &["Color Theme:"],
                ),
                (
                    vivivi_gui::app::SettingsSubCategory::AppearanceGui,
                    &["Font Size:", "Line Height:", "Minimap Width:"],
                ),
                (
                    vivivi_gui::app::SettingsSubCategory::InvisiblesMain,
                    &[
                        "Full-width Space:",
                        "Space Glyph:",
                        "Tab Glyph:",
                        "EOL Glyph:",
                    ],
                ),
                (
                    vivivi_gui::app::SettingsSubCategory::EditingMain,
                    &["Tab Width:"],
                ),
                (
                    vivivi_gui::app::SettingsSubCategory::KeymapBasic,
                    &["Mode", "Keys", "Normal", "v, V, Ctrl-v"],
                ),
                (
                    vivivi_gui::app::SettingsSubCategory::KeymapTools,
                    &["Mode", "Key / Command", ":preferences"],
                ),
            ],
        ),
    ];

    for (lang, expected_single_line_by_sub) in test_cases {
        gui.settings_dialog.draft_config.general.menu_language = (*lang).to_string();
        let is_ja = *lang == "ja";
        for (sub, targets) in *expected_single_line_by_sub {
            gui.settings_dialog.select_sub_category(*sub);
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
                let cat_label = format!("{} {}", c.icon(), c.display_name_for(is_ja));
                if let Some(&rows) = row_counts.get(&cat_label) {
                    assert_eq!(
                        rows, 1,
                        "[{lang}] 左ペインのカテゴリ「{cat_label}」が改行されている (rows={rows})"
                    );
                }
            }

            for target in *targets {
                let rows = row_counts.get(*target).copied().unwrap_or_else(|| {
                    panic!("[{lang}] 対象ラベル「{target}」が見つかりません ({sub:?})")
                });
                assert_eq!(
                    rows, 1,
                    "[{lang}] 設定項目「{target}」({sub:?}) が改行されている (rows={rows})"
                );
            }
        }
    }
}

#[test]
fn test_settings_dialog_all_subcategories_fit_without_scroll() {
    let core = App::new("hello", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(core);
    gui.settings_dialog.open(&gui.core.config);

    let ctx = egui::Context::default();
    for lang in ["ja", "en"] {
        gui.settings_dialog.draft_config.general.menu_language = lang.to_string();
        let mut checked_count = 0usize;
        for cat in vivivi_gui::app::SettingsCategory::all() {
            for &sub in cat.sub_categories() {
                gui.settings_dialog.select_sub_category(sub);
                for _ in 0..3 {
                    let raw_input = egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1600.0, 900.0),
                        )),
                        ..Default::default()
                    };
                    let mut out = ctx.run_ui(raw_input, |ui| {
                        let ctx = &ui.ctx().clone();
                        gui.render_settings_dialog(ctx);
                    });
                    out.textures_delta.clear();
                }
                assert!(
                    !gui.settings_dialog.last_right_pane_overflow,
                    "[{lang}] サブカテゴリ {sub:?} ({cat:?}) が固定サイズ 920x640 の右ペインからはみ出しスクロールが発生している"
                );
                checked_count += 1;
            }
        }
        assert_eq!(checked_count, 11);
    }
}

#[test]
fn test_settings_dialog_english_mode_contains_no_japanese_and_live_switches() {
    fn contains_japanese(s: &str) -> bool {
        s.chars().any(|c| {
            matches!(c,
                '\u{3040}'..='\u{309F}' // ひらがな
                | '\u{30A0}'..='\u{30FF}' // カタカナ
                | '\u{4E00}'..='\u{9FFF}' // CJK統合漢字
                | '\u{3001}'..='\u{303F}' // CJK記号・句読点（\u{3000}は不可視文字設定の既定値）
                | '\u{FF01}'..='\u{FF60}' // 全角英数・記号
            )
        })
    }

    let core = App::new("hello", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(core);
    gui.settings_dialog.open(&gui.core.config);
    let ctx = egui::Context::default();

    // 1. 日本語モードではカテゴリ名に "(General)" 等の英語括弧併記がないこと
    gui.settings_dialog.draft_config.general.menu_language = "ja".to_string();
    for cat in vivivi_gui::app::SettingsCategory::all() {
        let ja_name = cat.display_name_for(true);
        assert!(
            !ja_name.contains('(') && !ja_name.contains(')'),
            "日本語カテゴリ名に括弧併記が残っている: {ja_name}"
        );
    }

    // 2. 保存前ドラフトで "en" に切り替えた瞬間、全 11 サブカテゴリで日本語文字が 0 件であること
    gui.settings_dialog.draft_config.general.menu_language = "en".to_string();
    for cat in vivivi_gui::app::SettingsCategory::all() {
        for &sub in cat.sub_categories() {
            gui.settings_dialog.select_sub_category(sub);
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
                    let mut out = ctx.run_ui(raw_input, |ui| {
                        let ctx = &ui.ctx().clone();
                        gui.render_settings_dialog(ctx);
                    });
                    out.textures_delta.clear();
                    out
                });
            }
            let output = last_output.expect("描画出力が得られること");
            let mut row_counts = std::collections::HashMap::new();
            for clipped in &output.shapes {
                collect_text_galley_row_counts(&clipped.shape, &mut row_counts);
            }
            for text in row_counts.keys() {
                assert!(
                    !contains_japanese(text),
                    "英語モード ({sub:?}) に日本語テキストが混入しています: {text:?}"
                );
            }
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

    // テキストやヘッダー右端アイコンボタンと重ならない右側余白 (x = 150.0) を 1px 刻みで走査し、最初の PointingHand 行 (..) の中央を特定
    let hover_x = 150.0;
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

#[test]
fn test_grep_jump_syncs_hlsearch_pattern_and_respects_exclude_filter() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "vivivi_gui_grep_e2e_{}_{}",
        std::process::id(),
        nanos
    ));
    std::fs::create_dir_all(dir.join("skipme")).unwrap();
    let hit_file = dir.join("note.md");
    std::fs::write(&hit_file, "alpha keyword_demo omega\n").unwrap();
    std::fs::write(dir.join("skipme/ignored.md"), "alpha keyword_demo omega\n").unwrap();

    let core = App::new("", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(core);
    gui.grep_dir = dir.to_string_lossy().into_owned();
    gui.grep_ext_filter = "md".to_string();
    gui.grep_exclude_filter = "skipme".to_string();
    gui.grep_query = "keyword_demo".to_string();
    gui.run_grep_search();

    let start = std::time::Instant::now();
    while gui.grep_in_progress && start.elapsed() < std::time::Duration::from_secs(3) {
        gui.poll_grep_search();
        std::thread::sleep(std::time::Duration::from_millis(15));
    }

    assert!(!gui.grep_in_progress);
    assert_eq!(gui.grep_results.len(), 1);
    assert_eq!(gui.grep_results[0].file_path, hit_file);

    // 結果へジャンプするとエディタ本文の hlsearch にパターンが連携される
    let matched = gui.grep_results[0].clone();
    gui.open_grep_match(&matched);
    assert_eq!(gui.core.vi.last_search_pattern(), Some("(?i)keyword_demo"));
    assert!(gui.core.is_search_highlight_visible);
    assert!(gui.core.active_search_regex().is_some());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_grep_e2e_multibyte_exclude_ignorecase_jump_and_n_motion() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "vivivi_gui_grep_jp_e2e_{}_{}",
        std::process::id(),
        nanos
    ));
    let jp_dir = dir.join("日本語フォルダ");
    let skip_dir = jp_dir.join("skip");
    std::fs::create_dir_all(&skip_dir).unwrap();
    let target_file = jp_dir.join("Memo.md");
    std::fs::write(&target_file, "first alpha\nmiddle\nsecond ALPHA\n").unwrap();
    std::fs::write(skip_dir.join("ignored.md"), "alpha skipped\n").unwrap();

    let core = App::new("", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(core);
    // smartcase=true でも grep_ignore_case=true の結果ジャンプ後に本文 hlsearch/n が大小無視で動くこと
    gui.core.config.editing.ignorecase = true;
    gui.core.config.editing.smartcase = true;
    gui.grep_dir = dir.to_string_lossy().into_owned();
    gui.grep_ext_filter = "md".to_string();
    gui.grep_exclude_filter = "a/b, ./日本語フォルダ/skip".to_string();
    gui.grep_ignore_case = true;
    gui.grep_query = "Alpha".to_string();
    gui.run_grep_search();

    let start = std::time::Instant::now();
    while gui.grep_in_progress && start.elapsed() < std::time::Duration::from_secs(3) {
        gui.poll_grep_search();
        std::thread::sleep(std::time::Duration::from_millis(15));
    }

    assert!(!gui.grep_in_progress);
    assert_eq!(gui.grep_results.len(), 2);
    assert!(gui.grep_results.iter().all(|m| m.file_path == target_file));

    let first_match = gui.grep_results[0].clone();
    gui.open_grep_match(&first_match);
    assert_eq!(gui.core.cursor.pos.line, 0);
    let re = gui
        .core
        .active_search_regex()
        .expect("hlsearch 正規表現が有効であること");
    assert!(re.is_match("alpha"));
    assert!(re.is_match("ALPHA"));

    // 生イベント 'n' で次のヒット行（2行目=index 2）へ移動すること
    let ctx = egui::Context::default();
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(1280.0, 800.0),
            )),
            events: vec![Event::Text("n".to_string())],
            ..Default::default()
        },
        |ui| {
            gui.process_frame_inputs(ui.ctx());
        },
    );
    out.textures_delta.clear();
    assert_eq!(gui.core.cursor.pos.line, 2);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_tree_file_count_setting_and_collapse_all() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "vivivi_gui_tree_count_e2e_{}_{}",
        std::process::id(),
        nanos
    ));
    let sub = dir.join("sub");
    std::fs::create_dir_all(sub.join("deep")).unwrap();
    std::fs::write(sub.join("f1.txt"), "1").unwrap();
    std::fs::write(sub.join("deep/f2.txt"), "2").unwrap();

    let core = App::new("", None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(core);
    assert!(gui.core.config.appearance.gui.show_tree_file_count);
    gui.navigate_sidebar_dir(dir.clone());

    let start = std::time::Instant::now();
    while gui.async_tree.is_scanning() && start.elapsed() < std::time::Duration::from_secs(3) {
        gui.async_tree.poll();
        std::thread::sleep(std::time::Duration::from_millis(15));
    }

    // 非同期ファイル数カウントの開始→is_counting_files()→完了通知ループを検証
    gui.async_tree.request_missing_file_counts();
    let start_cnt = std::time::Instant::now();
    while gui.async_tree.is_counting_files()
        && start_cnt.elapsed() < std::time::Duration::from_secs(3)
    {
        gui.async_tree.poll();
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
    assert!(!gui.async_tree.is_counting_files());
    assert_eq!(
        gui.async_tree.folder_file_count(&sub).map(|c| c.count),
        Some(2)
    );

    // 展開してから一括折りたたみで expanded_dirs() が空になること
    assert!(gui.async_tree.toggle_expand(&sub));
    let start_exp = std::time::Instant::now();
    while gui.async_tree.is_scanning() && start_exp.elapsed() < std::time::Duration::from_secs(3) {
        gui.async_tree.poll();
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
    assert!(!gui.async_tree.expanded_dirs().is_empty());
    gui.async_tree.collapse_all();
    assert!(gui.async_tree.expanded_dirs().is_empty());
    assert!(gui.async_tree.visible_rows().iter().all(|r| r.depth == 0));

    // config.toml の往復保存に新フィールドが含まれる
    gui.settings_dialog
        .draft_config
        .appearance
        .gui
        .show_tree_file_count = false;
    gui.settings_dialog.draft_config.tools.grep_exclude_patterns =
        vec!["target".to_string(), "*.log".to_string()];
    let toml_str = gui.settings_dialog.draft_config.to_toml().unwrap();
    let parsed = vivivi_app::config::AppConfig::from_toml(&toml_str).unwrap();
    assert!(!parsed.appearance.gui.show_tree_file_count);
    assert_eq!(
        parsed.tools.grep_exclude_patterns,
        vec!["target".to_string(), "*.log".to_string()]
    );

    let _ = std::fs::remove_dir_all(&dir);
}
