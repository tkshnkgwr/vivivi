//! ZIP アーカイブ一覧取得・Shift-JIS デコード・パストラバーサル無害化の統合テスト。

use std::io::Write;
use vivivi_modes::{
    build_archive_listing, decode_zip_entry_name, is_zip_path_and_magic, list_zip_entries,
    read_zip_entry_bytes, sanitize_archive_entry_name,
};

#[test]
fn test_sanitize_and_decode_shift_jis_entry_name() {
    assert_eq!(
        sanitize_archive_entry_name("../../etc/passwd"),
        "etc/passwd"
    );
    assert_eq!(
        sanitize_archive_entry_name(r"C:\secret\..\docs\readme.md"),
        "docs/readme.md"
    );

    // Shift-JIS バイト列（"日本語.txt"）が文字化けせずデコードされること
    let (sjis_bytes, _, _) = encoding_rs::SHIFT_JIS.encode("ドキュメント/日本語.txt");
    assert_eq!(
        decode_zip_entry_name(&sjis_bytes),
        "ドキュメント/日本語.txt"
    );
}

#[test]
fn test_zip_listing_and_read_entry_bytes() {
    let temp_zip = std::env::temp_dir().join(format!(
        "vivivi_modes_archive_test_{}.zip",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&temp_zip);

    {
        let file = std::fs::File::create(&temp_zip).unwrap();
        let mut writer = zip::ZipWriter::new(file);
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        writer.add_directory("src/", opts).unwrap();
        writer.start_file("src/main.rs", opts).unwrap();
        writer
            .write_all(b"fn main() {\n    println!(\"hi\");\n}\n")
            .unwrap();
        writer.start_file("README.md", opts).unwrap();
        writer.write_all("# テスト\n本文\n".as_bytes()).unwrap();
        writer.finish().unwrap();
    }

    assert!(is_zip_path_and_magic(&temp_zip));

    let entries = list_zip_entries(&temp_zip).expect("ZIP 一覧取得に成功すべき");
    assert_eq!(entries.len(), 3);

    let main_entry = entries
        .iter()
        .find(|e| e.name == "src/main.rs")
        .expect("src/main.rs が含まれるべき");
    assert!(!main_entry.is_dir);

    let bytes = read_zip_entry_bytes(&temp_zip, main_entry.index).expect("展開に成功すべき");
    assert_eq!(
        String::from_utf8(bytes).unwrap(),
        "fn main() {\n    println!(\"hi\");\n}\n"
    );

    let (listing, ctx) = build_archive_listing(&temp_zip, entries);
    assert!(listing.contains("ZIP アーカイブ一覧"));
    assert!(listing.contains("src/main.rs"));
    assert_eq!(ctx.entries.len(), 3);

    let _ = std::fs::remove_file(&temp_zip);
}
