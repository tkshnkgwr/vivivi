//! `memmap2` による超大容量ファイル（100MB〜1GB超）向け高速閲覧バッファモジュール。
//!
//! ファイル全体をメモリへ展開せず OS のメモリマップドファイル（`mmap`）として参照し、
//! 改行位置のバイトオフセット索引のみを構築して、画面描画に必要な行だけを
//! オンデマンドでデコードします。

use std::fs::File;
use std::path::Path;
use std::sync::Arc;

use memmap2::Mmap;

use crate::encoding::{CharEncoding, NewlineType, detect_encoding, detect_newline};

/// `memmap2` を用いた読み取り専用の超大容量テキストバッファ。
#[derive(Clone)]
pub struct MappedFileBuffer {
    mmap: Arc<Mmap>,
    /// 各行の先頭バイトオフセット（BOM 直後を 0 行目先頭とする）
    line_byte_starts: Arc<Vec<usize>>,
    encoding: CharEncoding,
    encoding_rs: &'static encoding_rs::Encoding,
    newline: NewlineType,
}

impl std::fmt::Debug for MappedFileBuffer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MappedFileBuffer")
            .field("byte_len", &self.mmap.len())
            .field("line_count", &self.line_byte_starts.len())
            .field("encoding", &self.encoding)
            .field("newline", &self.newline)
            .finish()
    }
}

impl MappedFileBuffer {
    /// 指定パスのファイルをメモリマップして [`MappedFileBuffer`] を構築します。
    ///
    /// ファイル全体をコピーせず、`mmap` 上のバイト列から改行オフセットのみを高速走査します。
    pub fn open<P: AsRef<Path>>(path: P) -> std::io::Result<Self> {
        let file = File::open(path)?;
        // SAFETY: 読み取り専用のメモリマップとして参照する。外部プロセスによる同時切り詰め等の
        // リスクはあるが、エディタの大容量閲覧用途における標準的な mmap 利用パターンである。
        let mmap = unsafe { Mmap::map(&file)? };
        let bytes = &mmap[..];

        let (encoding, encoding_rs) = detect_encoding(bytes);
        let bom_len = match encoding {
            CharEncoding::Utf8Bom => 3,
            CharEncoding::Utf16Le | CharEncoding::Utf16Be => 2,
            _ => 0,
        };
        let content_bytes = &bytes[bom_len.min(bytes.len())..];

        // 改行コード判定（先頭 64KB サンプリング）
        let sample_len = content_bytes.len().min(65536);
        let newline = detect_newline(&content_bytes[..sample_len]);

        // 改行バイト位置の高速インデックス構築
        let mut starts = Vec::with_capacity(content_bytes.len() / 64 + 8);
        starts.push(bom_len);
        for (idx, &b) in content_bytes.iter().enumerate() {
            if b == b'\n' {
                starts.push(bom_len + idx + 1);
            }
        }

        Ok(Self {
            mmap: Arc::new(mmap),
            line_byte_starts: Arc::new(starts),
            encoding,
            encoding_rs,
            newline,
        })
    }

    /// マップされたファイルの総バイト数を返します。
    pub fn byte_len(&self) -> usize {
        self.mmap.len()
    }

    /// 検出された文字エンコーディングを返します。
    pub fn encoding(&self) -> CharEncoding {
        self.encoding
    }

    /// 検出された改行コードを返します。
    pub fn newline(&self) -> NewlineType {
        self.newline
    }

    /// ファイル内の総行数を返します（空ファイルでも最低 1 行）。
    pub fn line_count(&self) -> usize {
        self.line_byte_starts.len().max(1)
    }

    /// 指定行（0-based）のテキストをオンデマンドでデコードして返します（末尾の `\r\n` / `\n` は除去）。
    pub fn get_line(&self, line_idx: usize) -> Option<String> {
        let start = *self.line_byte_starts.get(line_idx)?;
        let raw_end = self
            .line_byte_starts
            .get(line_idx + 1)
            .copied()
            .unwrap_or(self.mmap.len());
        if start > raw_end || raw_end > self.mmap.len() {
            return Some(String::new());
        }
        let mut slice = &self.mmap[start..raw_end];
        if slice.ends_with(b"\n") {
            slice = &slice[..slice.len() - 1];
        }
        if slice.ends_with(b"\r") {
            slice = &slice[..slice.len() - 1];
        }
        if self.encoding == CharEncoding::Utf8 || self.encoding == CharEncoding::Utf8Bom {
            Some(String::from_utf8_lossy(slice).into_owned())
        } else {
            let (decoded, _, _) = self.encoding_rs.decode(slice);
            Some(decoded.into_owned())
        }
    }

    /// 指定行（0-based）の文字数（Unicode スカラー値数）を返します。
    pub fn line_len(&self, line_idx: usize) -> usize {
        self.get_line(line_idx)
            .map(|s| s.chars().count())
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mapped_file_buffer_reads_lines_on_demand() {
        let temp_path = std::env::temp_dir().join(format!(
            "vivivi_mmap_test_{}.log",
            std::process::id()
        ));
        std::fs::write(&temp_path, "first line\r\n日本語の2行目\r\nthird line").unwrap();

        let mapped = MappedFileBuffer::open(&temp_path).expect("mmap open should succeed");
        assert_eq!(mapped.encoding(), CharEncoding::Utf8);
        assert_eq!(mapped.newline(), NewlineType::Crlf);
        assert_eq!(mapped.line_count(), 3);
        assert_eq!(mapped.get_line(0).as_deref(), Some("first line"));
        assert_eq!(mapped.get_line(1).as_deref(), Some("日本語の2行目"));
        assert_eq!(mapped.get_line(2).as_deref(), Some("third line"));
        assert_eq!(mapped.get_line(3), None);

        let _ = std::fs::remove_file(&temp_path);
    }
}
