//! 読み込み専用モード（Read-Only: `-R` / `:view` / `:set ro` / OS 属性自動検知）の統合テスト。

use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use vivivi_app::tui::app::App;
use vivivi_core::{CharEncoding, NewlineType};
use vivivi_vi::ViMode;

fn temp_test_file(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    std::env::temp_dir().join(format!(
        "vivivi_ro_test_{}_{}_{name}",
        std::process::id(),
        nanos
    ))
}

#[test]
fn test_read_only_mode_blocks_edits_and_normal_write_but_allows_force_write() {
    let path = temp_test_file("sample.txt");
    fs::write(&path, "hello world").expect("テストファイル作成失敗");

    let mut app = App::new(
        "hello world",
        Some(path.clone()),
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    assert!(!app.is_read_only);

    // :set ro で読み込み専用モードへ移行
    app.execute_ex("set ro");
    assert!(app.is_read_only);
    assert!(app.tabs[0].display_title().starts_with("🔒 "));

    // 挿入モード移行・削除・直接挿入はブロックされる
    app.feed_vi_char('i');
    assert_eq!(app.mode(), ViMode::Normal);
    app.feed_vi_char('x');
    assert_eq!(app.buffer.to_string(), "hello world");
    app.insert_text_at_cursor("XYZ");
    assert_eq!(app.buffer.to_string(), "hello world");

    // 移動やヤンクは読み込み専用でも許可される
    app.feed_vi_char('l');
    assert_eq!(app.cursor_pos().col, 1);
    app.feed_vi_char('y');
    app.feed_vi_char('y');
    assert_eq!(app.buffer.to_string(), "hello world");

    // 通常 :w は拒否される
    assert!(app.save_file().is_err());

    // :set noro で解除すれば編集可能になり、再度 :set ro しても :w! で強制保存できる
    app.execute_ex("set noro");
    assert!(!app.is_read_only);
    app.insert_text_at_cursor("!");
    assert_eq!(app.buffer.to_string(), "h!ello world");

    app.execute_ex("set ro");
    assert!(app.save_file().is_err());
    app.execute_ex("w!");
    assert_eq!(
        fs::read_to_string(&path).expect("保存確認失敗"),
        "h!ello world"
    );

    let _ = fs::remove_file(&path);
}

#[test]
fn test_os_readonly_attribute_auto_detected_and_view_command() {
    let path = temp_test_file("os_readonly.txt");
    fs::write(&path, "protected content").expect("テストファイル作成失敗");

    // OS の読み取り専用属性を付与
    let mut perms = fs::metadata(&path)
        .expect("metadata 取得失敗")
        .permissions();
    perms.set_readonly(true);
    fs::set_permissions(&path, perms).expect("readonly 属性付与失敗");

    let mut app = App::new("", None, CharEncoding::Utf8, NewlineType::Lf);
    app.open_file(path.clone()).expect("open_file 失敗");
    assert!(app.is_read_only);
    assert!(
        app.status_message
            .as_deref()
            .is_some_and(|m| m.contains("[RO]"))
    );

    // :view コマンドでも読み込み専用で開けること
    let mut app2 = App::new("", None, CharEncoding::Utf8, NewlineType::Lf);
    app2.execute_ex(&format!("view {}", path.display()));
    assert!(app2.is_read_only);
    assert_eq!(app2.buffer.to_string(), "protected content");

    // クリーンアップ（Windows では削除前に readonly 解除が必要）
    let mut restore_perms = fs::metadata(&path)
        .expect("metadata 取得失敗")
        .permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    restore_perms.set_readonly(false);
    let _ = fs::set_permissions(&path, restore_perms);
    let _ = fs::remove_file(&path);
}
