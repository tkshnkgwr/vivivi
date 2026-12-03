//! Lv.2 大容量軽量モード（LargeFile Mode）の自動発動・裏処理抑制・CSV 差分更新の統合テスト。

use std::path::PathBuf;

use vivivi_app::tui::app::{App, LARGE_FILE_CSV_SAMPLE_LINES, LARGE_FILE_THRESHOLD_LINES};
use vivivi_core::{CharEncoding, NewlineType};

#[test]
fn test_large_file_mode_auto_activates_over_line_threshold_and_throttles_heavy_ops() {
    let line_count = LARGE_FILE_THRESHOLD_LINES + 5;
    let large_text = "fn f() {}\n".repeat(line_count);
    let mut app = App::new(
        &large_text,
        Some(PathBuf::from("huge.rs")),
        CharEncoding::Utf8,
        NewlineType::Lf,
    );

    // 5万行超で大容量軽量モードが自動発動すること
    assert!(app.is_large_file_mode);
    // Tree-sitter / ChangeTracker / Outline が自動抑制されていること
    assert!(app.treesitter.is_none());
    assert!(!app.change_tracker.enabled);
    app.refresh_outline();
    assert!(app.outline_items.is_empty());

    // 編集してもクラッシュダンプの全本文コピーが抑制されること
    app.insert_text_at_cursor("// edit\n");
    assert!(app.collect_unsaved_crash_dump_entries().is_empty());
    app.sync_crash_dump_snapshot();
    assert_eq!(app.crash_dump_signature, 0);

    // LSP 起動も抑制されること
    app.start_lsp(Some("rust-analyzer"));
    assert!(app.lsp_manager.is_none());
    assert!(
        app.status_message
            .as_deref()
            .is_some_and(|m| m.contains("[LargeFile]"))
    );
}

#[test]
fn test_large_file_mode_csv_sampling_and_visible_diff_update() {
    // 先頭 1,000 行は短いセル、1,100 行目以降に長いセルを配置
    let mut text = String::new();
    for i in 0..(LARGE_FILE_CSV_SAMPLE_LINES + 120) {
        if i == LARGE_FILE_CSV_SAMPLE_LINES + 50 {
            text.push_str("id,VERY_LONG_CELL_VALUE_AFTER_1000\n");
        } else {
            text.push_str("1,abc\n");
        }
    }

    let mut app = App::new(
        &text,
        Some(PathBuf::from("big.csv")),
        CharEncoding::Utf8,
        NewlineType::Lf,
    );
    assert!(app.is_csv_active);

    // :largemode で大容量モードを ON にすると先頭 1,000 行サンプリングへ切替
    app.execute_ex("largemode");
    assert!(app.is_large_file_mode);
    assert_eq!(app.csv_mode.column_widths[1], 3); // "abc" の幅3のみ（1,050行目の長セルはまだ未走査）

    // 可視範囲が 1,050 行目付近へ移動すると差分拡張されること
    app.update_csv_widths_for_visible_range(LARGE_FILE_CSV_SAMPLE_LINES + 40, 20);
    assert_eq!(
        app.csv_mode.column_widths[1],
        "VERY_LONG_CELL_VALUE_AFTER_1000".len()
    );

    // 再度 :largemode で通常モードへ戻せること
    app.execute_ex("largemode");
    assert!(!app.is_large_file_mode);
}
