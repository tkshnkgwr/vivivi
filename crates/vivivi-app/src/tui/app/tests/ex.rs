//! Ex コマンド実行・置換・モード切替のテスト群。

use super::*;

#[test]
fn test_expression_substitute_in_app() {
    let text = "price: 100\nprice: 250";
    let mut app = App::new(text, None, CharEncoding::Utf8, NewlineType::Lf);
    let res = app.vi.execute(
        &vivivi_vi::ViCommand::ExCommand("%s/([0-9]+)/$1 * 2/ge".to_string()),
        &mut app.buffer,
        &mut app.cursor,
    );
    assert_eq!(res.message, Some("2 箇所の式置換を行いました".to_string()));
    assert_eq!(app.buffer.to_string(), "price: 200\nprice: 500");
}

#[test]
fn test_encoding_and_newline_ex_commands() {
    let mut app = App::new("hello", None, CharEncoding::Utf8, NewlineType::Lf);

    // :set fenc=sjis
    crate::tui::event::handle_key_event(
        &mut app,
        crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Char(':'),
            crossterm::event::KeyModifiers::empty(),
        ),
    );
    for c in "set fenc=sjis".chars() {
        crate::tui::event::handle_key_event(
            &mut app,
            crossterm::event::KeyEvent::new(
                crossterm::event::KeyCode::Char(c),
                crossterm::event::KeyModifiers::empty(),
            ),
        );
    }
    crate::tui::event::handle_key_event(
        &mut app,
        crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Enter,
            crossterm::event::KeyModifiers::empty(),
        ),
    );
    assert_eq!(app.encoding, CharEncoding::ShiftJis);

    // :set ff=dos
    crate::tui::event::handle_key_event(
        &mut app,
        crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Char(':'),
            crossterm::event::KeyModifiers::empty(),
        ),
    );
    for c in "set ff=dos".chars() {
        crate::tui::event::handle_key_event(
            &mut app,
            crossterm::event::KeyEvent::new(
                crossterm::event::KeyCode::Char(c),
                crossterm::event::KeyModifiers::empty(),
            ),
        );
    }
    crate::tui::event::handle_key_event(
        &mut app,
        crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Enter,
            crossterm::event::KeyModifiers::empty(),
        ),
    );
    assert_eq!(app.newline, NewlineType::Crlf);

    // :e ++enc=euc-jp
    crate::tui::event::handle_key_event(
        &mut app,
        crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Char(':'),
            crossterm::event::KeyModifiers::empty(),
        ),
    );
    for c in "e ++enc=euc-jp".chars() {
        crate::tui::event::handle_key_event(
            &mut app,
            crossterm::event::KeyEvent::new(
                crossterm::event::KeyCode::Char(c),
                crossterm::event::KeyModifiers::empty(),
            ),
        );
    }
    crate::tui::event::handle_key_event(
        &mut app,
        crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Enter,
            crossterm::event::KeyModifiers::empty(),
        ),
    );
    assert_eq!(app.encoding, CharEncoding::EucJp);
    assert_eq!(app.newline, NewlineType::Crlf);

    // :set clipboard=unnamed
    crate::tui::event::handle_key_event(
        &mut app,
        crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Char(':'),
            crossterm::event::KeyModifiers::empty(),
        ),
    );
    for c in "set clipboard=unnamed".chars() {
        crate::tui::event::handle_key_event(
            &mut app,
            crossterm::event::KeyEvent::new(
                crossterm::event::KeyCode::Char(c),
                crossterm::event::KeyModifiers::empty(),
            ),
        );
    }
    crate::tui::event::handle_key_event(
        &mut app,
        crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Enter,
            crossterm::event::KeyModifiers::empty(),
        ),
    );
    assert_eq!(
        app.vi.clipboard_option(),
        vivivi_vi::ClipboardOption::Unnamed
    );
}

#[test]
fn test_se_nu_and_wrap_commands() {
    let mut app = App::new("line1\nline2", None, CharEncoding::Utf8, NewlineType::Lf);

    // デフォルト状態の検証
    assert!(app.show_line_numbers);
    assert!(!app.wrap); // 通常時は nowrap (false)

    // 1. :se nonu で行番号非表示
    crate::tui::event::handle_key_event(
        &mut app,
        crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Char(':'),
            crossterm::event::KeyModifiers::empty(),
        ),
    );
    for c in "se nonu".chars() {
        crate::tui::event::handle_key_event(
            &mut app,
            crossterm::event::KeyEvent::new(
                crossterm::event::KeyCode::Char(c),
                crossterm::event::KeyModifiers::empty(),
            ),
        );
    }
    crate::tui::event::handle_key_event(
        &mut app,
        crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Enter,
            crossterm::event::KeyModifiers::empty(),
        ),
    );
    assert!(!app.show_line_numbers);
    assert!(app.status_message.as_ref().unwrap().contains("OFF"));

    // 2. :se nu で行番号表示
    crate::tui::event::handle_key_event(
        &mut app,
        crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Char(':'),
            crossterm::event::KeyModifiers::empty(),
        ),
    );
    for c in "se nu".chars() {
        crate::tui::event::handle_key_event(
            &mut app,
            crossterm::event::KeyEvent::new(
                crossterm::event::KeyCode::Char(c),
                crossterm::event::KeyModifiers::empty(),
            ),
        );
    }
    crate::tui::event::handle_key_event(
        &mut app,
        crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Enter,
            crossterm::event::KeyModifiers::empty(),
        ),
    );
    assert!(app.show_line_numbers);
    assert!(app.status_message.as_ref().unwrap().contains("ON"));

    // 3. :se wrap で折り返し有効
    crate::tui::event::handle_key_event(
        &mut app,
        crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Char(':'),
            crossterm::event::KeyModifiers::empty(),
        ),
    );
    for c in "se wrap".chars() {
        crate::tui::event::handle_key_event(
            &mut app,
            crossterm::event::KeyEvent::new(
                crossterm::event::KeyCode::Char(c),
                crossterm::event::KeyModifiers::empty(),
            ),
        );
    }
    crate::tui::event::handle_key_event(
        &mut app,
        crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Enter,
            crossterm::event::KeyModifiers::empty(),
        ),
    );
    assert!(app.wrap);
    assert_eq!(app.scroll.1, 0);
    assert!(app.status_message.as_ref().unwrap().contains("ON"));

    // 4. :se nowrap で折り返し無効
    crate::tui::event::handle_key_event(
        &mut app,
        crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Char(':'),
            crossterm::event::KeyModifiers::empty(),
        ),
    );
    for c in "se nowrap".chars() {
        crate::tui::event::handle_key_event(
            &mut app,
            crossterm::event::KeyEvent::new(
                crossterm::event::KeyCode::Char(c),
                crossterm::event::KeyModifiers::empty(),
            ),
        );
    }
    crate::tui::event::handle_key_event(
        &mut app,
        crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Enter,
            crossterm::event::KeyModifiers::empty(),
        ),
    );
    assert!(!app.wrap);
    assert!(app.status_message.as_ref().unwrap().contains("OFF"));

    // 5. :se nu? / :se wrap? で状態確認
    crate::tui::event::handle_key_event(
        &mut app,
        crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Char(':'),
            crossterm::event::KeyModifiers::empty(),
        ),
    );
    for c in "se nu?".chars() {
        crate::tui::event::handle_key_event(
            &mut app,
            crossterm::event::KeyEvent::new(
                crossterm::event::KeyCode::Char(c),
                crossterm::event::KeyModifiers::empty(),
            ),
        );
    }
    crate::tui::event::handle_key_event(
        &mut app,
        crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Enter,
            crossterm::event::KeyModifiers::empty(),
        ),
    );
    assert!(app.status_message.as_ref().unwrap().contains("number"));

    crate::tui::event::handle_key_event(
        &mut app,
        crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Char(':'),
            crossterm::event::KeyModifiers::empty(),
        ),
    );
    for c in "se wrap?".chars() {
        crate::tui::event::handle_key_event(
            &mut app,
            crossterm::event::KeyEvent::new(
                crossterm::event::KeyCode::Char(c),
                crossterm::event::KeyModifiers::empty(),
            ),
        );
    }
    crate::tui::event::handle_key_event(
        &mut app,
        crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Enter,
            crossterm::event::KeyModifiers::empty(),
        ),
    );
    assert!(app.status_message.as_ref().unwrap().contains("nowrap"));
}

#[test]
fn test_ex_substitute_normal_and_expr() {
    let mut app = App::new(
        "apple banana apple\napple cherry apple\ncount: 5\n",
        None,
        Default::default(),
        Default::default(),
    );

    // 1. カレント行 (0行目) の単一置換 (:s/apple/orange/)
    app.cursor.pos = vivivi_core::CursorPosition::new(0, 0);
    crate::tui::event::ex::execute_ex_command(&mut app, "s/apple/orange/");
    assert_eq!(app.buffer.line_text(0).unwrap(), "orange banana apple");
    assert!(
        app.status_message
            .as_ref()
            .unwrap()
            .contains("1 箇所の置換")
    );

    // 2. バッファ全体の全置換 (:%s/apple/grape/g)
    crate::tui::event::ex::execute_ex_command(&mut app, "%s/apple/grape/g");
    assert_eq!(app.buffer.line_text(0).unwrap(), "orange banana grape");
    assert_eq!(app.buffer.line_text(1).unwrap(), "grape cherry grape");
    assert!(
        app.status_message
            .as_ref()
            .unwrap()
            .contains("3 箇所の置換")
    );

    // 3. 大文字小文字無視置換 (:%s/grape/melon/i)
    crate::tui::event::ex::execute_ex_command(&mut app, "%s/GRAPE/melon/i");
    assert_eq!(app.buffer.line_text(0).unwrap(), "orange banana melon");

    // 4. 式置換 (:%s/count: (\d+)/"total: " + ($1 * 10)/e)
    crate::tui::event::ex::execute_ex_command(
        &mut app,
        "%s/count: (\\d+)/\"total: \" + ($1 * 10)/e",
    );
    assert_eq!(app.buffer.line_text(2).unwrap(), "total: 50");
    assert!(
        app.status_message
            .as_ref()
            .unwrap()
            .contains("1 箇所の式置換")
    );

    // 5. Undo による置換巻き戻し
    app.buffer.undo();
    assert_eq!(app.buffer.line_text(2).unwrap(), "count: 5");
}

#[test]
fn test_ex_line_number_jump() {
    let mut app = App::new(
        "line1\nline2\nline3\nline4\nline5",
        None,
        Default::default(),
        Default::default(),
    );

    // :3 で 3行目 (インデックス 2) へジャンプ
    crate::tui::event::ex::execute_ex_command(&mut app, "3");
    assert_eq!(app.cursor.pos.line, 2);
    assert_eq!(app.status_message.as_ref().unwrap(), "3 行目へ移動しました");

    // :1 で 1行目 (インデックス 0) へジャンプ
    crate::tui::event::ex::execute_ex_command(&mut app, "1");
    assert_eq!(app.cursor.pos.line, 0);

    // 行数を超える値 (:100) は最終行へクランプ
    crate::tui::event::ex::execute_ex_command(&mut app, "100");
    assert_eq!(app.cursor.pos.line, 4);
    assert_eq!(app.status_message.as_ref().unwrap(), "5 行目へ移動しました");
}

#[test]
fn test_ex_grep_and_quickfix_navigation() {
    let temp_dir = std::env::temp_dir().join("vivivi_test_grep_ex");
    let _ = std::fs::create_dir_all(&temp_dir);
    let file_a = temp_dir.join("a.rs");
    let file_b = temp_dir.join("b.rs");
    std::fs::write(&file_a, "fn target_fn() {}\n").unwrap();
    std::fs::write(&file_b, "fn other() {\n    target_fn();\n}\n").unwrap();

    let mut app = App::new(
        "",
        Some(file_a.clone()),
        Default::default(),
        Default::default(),
    );

    // :grep target_fn <temp_dir>
    let grep_cmd = format!("grep target_fn {}", temp_dir.display());
    crate::tui::event::ex::execute_ex_command(&mut app, &grep_cmd);
    assert!(app.show_preview);
    assert!(app.preview_lines.iter().any(|l| l.contains("target_fn")));
    assert!(app.vi.grep_session.is_some());

    // :cnext
    crate::tui::event::ex::execute_ex_command(&mut app, "cnext");
    assert!(app.status_message.as_ref().unwrap().contains("[2/2]"));

    // :cprev
    crate::tui::event::ex::execute_ex_command(&mut app, "cprev");
    assert!(app.status_message.as_ref().unwrap().contains("[1/2]"));

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_ex_marks_and_tags_and_fold_and_undofile() {
    let mut app = App::new(
        "fn outer() {\n    fn inner() {\n        let x = 1;\n    }\n}\n",
        Some(PathBuf::from("test_file.rs")),
        Default::default(),
        Default::default(),
    );

    // 1. :marks (空時)
    crate::tui::event::ex::execute_ex_command(&mut app, "marks");
    assert_eq!(
        app.status_message.as_ref().unwrap(),
        "登録されているマークはありません"
    );

    // マーク 'a' を設定後、:marks を実行
    app.vi.execute(
        &vivivi_vi::ViCommand::SetMark('a'),
        &mut app.buffer,
        &mut app.cursor,
    );
    crate::tui::event::ex::execute_ex_command(&mut app, "marks");
    assert!(app.status_message.as_ref().unwrap().contains("'a':"));

    // 2. :fold (インデント折り畳み検出)
    crate::tui::event::ex::execute_ex_command(&mut app, "fold");
    assert!(
        app.status_message
            .as_ref()
            .unwrap()
            .contains("コード折り畳み:")
    );

    // 3. :undofile
    crate::tui::event::ex::execute_ex_command(&mut app, "undofile");
    assert!(
        app.status_message
            .as_ref()
            .unwrap()
            .contains("永続 undofile を保存しました")
    );
    let undofile_path = PathBuf::from(".test_file.rs.undofile");
    if undofile_path.exists() {
        let _ = std::fs::remove_file(undofile_path);
    }
}

#[test]
fn test_ex_diff_with_external_file() {
    let temp_dir = std::env::temp_dir().join("vivivi_test_diff_ex");
    let _ = std::fs::create_dir_all(&temp_dir);
    let other_file = temp_dir.join("other.txt");
    std::fs::write(&other_file, "Line A\nLine B\n").unwrap();

    let mut app = App::new(
        "Line A\nLine MODIFIED\n",
        None,
        Default::default(),
        Default::default(),
    );

    let diff_cmd = format!("diff {}", other_file.display());
    crate::tui::event::ex::execute_ex_command(&mut app, &diff_cmd);
    assert!(app.show_preview);
    assert!(app.preview_lines.iter().any(|l| l.contains("-Line B")));
    assert!(
        app.preview_lines
            .iter()
            .any(|l| l.contains("+Line MODIFIED"))
    );

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_vi_folding_commands_and_render() {
    let code = "fn main() {\n    let a = 1;\n    let b = 2;\n    println!(\"{}\", a + b);\n}\n";
    let mut app = App::new(code, None, Default::default(), Default::default());

    // 1. :fold でブロック検出
    crate::tui::event::ex::execute_ex_command(&mut app, "fold");
    assert_eq!(app.vi.fold_manager.folds.len(), 1);
    assert!(app.vi.fold_manager.folds[0].is_open);

    // 2. カーソルを行 1 (1-based: 2行目) に移動して 'zc' で閉じる
    app.cursor.pos.line = 1;
    app.feed_vi_char('z');
    app.feed_vi_char('c');
    assert!(!app.vi.fold_manager.folds[0].is_open);
    assert!(app.vi.fold_manager.is_line_hidden(2));
    assert!(app.vi.fold_manager.is_line_hidden(3));

    // 3. 'zo' で再度開く
    app.feed_vi_char('z');
    app.feed_vi_char('o');
    assert!(app.vi.fold_manager.folds[0].is_open);
    assert!(!app.vi.fold_manager.is_line_hidden(2));

    // 4. 'za' でトグル
    app.feed_vi_char('z');
    app.feed_vi_char('a');
    assert!(!app.vi.fold_manager.folds[0].is_open);

    // 5. 'zR' ですべて展開
    app.feed_vi_char('z');
    app.feed_vi_char('R');
    assert!(app.vi.fold_manager.folds[0].is_open);
}

#[test]
fn test_ex_update_commands() {
    let mut app = App::new("test content", None, Default::default(), Default::default());

    // 1. :checkupdate コマンドのディスパッチ
    crate::tui::event::ex::execute_ex_command(&mut app, "checkupdate");
    assert!(app.status_message.as_ref().unwrap().contains("確認中"));

    // 2. :update (利用可能な更新がない場合)
    crate::tui::event::ex::execute_ex_command(&mut app, "update");
    assert!(
        app.status_message
            .as_ref()
            .unwrap()
            .contains("利用可能な更新がありません")
            || app
                .status_message
                .as_ref()
                .unwrap()
                .contains("ダウンロード")
    );

    // 3. :restart (未準備の場合のエラーハンドリング)
    crate::tui::event::ex::execute_ex_command(&mut app, "restart");
    assert!(
        app.status_message
            .as_ref()
            .unwrap()
            .contains("再起動エラー")
            || app
                .status_message
                .as_ref()
                .unwrap()
                .contains("準備できていません")
    );
}

#[test]
fn test_ex_hex_mode_toggle_and_edit() {
    let mut app = App::new("ABCDEF", None, Default::default(), Default::default());

    // 1. :hex でバイナリモードへ移行
    crate::tui::event::ex::execute_ex_command(&mut app, "hex");
    assert!(app.is_hex_mode);
    assert!(app.hex_doc.is_some());
    assert_eq!(app.hex_doc.as_ref().unwrap().data(), b"ABCDEF");

    // 2. Tab キーで ASCII ペインへ切り替え
    crate::tui::event::handle_key_event(
        &mut app,
        crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Tab,
            crossterm::event::KeyModifiers::empty(),
        ),
    );
    assert_eq!(app.hex_cursor.pane, vivivi_modes::hex::HexPane::Ascii);

    // 3. 'Z' を入力して 0 バイト目を置換 ('A' -> 'Z')
    crate::tui::event::handle_key_event(
        &mut app,
        crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Char('Z'),
            crossterm::event::KeyModifiers::empty(),
        ),
    );
    assert_eq!(app.hex_doc.as_ref().unwrap().data(), b"ZBCDEF");

    // 4. :text でテキストモードへ復帰
    crate::tui::event::ex::execute_ex_command(&mut app, "text");
    assert!(!app.is_hex_mode);
    assert_eq!(app.buffer.to_string(), "ZBCDEF");
}

#[test]
fn test_ex_lsp_commands() {
    let mut app = App::new("fn main() {}", None, Default::default(), Default::default());

    // 1. :lsp diag でパネルをトグル
    assert!(!app.lsp_show_diagnostics_panel);
    crate::tui::event::ex::execute_ex_command(&mut app, "lsp diag");
    assert!(app.lsp_show_diagnostics_panel);
    crate::tui::event::ex::execute_ex_command(&mut app, "lsp diag");
    assert!(!app.lsp_show_diagnostics_panel);

    // 2. :lsp stop (未起動時)
    crate::tui::event::ex::execute_ex_command(&mut app, "lsp stop");
    assert!(
        app.status_message
            .as_ref()
            .unwrap()
            .contains("起動していません")
    );

    // 3. :lsp comp (未起動時)
    crate::tui::event::ex::execute_ex_command(&mut app, "lsp comp");
    assert!(
        app.status_message
            .as_ref()
            .unwrap()
            .contains("起動していません")
    );

    // 4. :set ft=java / :set ft=plsql / :set ft=hosts / :set ft=cron
    crate::tui::event::ex::execute_ex_command(&mut app, "set ft=java");
    assert_eq!(app.syntax_lang, vivivi_modes::SyntaxLang::Java);
    crate::tui::event::ex::execute_ex_command(&mut app, "set ft=plsql");
    assert_eq!(app.syntax_lang, vivivi_modes::SyntaxLang::PlSql);
    crate::tui::event::ex::execute_ex_command(&mut app, "set ft=hosts");
    assert_eq!(app.syntax_lang, vivivi_modes::SyntaxLang::Hosts);
    crate::tui::event::ex::execute_ex_command(&mut app, "set ft=cron");
    assert_eq!(app.syntax_lang, vivivi_modes::SyntaxLang::Cron);
}

#[test]
fn test_ex_treesitter_and_smartselect() {
    let code = "fn main() {\n    let answer = 42;\n}\n";
    let mut app = App::new(code, None, Default::default(), Default::default());
    app.syntax_lang = vivivi_modes::SyntaxLang::Rust;
    let mut ts = vivivi_modes::TreeSitterEngine::new();
    assert!(ts.set_language(vivivi_modes::SyntaxLang::Rust));
    ts.parse(code);
    app.treesitter = Some(ts);

    // 1. :ast コマンドで構文木プレビュー表示
    crate::tui::event::ex::execute_ex_command(&mut app, "ast");
    assert!(app.show_preview);
    assert!(
        app.preview_lines
            .iter()
            .any(|l| l.contains("function_item") || l.contains("source_file"))
    );

    // 2. スマート選択拡大 (:smartselect expand)
    app.cursor.pos.line = 1;
    app.cursor.pos.col = 8; // "let ans|wer = 42;"
    crate::tui::event::ex::execute_ex_command(&mut app, "smartselect expand");
    assert_eq!(app.mode(), vivivi_vi::ViMode::Visual);
    assert!(app.current_smart_selection.is_some());

    // 3. キーイベントによるスマート選択 (Alt+Up / Alt+Down)
    let alt_up = crossterm::event::KeyEvent::new(
        crossterm::event::KeyCode::Up,
        crossterm::event::KeyModifiers::ALT,
    );
    crate::tui::event::handle_key_event(&mut app, alt_up);
    assert!(app.current_smart_selection.is_some());

    let alt_down = crossterm::event::KeyEvent::new(
        crossterm::event::KeyCode::Down,
        crossterm::event::KeyModifiers::ALT,
    );
    crate::tui::event::handle_key_event(&mut app, alt_down);
    assert!(app.current_smart_selection.is_some());
}

#[test]
fn test_command_and_search_history_up_down_in_app() {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    let mut app = App::new(
        "first line\nsecond line\nthird line\n",
        None,
        Default::default(),
        Default::default(),
    );

    // 1. :se nu と :se nonu を順番に入力・実行
    for cmd in [":se nu", ":se nonu"] {
        for ch in cmd.chars() {
            crate::tui::event::handle_key_event(
                &mut app,
                KeyEvent::new(KeyCode::Char(ch), KeyModifiers::empty()),
            );
        }
        crate::tui::event::handle_key_event(
            &mut app,
            KeyEvent::new(KeyCode::Enter, KeyModifiers::empty()),
        );
    }
    assert!(!app.show_line_numbers);

    // 2. ':' を押して Up キーを2回押し、過去の ":se nu" を呼び出して Enter で再実行
    crate::tui::event::handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Char(':'), KeyModifiers::empty()),
    );
    crate::tui::event::handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Up, KeyModifiers::empty()),
    );
    assert_eq!(
        app.vi.parser().command_line_buffer(),
        Some((&':', "se nonu"))
    );
    crate::tui::event::handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Up, KeyModifiers::empty()),
    );
    assert_eq!(app.vi.parser().command_line_buffer(), Some((&':', "se nu")));
    crate::tui::event::handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::empty()),
    );
    assert!(app.show_line_numbers);

    // 3. '/' 検索の履歴も Up / Down で選択できることを確認
    for pat in ["/first", "/third"] {
        for ch in pat.chars() {
            crate::tui::event::handle_key_event(
                &mut app,
                KeyEvent::new(KeyCode::Char(ch), KeyModifiers::empty()),
            );
        }
        crate::tui::event::handle_key_event(
            &mut app,
            KeyEvent::new(KeyCode::Enter, KeyModifiers::empty()),
        );
    }
    assert_eq!(app.cursor.pos.line, 2);

    crate::tui::event::handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Char('/'), KeyModifiers::empty()),
    );
    crate::tui::event::handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Up, KeyModifiers::empty()),
    );
    assert_eq!(app.vi.parser().command_line_buffer(), Some((&'/', "third")));
    crate::tui::event::handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Up, KeyModifiers::empty()),
    );
    assert_eq!(app.vi.parser().command_line_buffer(), Some((&'/', "first")));
    crate::tui::event::handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Down, KeyModifiers::empty()),
    );
    assert_eq!(app.vi.parser().command_line_buffer(), Some((&'/', "third")));
    crate::tui::event::handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::empty()),
    );
}

#[test]
fn test_key_entry_substitute_reports_exact_count() {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    let mut app = App::new(
        "abc foo abc\nabc bar\n",
        None,
        CharEncoding::Utf8,
        NewlineType::Lf,
    );

    let send_cmd = |app: &mut App, text: &str| {
        crate::tui::event::handle_key_event(
            app,
            KeyEvent::new(KeyCode::Char(':'), KeyModifiers::empty()),
        );
        for ch in text.chars() {
            crate::tui::event::handle_key_event(
                app,
                KeyEvent::new(KeyCode::Char(ch), KeyModifiers::empty()),
            );
        }
        crate::tui::event::handle_key_event(
            app,
            KeyEvent::new(KeyCode::Enter, KeyModifiers::empty()),
        );
    };

    // 現在行の :s/abc/xyz/g が2件置換し、ステータスも2件であること
    send_cmd(&mut app, "s/abc/xyz/g");
    assert_eq!(app.buffer.get_line(0).as_deref(), Some("xyz foo xyz"));
    assert_eq!(app.buffer.get_line(1).as_deref(), Some("abc bar"));
    assert_eq!(
        app.status_message.as_deref(),
        Some("2 箇所の置換を行いました")
    );

    // 任意デリミタ (:s#bar#baz#) と全体置換 (:%s/xyz/XYZ/g) の確認
    send_cmd(&mut app, "%s#xyz#XYZ#g");
    assert_eq!(app.buffer.get_line(0).as_deref(), Some("XYZ foo XYZ"));
    assert_eq!(
        app.status_message.as_deref(),
        Some("2 箇所の置換を行いました")
    );

    // コマンド履歴も保持されていること
    crate::tui::event::handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Char(':'), KeyModifiers::empty()),
    );
    crate::tui::event::handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Up, KeyModifiers::empty()),
    );
    assert_eq!(
        app.vi.parser().command_line_buffer(),
        Some((&':', "%s#xyz#XYZ#g"))
    );
}

#[test]
fn test_ex_sort_command_variants() {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    let mut app = App::new(
        "cherry\napple\nBanana\napple\n",
        None,
        CharEncoding::Utf8,
        NewlineType::Lf,
    );

    // 1. :sort（末尾の改行後空行はソート対象に含めない）
    crate::tui::event::execute_ex_command(&mut app, "sort");
    assert_eq!(app.buffer.to_string(), "Banana\napple\napple\ncherry\n");
    assert_eq!(app.status_message.as_deref(), Some("4 行をソートしました"));

    // 2. :sort! i u（逆順・大文字小文字無視・重複除去）
    crate::tui::event::execute_ex_command(&mut app, "sort! iu");
    assert_eq!(app.buffer.to_string(), "cherry\nBanana\napple\n");

    // 3. 範囲指定 :2,4sort および数値ソート :sort n
    let mut num_app = App::new(
        "header\n20 beta\n3 alpha\n100 gamma\n",
        None,
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    crate::tui::event::execute_ex_command(&mut num_app, "2,4sort n");
    assert_eq!(
        num_app.buffer.to_string(),
        "header\n3 alpha\n20 beta\n100 gamma\n"
    );

    // 4. Undo で元に戻せること
    crate::tui::event::handle_key_event(
        &mut num_app,
        KeyEvent::new(KeyCode::Char('u'), KeyModifiers::empty()),
    );
    assert_eq!(
        num_app.buffer.to_string(),
        "header\n20 beta\n3 alpha\n100 gamma\n"
    );
}

#[test]
fn test_visual_selection_ex_zenkaku_and_insbeg() {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    let send_keys = |app: &mut App, s: &str| {
        for ch in s.chars() {
            crate::tui::event::handle_key_event(
                app,
                KeyEvent::new(KeyCode::Char(ch), KeyModifiers::empty()),
            );
        }
    };
    let send_enter = |app: &mut App| {
        crate::tui::event::handle_key_event(
            app,
            KeyEvent::new(KeyCode::Enter, KeyModifiers::empty()),
        );
    };

    // 1. 行選択 (V + j) -> :zenkaku -> Enter で選択した1〜2行目のみ全角化されること
    let mut app = App::new("abc\ndef\nghi", None, CharEncoding::Utf8, NewlineType::Lf);
    send_keys(&mut app, "Vj:zenkaku");
    send_enter(&mut app);
    assert_eq!(app.buffer.to_string(), "ａｂｃ\nｄｅｆ\nghi");
    assert_eq!(app.cursor.anchor, None);
    assert_eq!(app.vi.mode(), vivivi_vi::ViMode::Normal);

    // 2. 文字選択 (v + l + l) -> :zenkaku -> Enter で選択した3文字のみ全角化されること
    let mut app_char = App::new("abcdef", None, CharEncoding::Utf8, NewlineType::Lf);
    send_keys(&mut app_char, "vll:zenkaku");
    send_enter(&mut app_char);
    assert_eq!(app_char.buffer.to_string(), "ａｂｃdef");
    assert_eq!(app_char.cursor.anchor, None);

    // 3. 矩形選択 (Ctrl-v + j + l) -> :zenkaku -> Enter で矩形範囲のみ全角化されること
    let mut app_block = App::new(
        "abcd\nefgh\nijkl",
        None,
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    crate::tui::event::handle_key_event(
        &mut app_block,
        KeyEvent::new(KeyCode::Char('v'), KeyModifiers::CONTROL),
    );
    send_keys(&mut app_block, "jl:zenkaku");
    send_enter(&mut app_block);
    assert_eq!(app_block.buffer.to_string(), "ａｂcd\nｅｆgh\nijkl");

    // 4. 行選択 (j + V + j) -> :insbeg //  -> Enter で2〜3行目のみ行頭挿入されること
    let mut app_ins = App::new(
        "first\nsecond\nthird\nfourth",
        None,
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    send_keys(&mut app_ins, "jVj:insbeg // ");
    send_enter(&mut app_ins);
    assert_eq!(
        app_ins.buffer.to_string(),
        "first\n// second\n// third\nfourth"
    );
}

#[test]
fn test_ex_line_range_prefix_text_commands() {
    // 1. :2,3zenkaku（行番号範囲指定）
    let mut app = App::new(
        "line1\nline2\nline3\nline4",
        None,
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    crate::tui::event::execute_ex_command(&mut app, "2,3zenkaku");
    assert_eq!(
        app.buffer.to_string(),
        "line1\nｌｉｎｅ２\nｌｉｎｅ３\nline4"
    );

    // 2. :2,3insbeg -  および :.,$insend ;
    let mut app2 = App::new("a\nb\nc\nd", None, CharEncoding::Utf8, NewlineType::Lf);
    crate::tui::event::execute_ex_command(&mut app2, "2,3insbeg - ");
    assert_eq!(app2.buffer.to_string(), "a\n- b\n- c\nd");
    app2.cursor.pos.line = 2; // 3行目 (0-based = 2)
    crate::tui::event::execute_ex_command(&mut app2, ".,$insend ;");
    assert_eq!(app2.buffer.to_string(), "a\n- b\n- c;\nd;");

    // 3. 単一行指定 :2toupper および :%tolower
    let mut app3 = App::new("foo\nbar\nbaz", None, CharEncoding::Utf8, NewlineType::Lf);
    crate::tui::event::execute_ex_command(&mut app3, "2toupper");
    assert_eq!(app3.buffer.to_string(), "foo\nBAR\nbaz");
    crate::tui::event::execute_ex_command(&mut app3, "%tolower");
    assert_eq!(app3.buffer.to_string(), "foo\nbar\nbaz");

    // 4. :2,3align = および :2,3renumber 10 5
    let mut app4 = App::new(
        "skip = 0\na = 1\nbbb = 2\nend = 9",
        None,
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    crate::tui::event::execute_ex_command(&mut app4, "2,3align =");
    assert_eq!(app4.buffer.line_text(0).unwrap(), "skip = 0");
    assert_eq!(app4.buffer.line_text(1).unwrap(), "a   = 1");
    assert_eq!(app4.buffer.line_text(2).unwrap(), "bbb = 2");
    assert_eq!(app4.buffer.line_text(3).unwrap(), "end = 9");

    let mut app5 = App::new(
        "1. keep\n1. first\n1. second\n1. tail",
        None,
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    crate::tui::event::execute_ex_command(&mut app5, "2,3renumber 10 5");
    assert_eq!(
        app5.buffer.to_string(),
        "1. keep\n10. first\n15. second\n1. tail"
    );

    // 5. Read-Only モードでは :zenkaku / :insbeg が拒否されること
    let mut ro_app = App::new("abc\ndef", None, CharEncoding::Utf8, NewlineType::Lf);
    ro_app.is_read_only = true;
    crate::tui::event::execute_ex_command(&mut ro_app, "zenkaku");
    crate::tui::event::execute_ex_command(&mut ro_app, "insbeg // ");
    assert_eq!(ro_app.buffer.to_string(), "abc\ndef");
}

#[test]
fn test_tsv_file_opens_in_csv_mode_with_tab_delimiter() {
    let temp_dir = std::env::temp_dir().join(format!("vivivi_test_tsv_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&temp_dir);
    let tsv_path = temp_dir.join("sample.tsv");
    std::fs::write(&tsv_path, "id\tname\tscore\n1\tAlice\t95\n").expect("TSVファイル作成");

    let mut app = App::new("", None, CharEncoding::Utf8, NewlineType::Lf);
    app.open_file(tsv_path.clone())
        .expect("TSVファイル読み込み");

    assert!(
        app.is_csv_active,
        "TSV読み込み時にCSVモードが有効化されること"
    );
    assert_eq!(
        app.csv_mode.options.delimiter,
        vivivi_modes::Delimiter::Tab,
        "TSV読み込み時の区切り文字がTabであること"
    );

    // :tsv でオフ→再度オンができること
    crate::tui::event::execute_ex_command(&mut app, "tsv");
    assert!(!app.is_csv_active);
    let off_msg = app.status_message.clone().unwrap_or_default();
    assert!(
        off_msg.contains("TSV"),
        "TSV解除メッセージであること: {off_msg}"
    );
    crate::tui::event::execute_ex_command(&mut app, "tsv");
    assert!(app.is_csv_active);
    assert_eq!(app.csv_mode.options.delimiter, vivivi_modes::Delimiter::Tab);
    let on_msg = app.status_message.clone().unwrap_or_default();
    assert!(
        on_msg.contains("[TSV]"),
        "TSV有効メッセージに[TSV]が含まれること: {on_msg}"
    );
    assert!(
        !on_msg.contains("[CSV]"),
        "TSV有効メッセージに[CSV]が混在しないこと: {on_msg}"
    );

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_command_and_search_history_persistence_roundtrip() {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    let temp_dir = std::env::temp_dir().join(format!("vivivi_hist_persist_{}", std::process::id()));
    let hist_path = temp_dir.join("history.toml");

    // 1. 元の App インスタンスでコマンドと検索を実行して保存
    let mut app1 = App::new(
        "alpha\nbeta\ngamma\n",
        None,
        Default::default(),
        Default::default(),
    );
    for input in [":set nu", ":set nonu", "/alpha", "/gamma"] {
        for ch in input.chars() {
            crate::tui::event::handle_key_event(
                &mut app1,
                KeyEvent::new(KeyCode::Char(ch), KeyModifiers::empty()),
            );
        }
        crate::tui::event::handle_key_event(
            &mut app1,
            KeyEvent::new(KeyCode::Enter, KeyModifiers::empty()),
        );
    }
    app1.save_command_history_to(&hist_path)
        .expect("history save should succeed");

    // 2. 別 App インスタンスで復元し、':' / '/' の Up / Down で選択できることを検証
    let mut app2 = App::new(
        "alpha\nbeta\ngamma\n",
        None,
        Default::default(),
        Default::default(),
    );
    app2.load_command_history_from(&hist_path);

    crate::tui::event::handle_key_event(
        &mut app2,
        KeyEvent::new(KeyCode::Char(':'), KeyModifiers::empty()),
    );
    crate::tui::event::handle_key_event(
        &mut app2,
        KeyEvent::new(KeyCode::Up, KeyModifiers::empty()),
    );
    assert_eq!(
        app2.vi.parser().command_line_buffer(),
        Some((&':', "set nonu"))
    );
    crate::tui::event::handle_key_event(
        &mut app2,
        KeyEvent::new(KeyCode::Up, KeyModifiers::empty()),
    );
    assert_eq!(
        app2.vi.parser().command_line_buffer(),
        Some((&':', "set nu"))
    );
    crate::tui::event::handle_key_event(
        &mut app2,
        KeyEvent::new(KeyCode::Down, KeyModifiers::empty()),
    );
    assert_eq!(
        app2.vi.parser().command_line_buffer(),
        Some((&':', "set nonu"))
    );
    crate::tui::event::handle_key_event(
        &mut app2,
        KeyEvent::new(KeyCode::Esc, KeyModifiers::empty()),
    );

    crate::tui::event::handle_key_event(
        &mut app2,
        KeyEvent::new(KeyCode::Char('/'), KeyModifiers::empty()),
    );
    crate::tui::event::handle_key_event(
        &mut app2,
        KeyEvent::new(KeyCode::Up, KeyModifiers::empty()),
    );
    assert_eq!(
        app2.vi.parser().command_line_buffer(),
        Some((&'/', "gamma"))
    );
    crate::tui::event::handle_key_event(
        &mut app2,
        KeyEvent::new(KeyCode::Up, KeyModifiers::empty()),
    );
    assert_eq!(
        app2.vi.parser().command_line_buffer(),
        Some((&'/', "alpha"))
    );

    let _ = std::fs::remove_dir_all(&temp_dir);
}
