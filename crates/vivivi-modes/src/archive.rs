//! 圧縮ファイル（ZIP アーカイブ）のエントリ一覧取得・安全展開モジュール。
//!
//! 拡張子とマジックバイトにより ZIP ファイルを検知し、Shift-JIS (CP932) 日本語ファイル名の
//! フォールバックデコード、ZIP ボム（サイズ・エントリ数上限）ガード、パストラバーサル無害化を
//! 備えた読み取り専用アーカイブ閲覧基盤を提供します。

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

/// 1 アーカイブあたり読み取る最大エントリ数（異常巨大 ZIP ガード）。
pub const MAX_ARCHIVE_ENTRIES: usize = 10_000;

/// 1 エントリあたりメモリ展開を許可する最大サイズ（50 MiB、ZIP ボム対策）。
pub const MAX_ARCHIVE_ENTRY_BYTES: u64 = 50 * 1024 * 1024;

/// ZIP アーカイブ内の 1 エントリ情報。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveEntry {
    /// アーカイブ内のアーカイブインデックス（`ZipArchive::by_index` 用）
    pub index: usize,
    /// 表示・参照用の正規化済み相対パス（`/` 区切り、パストラバーサル除去済み）
    pub name: String,
    /// 圧縮サイズ（バイト）
    pub compressed_size: u64,
    /// 展開後サイズ（バイト）
    pub uncompressed_size: u64,
    /// ディレクトリエントリかどうか
    pub is_dir: bool,
    /// 更新日時（`YYYY-MM-DD HH:MM` 形式、不明時は `-`）
    pub modified: String,
}

/// アーカイブ一覧バッファに紐づくコンテキスト情報。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveListingContext {
    /// 元となる ZIP ファイルのパス
    pub archive_path: PathBuf,
    /// 取得済みエントリ一覧
    pub entries: Vec<ArchiveEntry>,
    /// バッファの各行（0-indexed）に対応する `entries` のインデックス
    pub line_to_entry: Vec<Option<usize>>,
}

/// 指定パスが `.zip` 拡張子かつ ZIP マジックバイトを持つかどうかを判定します。
pub fn is_zip_path_and_magic(path: &Path) -> bool {
    let is_zip_ext = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("zip"));
    if !is_zip_ext || !path.is_file() {
        return false;
    }

    let Ok(mut file) = File::open(path) else {
        return false;
    };
    let mut magic = [0u8; 4];
    if file.read_exact(&mut magic).is_err() {
        return false;
    }
    // ローカルファイルヘッダ (PK\x03\x04)、空アーカイブ EOCD (PK\x05\x06)、分割アーカイブ (PK\x07\x08)
    matches!(
        magic,
        [0x50, 0x4B, 0x03, 0x04] | [0x50, 0x4B, 0x05, 0x06] | [0x50, 0x4B, 0x07, 0x08]
    )
}

/// ZIP エントリの生ファイル名バイト列をデコードします（UTF-8 優先、失敗時は Shift-JIS / CP932）。
pub fn decode_zip_entry_name(raw_bytes: &[u8]) -> String {
    let decoded = if let Ok(s) = std::str::from_utf8(raw_bytes) {
        s.to_string()
    } else {
        let (cow, _, _) = encoding_rs::SHIFT_JIS.decode(raw_bytes);
        cow.into_owned()
    };
    sanitize_archive_entry_name(&decoded)
}

/// パストラバーサル（`..` や先頭 `/`・`\`・ドライブレター）を除去し、`/` 区切りの安全な相対パスへ正規化します。
pub fn sanitize_archive_entry_name(raw: &str) -> String {
    let normalized = raw.replace('\\', "/");
    let has_trailing_slash = normalized.ends_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for seg in normalized.split('/') {
        if seg.is_empty() || seg == "." || seg.contains(':') {
            continue;
        }
        if seg == ".." {
            parts.pop();
        } else {
            parts.push(seg);
        }
    }
    let mut out = parts.join("/");
    if has_trailing_slash && !out.is_empty() {
        out.push('/');
    }
    out
}

/// ZIP アーカイブ内のエントリ一覧を取得します（ヘッダのみ走査するため高速）。
///
/// # Errors
/// ファイルを開けない、不正な ZIP 形式、またはエントリ数が上限を超える場合にエラーメッセージを返します。
pub fn list_zip_entries(archive_path: &Path) -> Result<Vec<ArchiveEntry>, String> {
    let file = File::open(archive_path).map_err(|e| format!("ZIP ファイルを開けません: {e}"))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| format!("ZIP アーカイブの解析に失敗しました: {e}"))?;

    let total = archive.len();
    if total > MAX_ARCHIVE_ENTRIES {
        return Err(format!(
            "エントリ数が上限 ({MAX_ARCHIVE_ENTRIES} 件) を超えています ({total} 件)"
        ));
    }

    let mut entries = Vec::with_capacity(total);
    for idx in 0..total {
        let entry = archive
            .by_index_raw(idx)
            .map_err(|e| format!("ZIP エントリ #{idx} の読み取りに失敗しました: {e}"))?;
        let name = decode_zip_entry_name(entry.name_raw());
        if name.is_empty() {
            continue;
        }
        let is_dir = entry.is_dir() || name.ends_with('/');
        let modified = entry
            .last_modified()
            .map(|dt| {
                format!(
                    "{:04}-{:02}-{:02} {:02}:{:02}",
                    dt.year(),
                    dt.month(),
                    dt.day(),
                    dt.hour(),
                    dt.minute()
                )
            })
            .unwrap_or_else(|| "-".to_string());

        entries.push(ArchiveEntry {
            index: idx,
            name,
            compressed_size: entry.compressed_size(),
            uncompressed_size: entry.size(),
            is_dir,
            modified,
        });
    }

    // パス昇順（大文字小文字無視）でソートして見やすく整形
    entries.sort_by_key(|a| a.name.to_lowercase());
    Ok(entries)
}

/// ZIP アーカイブ内の指定インデックスのエントリを安全にメモリ展開してバイト列を返します。
///
/// # Errors
/// サイズ上限超過（ZIP ボム対策）、パスワード保護（暗号化）、展開エラー時に日本語エラーを返します。
pub fn read_zip_entry_bytes(archive_path: &Path, entry_index: usize) -> Result<Vec<u8>, String> {
    let file = File::open(archive_path).map_err(|e| format!("ZIP ファイルを開けません: {e}"))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| format!("ZIP アーカイブの解析に失敗しました: {e}"))?;

    let mut entry = archive.by_index(entry_index).map_err(|e| match e {
        zip::result::ZipError::UnsupportedArchive(msg) if msg.contains("Password") => {
            "パスワード保護（暗号化）された ZIP エントリは現在閲覧できません".to_string()
        }
        other => format!("ZIP エントリの展開に失敗しました: {other}"),
    })?;

    if entry.is_dir() {
        return Err("ディレクトリエントリはファイルとして開けません".to_string());
    }
    if entry.size() > MAX_ARCHIVE_ENTRY_BYTES {
        let mb = entry.size() as f64 / (1024.0 * 1024.0);
        return Err(format!(
            "展開後サイズが上限 (50 MB) を超えています ({mb:.1} MB)"
        ));
    }

    let mut buf = Vec::with_capacity((entry.size() as usize).min(1024 * 1024));
    let mut limited = (&mut entry).take(MAX_ARCHIVE_ENTRY_BYTES + 1);
    limited
        .read_to_end(&mut buf)
        .map_err(|e| format!("ZIP エントリの読み込みに失敗しました: {e}"))?;

    if buf.len() as u64 > MAX_ARCHIVE_ENTRY_BYTES {
        return Err("展開データが上限サイズ (50 MB) を超過したため中断しました".to_string());
    }
    Ok(buf)
}

/// バイト数を人間が読みやすいサイズ表記へ整形します。
fn format_human_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    if bytes < 1024 {
        format!("{bytes} B")
    } else if (bytes as f64) < MB {
        format!("{:.1} KB", bytes as f64 / KB)
    } else {
        format!("{:.1} MB", bytes as f64 / MB)
    }
}

/// エントリ一覧から Vim `zip.vim` 風の読み取り専用一覧テキストと行マッピングを構築します。
pub fn build_archive_listing(
    archive_path: &Path,
    entries: Vec<ArchiveEntry>,
) -> (String, ArchiveListingContext) {
    let file_name = archive_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("archive.zip");
    let file_count = entries.iter().filter(|e| !e.is_dir).count();
    let dir_count = entries.len().saturating_sub(file_count);

    let mut lines = Vec::with_capacity(entries.len() + 5);
    let mut line_to_entry = Vec::with_capacity(entries.len() + 5);

    lines.push(format!(
        "\" === ZIP アーカイブ一覧: {file_name} (ファイル {file_count} 件 / フォルダ {dir_count} 件) ==="
    ));
    line_to_entry.push(None);

    lines.push(
        "\" 操作: Enter またはダブルクリックで中身を閲覧（読み取り専用） | / で検索 | :q で閉じる"
            .to_string(),
    );
    line_to_entry.push(None);

    lines.push(format!(
        "\" {:<6} {:>10}  {:<16}  {}",
        "種別", "サイズ", "更新日時", "パス"
    ));
    line_to_entry.push(None);

    lines.push("\"".to_string());
    line_to_entry.push(None);

    if entries.is_empty() {
        lines.push("\" (このアーカイブは空です)".to_string());
        line_to_entry.push(None);
    } else {
        for (i, entry) in entries.iter().enumerate() {
            let kind = if entry.is_dir { "[DIR ]" } else { "[FILE]" };
            let size_str = if entry.is_dir {
                "-".to_string()
            } else {
                format_human_size(entry.uncompressed_size)
            };
            lines.push(format!(
                "{kind} {:>10}  {:<16}  {}",
                size_str, entry.modified, entry.name
            ));
            line_to_entry.push(Some(i));
        }
    }

    let text = lines.join("\n") + "\n";
    let ctx = ArchiveListingContext {
        archive_path: archive_path.to_path_buf(),
        entries,
        line_to_entry,
    };
    (text, ctx)
}
