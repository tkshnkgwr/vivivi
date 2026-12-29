use std::io::Write;
use vivivi_app::tui::App;

#[test]
fn test_ex_colorscheme_commands() {
    let mut app = App::new("test", None, Default::default(), Default::default());

    // 1. クエリ (:colo / :colo? / :colorscheme)
    app.execute_ex("colo?");
    let msg = app.status_message.take().unwrap_or_default();
    assert!(msg.contains("現在のカラーテーマ (colorscheme):"));

    // 2. 有効なテーマへの動的切替 (:colo openvivi)
    app.execute_ex("colo openvivi");
    let msg = app.status_message.take().unwrap_or_default();
    assert!(msg.contains("カラーテーマを変更しました: OpenViVi"));
    assert_eq!(app.config.appearance.theme, "OpenViVi");

    // 3. 別テーマへの切替 (:colorscheme vivi-classic)
    app.execute_ex("colorscheme vivi-classic");
    let msg = app.status_message.take().unwrap_or_default();
    assert!(msg.contains("カラーテーマを変更しました: ViVi Classic"));
    assert_eq!(app.config.appearance.theme, "ViVi Classic");

    // 4. 追加された6種類の定番 Vim テーマへの動的切替
    for (cmd_name, expected_meta) in [
        ("desert", "Desert"),
        ("gruvbox-dark", "Gruvbox Dark"),
        ("molokai", "Molokai"),
        ("solarized-light", "Solarized Light"),
        ("nord", "Nord"),
        ("catppuccin-mocha", "Catppuccin Mocha"),
    ] {
        app.execute_ex(&format!("colo {cmd_name}"));
        let msg = app.status_message.take().unwrap_or_default();
        assert!(
            msg.contains(&format!("カラーテーマを変更しました: {expected_meta}")),
            "テーマ '{cmd_name}' の切替に失敗: {msg}"
        );
        assert_eq!(app.config.appearance.theme, expected_meta);
        assert_eq!(app.active_theme.meta.name, expected_meta);
    }

    // 5. 存在しないテーマのエラーハンドリング (:colo dummy)
    app.execute_ex("colo dummy-nonexistent-theme");
    let msg = app.status_message.take().unwrap_or_default();
    assert!(msg.starts_with("E185: テーマ 'dummy-nonexistent-theme' が見つかりません"));
    // テーマは変更されていないこと
    assert_eq!(app.config.appearance.theme, "Catppuccin Mocha");
}

#[test]
fn test_ex_mkvivivirc_and_source_commands() {
    let temp_dir = std::env::temp_dir().join(format!("vivivi_test_cfg_{}", std::process::id()));
    std::fs::create_dir_all(&temp_dir).expect("create test temp dir");
    let config_file = temp_dir.join("test_config.toml");
    let config_file_str = config_file.to_string_lossy().to_string();

    let mut app = App::new("test", None, Default::default(), Default::default());

    // 設定を一時変更
    app.execute_ex("nonumber");
    app.execute_ex("wrap");
    app.execute_ex("set ts=6");
    app.execute_ex("colo openvivi");

    // :mkvivivirc <path> で保存
    app.execute_ex(&format!("mkvivivirc {config_file_str}"));
    let msg = app.status_message.take().unwrap_or_default();
    assert!(msg.contains("設定ファイルを保存しました:"));
    assert!(config_file.exists());

    // 別の App インスタンスを初期化して、保存した設定を :source で復元
    let mut app2 = App::new("test2", None, Default::default(), Default::default());
    assert!(app2.show_line_numbers);
    assert!(!app2.wrap);

    app2.execute_ex(&format!("source {config_file_str}"));
    let msg = app2.status_message.take().unwrap_or_default();
    assert!(msg.contains("設定ファイルを再読込しました:"));
    assert!(!app2.show_line_numbers);
    assert!(app2.wrap);
    assert_eq!(app2.tab_width, 6);
    assert_eq!(app2.config.appearance.theme, "OpenViVi");

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_ex_source_script_commands() {
    let temp_dir = std::env::temp_dir().join(format!("vivivi_test_scr_{}", std::process::id()));
    std::fs::create_dir_all(&temp_dir).expect("create test temp dir");
    let script_file = temp_dir.join("init.vivivirc");
    {
        let mut file = std::fs::File::create(&script_file).expect("create script file");
        writeln!(file, "# Ex script test").unwrap();
        writeln!(file, "set number").unwrap();
        writeln!(file, "\" comment line").unwrap();
        writeln!(file, "set wrap").unwrap();
        writeln!(file, "set ts=3").unwrap();
        writeln!(file, "set list").unwrap();
    }
    let script_file_str = script_file.to_string_lossy().to_string();

    let mut app = App::new("test", None, Default::default(), Default::default());
    app.show_line_numbers = false;
    app.wrap = false;
    app.tab_width = 8;
    app.list_chars_config.enabled = false;

    app.execute_ex(&format!("source {script_file_str}"));
    let msg = app.status_message.take().unwrap_or_default();
    assert!(msg.contains("設定スクリプトを実行しました (4 行):"));
    assert!(app.show_line_numbers);
    assert!(app.wrap);
    assert_eq!(app.tab_width, 3);
    assert!(app.list_chars_config.enabled);

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_ex_extended_set_commands() {
    let mut app = App::new("test", None, Default::default(), Default::default());

    // 1. ミニマップ切替 (:set minimap / :set nominimap / :set minimap? / :minimap / :set minimap!)
    app.execute_ex("set nominimap");
    assert!(!app.config.appearance.gui.show_minimap);
    app.execute_ex("set minimap?");
    let msg = app.status_message.take().unwrap_or_default();
    assert!(msg.contains("nominimap"));

    app.execute_ex("set minimap");
    assert!(app.config.appearance.gui.show_minimap);
    app.execute_ex("set minimap?");
    let msg = app.status_message.take().unwrap_or_default();
    assert!(msg.contains("minimap (ミニマップ表示: ON)"));

    // :minimap コマンド単体でのトグル動作
    app.execute_ex("minimap");
    assert!(!app.config.appearance.gui.show_minimap);
    app.execute_ex("minimap");
    assert!(app.config.appearance.gui.show_minimap);

    // :set minimap! による反転動作
    app.execute_ex("set minimap!");
    assert!(!app.config.appearance.gui.show_minimap);
    app.execute_ex("set minimap!");
    assert!(app.config.appearance.gui.show_minimap);

    // 2. 文字削除重力落下アニメーション切替 (:set particles / :set noparticles / :set particles?)
    app.execute_ex("set noparticles");
    assert!(!app.config.appearance.gui.enable_gravity_drop);
    app.execute_ex("set particles?");
    let msg = app.status_message.take().unwrap_or_default();
    assert!(msg.contains("noparticles"));

    app.execute_ex("set particles");
    assert!(app.config.appearance.gui.enable_gravity_drop);

    // 3. 背景明暗切替 (:set bg=dark / :set bg=light / :set bg?)
    app.execute_ex("set bg=light");
    assert_eq!(app.config.appearance.theme, "vivivi-light");
    app.execute_ex("set bg?");
    let msg = app.status_message.take().unwrap_or_default();
    assert!(msg.contains("background=light"));

    app.execute_ex("set bg=dark");
    assert_eq!(app.config.appearance.theme, "tokyo-night");
    app.execute_ex("set bg?");
    let msg = app.status_message.take().unwrap_or_default();
    assert!(msg.contains("background=dark"));

    // 4. 不可視文字記号設定 (:set listchars=... / :set listchars?)
    app.execute_ex("set listchars=zenkaku:全,space:·,eol:¶");
    assert_eq!(app.list_chars_config.zenkaku_space, "全");
    assert_eq!(app.list_chars_config.space, '·');
    assert_eq!(app.list_chars_config.eol, '¶');

    app.execute_ex("set listchars?");
    let msg = app.status_message.take().unwrap_or_default();
    assert!(msg.contains("listchars=zenkaku:全"));

    // 5. 大文字小文字無視・スマートケース切替 (:set ic / :set noic / :set sc / :set nosc)
    assert!(app.config.editing.ignorecase);
    assert!(app.vi.ignorecase);
    assert!(app.config.editing.smartcase);
    assert!(app.vi.smartcase);

    app.execute_ex("set noic");
    assert!(!app.config.editing.ignorecase);
    assert!(!app.vi.ignorecase);
    app.execute_ex("set ic?");
    let msg = app.status_message.take().unwrap_or_default();
    assert!(msg.contains("noignorecase"));

    app.execute_ex("set ic");
    assert!(app.config.editing.ignorecase);
    assert!(app.vi.ignorecase);

    app.execute_ex("set nosc");
    assert!(!app.config.editing.smartcase);
    assert!(!app.vi.smartcase);
    app.execute_ex("set sc?");
    let msg = app.status_message.take().unwrap_or_default();
    assert!(msg.contains("nosmartcase"));

    app.execute_ex("set sc");
    assert!(app.config.editing.smartcase);
    assert!(app.vi.smartcase);

    // 6. 全オプション表示 (:set all)
    app.execute_ex("set all");
    let msg = app.status_message.take().unwrap_or_default();
    assert!(msg.contains("ts="));
    assert!(msg.contains("theme="));
    assert!(msg.contains("fenc="));
    assert!(msg.contains("ic"));
    assert!(msg.contains("sc"));
}

#[test]
fn test_ex_version_and_cursor_settings() {
    let mut app = App::new("hello", None, Default::default(), Default::default());

    // 1. :version / :ver コマンドでバージョン情報を表示
    app.execute_ex("version");
    let ver_msg = app.status_message.as_deref().unwrap_or("");
    assert!(
        ver_msg.contains(env!("CARGO_PKG_VERSION")),
        ":version にパッケージバージョンが含まれること: {ver_msg}"
    );
    app.execute_ex("ver");
    assert!(
        app.status_message
            .as_deref()
            .unwrap_or("")
            .contains(env!("CARGO_PKG_VERSION"))
    );

    // 2. :set cursor_shape / :set guicursor / :set cursor_radius
    app.execute_ex("set cursor_shape=beam");
    assert_eq!(
        app.config.appearance.gui.cursor_shape,
        vivivi_app::CursorShape::Beam
    );
    app.execute_ex("set guicursor=underline");
    assert_eq!(
        app.config.appearance.gui.cursor_shape,
        vivivi_app::CursorShape::Underline
    );
    app.execute_ex("set cursor_shape=block");
    assert_eq!(
        app.config.appearance.gui.cursor_shape,
        vivivi_app::CursorShape::Block
    );
    app.execute_ex("set cursor_shape=auto");
    assert_eq!(
        app.config.appearance.gui.cursor_shape,
        vivivi_app::CursorShape::Auto
    );

    app.execute_ex("set cursor_radius=2.5");
    assert!((app.config.appearance.gui.cursor_corner_radius - 2.5).abs() < 1e-5);
    app.execute_ex("set cursor_radius=0");
    assert_eq!(app.config.appearance.gui.cursor_corner_radius, 0.0);
}

fn contains_japanese_char(s: &str) -> bool {
    s.chars().any(|c| {
        matches!(
            c,
            '\u{3040}'..='\u{309F}'
                | '\u{30A0}'..='\u{30FF}'
                | '\u{4E00}'..='\u{9FFF}'
                | '\u{3001}'..='\u{303F}' // \u{3000} は不可視文字設定の既定値
                | '\u{FF01}'..='\u{FF60}'
        )
    })
}

fn buffer_text(terminal: &ratatui::Terminal<ratatui::backend::TestBackend>) -> String {
    let buf = terminal.backend().buffer();
    let mut out = String::new();
    for y in 0..buf.area.height {
        let mut x = 0;
        while x < buf.area.width {
            let sym = buf[(x, y)].symbol();
            out.push_str(sym);
            let w = unicode_width::UnicodeWidthStr::width(sym).max(1) as u16;
            x += w;
        }
        out.push('\n');
    }
    out
}

#[test]
fn test_english_mode_ex_commands_and_error_detection() {
    let mut app = App::new("hello", None, Default::default(), Default::default());
    app.config.general.menu_language = "en".to_string();
    assert!(!app.is_ja());

    let commands = [
        "colo",
        "colo desert",
        "colo nonexistent_theme_xyz",
        "set nu",
        "set nonu",
        "set wrap",
        "set nowrap",
        "set ts=2",
        "set ro",
        "set noro",
        "set rnu",
        "set nornu",
        "set ruler",
        "set noruler",
        "set list",
        "set nolist",
        "set gutter",
        "set nogutter",
        "set minimap",
        "set nominimap",
        "set ic",
        "set noic",
        "set sc",
        "set nosc",
        "set trim",
        "set notrim",
        "set fenc=utf-8",
        "set ff=unix",
        "set cb=unnamed",
        "set cursor_shape=beam",
        "set cursor_radius=1.5",
        "set ft=rs",
    ];
    for cmd in commands {
        app.execute_ex(cmd);
        let msg = app.status_message.as_deref().unwrap_or("");
        assert!(
            !contains_japanese_char(msg),
            "英語モードの :{cmd} 応答に日本語が含まれています: {msg:?}"
        );
    }

    // is_error_status_message の英語正常 / エラー判定
    assert!(!vivivi_app::is_error_status_message(
        "Opened [UTF-8/LF]: Some(\"C:\\\\Error\\\\note.txt\")"
    ));
    assert!(!vivivi_app::is_error_status_message(
        "Saved \"C:\\\\Unsaved\\\\note.txt\" [UTF-8/LF]"
    ));
    assert!(!vivivi_app::is_error_status_message(
        "Wrote \"note.txt\" [UTF-8/LF]"
    ));
    assert!(vivivi_app::is_error_status_message(
        "Error: failed to open file"
    ));
    assert!(vivivi_app::is_error_status_message("Failed to save config"));
    assert!(vivivi_app::is_error_status_message(
        "E37: Unsaved changes (:w to save or :q! to override)"
    ));
}

#[test]
fn test_tui_english_ui_and_settings_language_toggle() {
    use ratatui::{Terminal, backend::TestBackend};
    use vivivi_app::{KeyCode, KeyEvent, KeyModifiers};

    let mut app = App::new("hello\nworld", None, Default::default(), Default::default());
    app.config.general.menu_language = "en".to_string();

    // 1. 全 6 カテゴリの TUI 設定モーダル描画に日本語が一切含まれないこと
    let backend = TestBackend::new(110, 30);
    let mut terminal = Terminal::new(backend).unwrap();
    for cat in 0..6 {
        app.tui_settings_category = cat;
        app.tui_settings_item = 0;
        let items = vivivi_app::tui::ui::settings::get_category_items(&app, cat);
        for (label, val, desc) in &items {
            assert!(
                !contains_japanese_char(label)
                    && !contains_japanese_char(val)
                    && !contains_japanese_char(desc),
                "TUI 設定カテゴリ {cat} に日本語が含まれています: ({label:?}, {val:?}, {desc:?})"
            );
        }
        terminal
            .draw(|frame| {
                let area = frame.area();
                vivivi_app::tui::ui::settings::render_settings_modal(frame, &app, area);
            })
            .unwrap();
        let text = buffer_text(&terminal);
        assert!(
            !contains_japanese_char(&text),
            "TUI 設定モーダル描画（カテゴリ {cat}）に日本語が含まれています:\n{text}"
        );
    }

    // 2. TUI Filer およびステータスバーの英語描画に日本語が含まれないこと
    let tmp_dir = std::env::temp_dir();
    app.open_filer(Some(&tmp_dir));
    app.status_message = None;
    terminal
        .draw(|frame| {
            let area = frame.area();
            vivivi_app::tui::ui::filer::render_filer(frame, &mut app, area);
        })
        .unwrap();
    let filer_text = buffer_text(&terminal);
    assert!(
        !contains_japanese_char(&filer_text),
        "TUI Filer 英語描画に日本語が含まれています:\n{filer_text}"
    );
    app.close_filer();

    terminal
        .draw(|frame| {
            let area = frame.area();
            vivivi_app::tui::ui::status::render_status_bar(frame, &app, area);
        })
        .unwrap();
    let status_text = buffer_text(&terminal);
    assert!(
        !contains_japanese_char(&status_text),
        "TUI ステータスバー英語描画に日本語が含まれています:\n{status_text}"
    );

    // 3. 日本語モードでは TUI 設定カテゴリに英語括弧併記がないこと
    app.config.general.menu_language = "ja".to_string();
    app.tui_settings_category = 0;
    terminal
        .draw(|frame| {
            let area = frame.area();
            vivivi_app::tui::ui::settings::render_settings_modal(frame, &app, area);
        })
        .unwrap();
    let ja_settings_text = buffer_text(&terminal);
    assert!(!ja_settings_text.contains("(General)"));
    assert!(!ja_settings_text.contains("(Appearance)"));
    assert!(ja_settings_text.contains("一般"));

    // 4. TUI 設定モーダルのカテゴリ 0 / 項目 5 で Space を押すと ja ⇔ en が切り替わること
    app.open_preferences_dialog();
    app.tui_settings_category = 0;
    app.tui_settings_item = 5;
    app.tui_settings_in_items = true;
    vivivi_app::handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE),
    );
    assert_eq!(app.config.general.menu_language, "en");
    assert!(!app.is_ja());
    vivivi_app::handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE),
    );
    assert_eq!(app.config.general.menu_language, "ja");
    assert!(app.is_ja());
}
