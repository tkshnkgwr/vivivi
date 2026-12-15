//! ZIP アーカイブ一覧表示 ＆ Enter 閲覧の `vivivi-app` E2E 統合テスト。

use std::io::Write;
use vivivi_app::{App, AppKeyEvent, KeyCode, KeyModifiers, handle_key_event};
use vivivi_core::{CharEncoding, NewlineType};
use vivivi_modes::SyntaxLang;

#[test]
fn test_app_open_zip_archive_listing_and_enter_opens_entry_read_only_tab() {
    let temp_zip =
        std::env::temp_dir().join(format!("vivivi_app_archive_e2e_{}.zip", std::process::id()));
    let _ = std::fs::remove_file(&temp_zip);

    {
        let file = std::fs::File::create(&temp_zip).unwrap();
        let mut writer = zip::ZipWriter::new(file);
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        writer.start_file("hello.rs", opts).unwrap();
        writer
            .write_all(b"fn hello() -> &'static str {\n    \"world\"\n}\n")
            .unwrap();
        writer.finish().unwrap();
    }

    let mut app = App::new("", None, CharEncoding::Utf8, NewlineType::Lf);
    app.open_file(temp_zip.clone()).unwrap();

    // 1. 一覧バッファが読み取り専用で開かれ、先頭エントリ行にカーソルが合うこと
    assert!(app.is_read_only);
    assert!(app.archive_context.is_some());
    assert!(app.buffer.to_string().contains("hello.rs"));

    // 2. ノーマルモードで Enter を押すと、エントリが新規タブ（読み取り専用・Rust シンタックス）で開くこと
    handle_key_event(
        &mut app,
        AppKeyEvent::new(KeyCode::Enter, KeyModifiers::NONE).into_key_event(),
    );
    assert_eq!(app.tabs.len(), 2);
    assert!(app.is_read_only);
    assert_eq!(app.syntax_lang, SyntaxLang::Rust);
    assert!(app.buffer.to_string().contains("fn hello()"));
    assert!(
        app.virtual_title
            .as_deref()
            .is_some_and(|t| t.ends_with("::hello.rs"))
    );

    // 3. `gt` でアーカイブ一覧タブへ復帰し、archive_context が保持されていること
    app.next_tab();
    assert_eq!(app.active_tab, 0);
    assert!(app.archive_context.is_some());

    let _ = std::fs::remove_file(&temp_zip);
}
