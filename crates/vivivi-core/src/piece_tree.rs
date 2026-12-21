//! Piece Table / Piece Tree ＋ `memmap2` による超大容量ファイル（100MB〜1GB超）向け
//! 完全編集対応テキストバッファモジュール（Lv.3）。
//!
//! 元ファイルは `memmap2::Mmap` によりゼロコピーで不変参照し、編集で追加された文字列のみを
//! 追記専用バッファ（`add_buffer`）へ格納します。論理テキストはチャンク分割されたピース列で
//! 表現し、累積文字数・累積改行数に対する二分探索 ($O(\log P)$) で高速な行取得・座標変換・
//! 挿入・削除・ストリーミング保存を実現します。

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::sync::Arc;

use memmap2::Mmap;

use crate::encoding::{CharEncoding, NewlineType, detect_encoding, detect_newline};

/// 元ファイルを初期分割するチャンクサイズ目安（64 KiB）。
/// 1 GiB ファイルでもピース数は約 16,384 個に収まり、二分探索と編集のバランスが最適。
const ORIGINAL_CHUNK_BYTES: usize = 64 * 1024;

/// ピースの参照元バッファ種別。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BufferSource {
    /// `mmap` 上の元ファイル（バイトオフセット・バイト長で参照）
    Original,
    /// 編集で追記された `add_buffer`（文字インデックス・文字数で参照）
    Add,
}

/// 論理テキストの一部を表現するピース。
#[derive(Debug, Clone, Copy)]
struct Piece {
    source: BufferSource,
    /// `Original` 時は `mmap` 上の開始バイト位置、`Add` 時は `add_buffer` 上の開始文字位置
    start: usize,
    /// `Original` 時のバイト長（`Add` 時は 0）
    byte_len: usize,
    /// このピースが表す文字数（Unicode スカラー値数）
    char_len: usize,
    /// このピース内に含まれる `\n` の個数
    lf_count: usize,
}

/// ピースごとの先頭累積オフセット（二分探索用）。
#[derive(Debug, Clone, Copy)]
struct PiecePrefix {
    char_start: usize,
    lf_start: usize,
}

/// `memmap2` ＋ Piece Table による超大容量ファイル向け編集可能テキストバッファ。
#[derive(Clone)]
pub struct PieceTreeBuffer {
    mmap: Arc<Mmap>,
    /// BOM バイト長（元ファイルの先頭スキップ量）
    bom_len: usize,
    /// 編集で追加された文字の追記専用バッファ
    add_buffer: Vec<char>,
    /// 論理テキストを構成するピース列
    pieces: Vec<Piece>,
    /// 各ピースの先頭累積（文字数・改行数）。`pieces.len()` と同じ長さ。
    prefixes: Vec<PiecePrefix>,
    /// バッファ全体の総文字数
    total_chars: usize,
    /// バッファ全体の総 `\n` 数（総行数は `total_lfs + 1`）
    total_lfs: usize,
    encoding: CharEncoding,
    encoding_rs: &'static encoding_rs::Encoding,
    newline: NewlineType,
}

impl std::fmt::Debug for PieceTreeBuffer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PieceTreeBuffer")
            .field("mmap_bytes", &self.mmap.len())
            .field("pieces", &self.pieces.len())
            .field("total_chars", &self.total_chars)
            .field("total_lines", &(self.total_lfs + 1))
            .field("encoding", &self.encoding)
            .field("newline", &self.newline)
            .finish()
    }
}

impl PieceTreeBuffer {
    /// 指定パスのファイルを `memmap2` でマップし、編集可能な [`PieceTreeBuffer`] を構築します。
    pub fn open<P: AsRef<Path>>(path: P) -> std::io::Result<Self> {
        let file = File::open(path)?;
        // SAFETY: 読み取り専用のメモリマップとして参照する。保存時は別一時ファイルへ書き出し後、
        // マップを解放してから原子的置換を行うため、マップ中ファイルへの直接上書きは行わない。
        let mmap = unsafe { Mmap::map(&file)? };
        Self::from_mmap_arc(Arc::new(mmap))
    }

    /// 既存の `Arc<Mmap>` から [`PieceTreeBuffer`] を構築します。
    pub(crate) fn from_mmap_arc(mmap: Arc<Mmap>) -> std::io::Result<Self> {
        let bytes = &mmap[..];
        let (encoding, encoding_rs) = detect_encoding(bytes);
        let bom_len = match encoding {
            CharEncoding::Utf8Bom => 3,
            CharEncoding::Utf16Le | CharEncoding::Utf16Be => 2,
            _ => 0,
        };
        let bom_len = bom_len.min(bytes.len());
        let content_bytes = &bytes[bom_len..];

        // 改行コード判定（先頭 64KB サンプリング）
        let sample_len = content_bytes.len().min(65536);
        let newline = detect_newline(&content_bytes[..sample_len]);

        let is_utf8 = matches!(encoding, CharEncoding::Utf8 | CharEncoding::Utf8Bom);

        // 元ファイルをチャンク分割してピース列を構築
        let mut pieces = Vec::with_capacity(content_bytes.len() / ORIGINAL_CHUNK_BYTES + 1);
        let mut offset = 0usize;
        while offset < content_bytes.len() {
            let target_end = (offset + ORIGINAL_CHUNK_BYTES).min(content_bytes.len());
            let chunk_end = if target_end == content_bytes.len() {
                target_end
            } else if is_utf8 {
                // UTF-8 マルチバイト文字の途中で切らないよう、次の文字境界（または手前）へ調整
                align_utf8_boundary(content_bytes, offset, target_end)
            } else {
                // 非 UTF-8（Shift-JIS 等）は改行 `\n` 境界で切ると文字化けを防げる
                align_newline_or_end(content_bytes, offset, target_end)
            };

            let slice = &content_bytes[offset..chunk_end];
            let (char_len, lf_count) = count_chars_and_lfs(slice, is_utf8, encoding_rs);
            pieces.push(Piece {
                source: BufferSource::Original,
                start: bom_len + offset,
                byte_len: chunk_end - offset,
                char_len,
                lf_count,
            });
            offset = chunk_end;
        }

        let mut buf = Self {
            mmap,
            bom_len,
            add_buffer: Vec::new(),
            pieces,
            prefixes: Vec::new(),
            total_chars: 0,
            total_lfs: 0,
            encoding,
            encoding_rs,
            newline,
        };
        buf.rebuild_prefixes();
        Ok(buf)
    }

    /// 累積オフセット表を再構築します。
    fn rebuild_prefixes(&mut self) {
        self.prefixes.clear();
        self.prefixes.reserve(self.pieces.len());
        let mut char_acc = 0usize;
        let mut lf_acc = 0usize;
        for p in &self.pieces {
            self.prefixes.push(PiecePrefix {
                char_start: char_acc,
                lf_start: lf_acc,
            });
            char_acc += p.char_len;
            lf_acc += p.lf_count;
        }
        self.total_chars = char_acc;
        self.total_lfs = lf_acc;
    }

    /// 元ファイルのマップ総バイト数を返します。
    pub fn mmap_byte_len(&self) -> usize {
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

    /// バッファ内の総文字数（Unicode スカラー値数）を返します。
    pub fn len(&self) -> usize {
        self.total_chars
    }

    /// バッファが空かどうかを返します。
    pub fn is_empty(&self) -> bool {
        self.total_chars == 0
    }

    /// 総行数を返します（空バッファでも最低 1 行）。
    pub fn line_count(&self) -> usize {
        self.total_lfs + 1
    }

    /// 1 ピースを文字列としてデコードして返します。
    fn decode_piece(&self, piece: &Piece) -> String {
        match piece.source {
            BufferSource::Original => {
                let slice = &self.mmap[piece.start..piece.start + piece.byte_len];
                if matches!(self.encoding, CharEncoding::Utf8 | CharEncoding::Utf8Bom) {
                    String::from_utf8_lossy(slice).into_owned()
                } else {
                    let (decoded, _, _) = self.encoding_rs.decode(slice);
                    decoded.into_owned()
                }
            }
            BufferSource::Add => self.add_buffer[piece.start..piece.start + piece.char_len]
                .iter()
                .collect(),
        }
    }

    /// 文字オフセット `pos` を含むピースのインデックスを二分探索で返します。
    /// `pos >= total_chars` の場合は `None` を返します。
    fn find_piece_by_char(&self, pos: usize) -> Option<usize> {
        if pos >= self.total_chars || self.pieces.is_empty() {
            return None;
        }
        let idx = self
            .prefixes
            .partition_point(|pref| pref.char_start <= pos)
            .saturating_sub(1);
        Some(idx)
    }

    /// 指定文字オフセットの 1 文字を返します。
    pub fn char_at(&self, pos: usize) -> Option<char> {
        let idx = self.find_piece_by_char(pos)?;
        let local = pos - self.prefixes[idx].char_start;
        let piece = &self.pieces[idx];
        match piece.source {
            BufferSource::Add => self.add_buffer.get(piece.start + local).copied(),
            BufferSource::Original => self.decode_piece(piece).chars().nth(local),
        }
    }

    /// 指定範囲（文字オフセット `pos` から `len` 文字）の文字列を取得します。
    pub fn get_text(&self, pos: usize, len: usize) -> String {
        if len == 0 || pos >= self.total_chars {
            return String::new();
        }
        let Some(mut idx) = self.find_piece_by_char(pos) else {
            return String::new();
        };
        let mut remaining = len.min(self.total_chars - pos);
        let mut local_start = pos - self.prefixes[idx].char_start;
        let mut out = String::with_capacity(remaining.min(4096));

        while remaining > 0 && idx < self.pieces.len() {
            let piece = &self.pieces[idx];
            let avail = piece.char_len.saturating_sub(local_start);
            let take = remaining.min(avail);
            match piece.source {
                BufferSource::Add => {
                    let s = piece.start + local_start;
                    out.extend(self.add_buffer[s..s + take].iter());
                }
                BufferSource::Original => {
                    let decoded = self.decode_piece(piece);
                    out.extend(decoded.chars().skip(local_start).take(take));
                }
            }
            remaining -= take;
            local_start = 0;
            idx += 1;
        }
        out
    }

    /// 0 始まりの行番号に対応する先頭文字オフセットを返します。
    pub fn line_start_position(&self, target_line: usize) -> usize {
        if target_line == 0 {
            return 0;
        }
        if target_line > self.total_lfs {
            return self.total_chars;
        }
        // target_line 番目の行は、(target_line - 1) 番目の '\n' の直後から始まる
        let target_lf_ordinal = target_line - 1;
        let idx = self
            .prefixes
            .partition_point(|pref| pref.lf_start <= target_lf_ordinal)
            .saturating_sub(1);
        let needed_lf_in_piece = target_lf_ordinal - self.prefixes[idx].lf_start;
        let piece = &self.pieces[idx];
        let base_char = self.prefixes[idx].char_start;

        match piece.source {
            BufferSource::Add => {
                let mut seen = 0usize;
                for (i, &ch) in self.add_buffer[piece.start..piece.start + piece.char_len]
                    .iter()
                    .enumerate()
                {
                    if ch == '\n' {
                        if seen == needed_lf_in_piece {
                            return base_char + i + 1;
                        }
                        seen += 1;
                    }
                }
                base_char + piece.char_len
            }
            BufferSource::Original => {
                let decoded = self.decode_piece(piece);
                let mut seen = 0usize;
                for (i, ch) in decoded.chars().enumerate() {
                    if ch == '\n' {
                        if seen == needed_lf_in_piece {
                            return base_char + i + 1;
                        }
                        seen += 1;
                    }
                }
                base_char + piece.char_len
            }
        }
    }

    /// 文字オフセット `pos` を 0 始まりの行番号へ変換します。
    pub fn position_to_line(&self, pos: usize) -> usize {
        if pos == 0 || self.pieces.is_empty() {
            return 0;
        }
        if pos >= self.total_chars {
            return self.total_lfs;
        }
        let Some(idx) = self.find_piece_by_char(pos) else {
            return self.total_lfs;
        };
        let local = pos - self.prefixes[idx].char_start;
        let piece = &self.pieces[idx];
        let lfs_before_in_piece = match piece.source {
            BufferSource::Add => self.add_buffer[piece.start..piece.start + local]
                .iter()
                .filter(|&&c| c == '\n')
                .count(),
            BufferSource::Original => self
                .decode_piece(piece)
                .chars()
                .take(local)
                .filter(|&c| c == '\n')
                .count(),
        };
        self.prefixes[idx].lf_start + lfs_before_in_piece
    }

    /// 指定行（0-based）のテキスト（末尾の `\r\n` / `\n` を除去）を返します。
    pub fn get_line(&self, line: usize) -> Option<String> {
        if line >= self.line_count() {
            return None;
        }
        let start = self.line_start_position(line);
        let next_start = if line + 1 < self.line_count() {
            self.line_start_position(line + 1)
        } else {
            self.total_chars
        };
        let mut s = self.get_text(start, next_start.saturating_sub(start));
        if s.ends_with('\n') {
            s.pop();
        }
        if s.ends_with('\r') {
            s.pop();
        }
        Some(s)
    }

    /// ピース `idx` をピース内文字オフセット `local_pos` で左右 2 つに分割します。
    /// `local_pos == 0` または `local_pos >= piece.char_len` の場合は何もしません。
    fn split_piece(&mut self, idx: usize, local_pos: usize) {
        let piece = self.pieces[idx];
        if local_pos == 0 || local_pos >= piece.char_len {
            return;
        }
        match piece.source {
            BufferSource::Add => {
                let left_lfs = self.add_buffer[piece.start..piece.start + local_pos]
                    .iter()
                    .filter(|&&c| c == '\n')
                    .count();
                let left = Piece {
                    source: BufferSource::Add,
                    start: piece.start,
                    byte_len: 0,
                    char_len: local_pos,
                    lf_count: left_lfs,
                };
                let right = Piece {
                    source: BufferSource::Add,
                    start: piece.start + local_pos,
                    byte_len: 0,
                    char_len: piece.char_len - local_pos,
                    lf_count: piece.lf_count - left_lfs,
                };
                self.pieces[idx] = left;
                self.pieces.insert(idx + 1, right);
            }
            BufferSource::Original => {
                // Original ピースの途中分割は、UTF-8 ならバイト境界で分割、非 UTF-8 なら
                // デコードして Add ピースへ昇格させて安全に分割する
                let is_utf8 = matches!(self.encoding, CharEncoding::Utf8 | CharEncoding::Utf8Bom);
                if is_utf8 {
                    let slice = &self.mmap[piece.start..piece.start + piece.byte_len];
                    let decoded = String::from_utf8_lossy(slice);
                    if let std::borrow::Cow::Borrowed(valid_str) = decoded
                        && let Some((split_byte, _)) = valid_str.char_indices().nth(local_pos)
                    {
                        let left_lfs = valid_str[..split_byte]
                            .bytes()
                            .filter(|&b| b == b'\n')
                            .count();
                        let left = Piece {
                            source: BufferSource::Original,
                            start: piece.start,
                            byte_len: split_byte,
                            char_len: local_pos,
                            lf_count: left_lfs,
                        };
                        let right = Piece {
                            source: BufferSource::Original,
                            start: piece.start + split_byte,
                            byte_len: piece.byte_len - split_byte,
                            char_len: piece.char_len - local_pos,
                            lf_count: piece.lf_count - left_lfs,
                        };
                        self.pieces[idx] = left;
                        self.pieces.insert(idx + 1, right);
                        return;
                    }
                }
                // フォールバック（非 UTF-8 または不正バイト列を含むチャンク）:
                // 該当チャンクのみ add_buffer へ展開して分割する
                let decoded = self.decode_piece(&piece);
                let add_start = self.add_buffer.len();
                self.add_buffer.extend(decoded.chars());
                let total_c = self.add_buffer.len() - add_start;
                let left_c = local_pos.min(total_c);
                let left_lfs = self.add_buffer[add_start..add_start + left_c]
                    .iter()
                    .filter(|&&c| c == '\n')
                    .count();
                let right_lfs = self.add_buffer[add_start + left_c..add_start + total_c]
                    .iter()
                    .filter(|&&c| c == '\n')
                    .count();
                let left = Piece {
                    source: BufferSource::Add,
                    start: add_start,
                    byte_len: 0,
                    char_len: left_c,
                    lf_count: left_lfs,
                };
                let right = Piece {
                    source: BufferSource::Add,
                    start: add_start + left_c,
                    byte_len: 0,
                    char_len: total_c - left_c,
                    lf_count: right_lfs,
                };
                self.pieces[idx] = left;
                self.pieces.insert(idx + 1, right);
            }
        }
    }

    /// 指定文字オフセット `pos` に文字列 `text` を挿入します。
    pub fn insert(&mut self, pos: usize, text: &str) {
        if text.is_empty() {
            return;
        }
        let pos = pos.min(self.total_chars);
        let add_start = self.add_buffer.len();
        let mut lf_count = 0usize;
        for ch in text.chars() {
            if ch == '\n' {
                lf_count += 1;
            }
            self.add_buffer.push(ch);
        }
        let char_len = self.add_buffer.len() - add_start;
        let new_piece = Piece {
            source: BufferSource::Add,
            start: add_start,
            byte_len: 0,
            char_len,
            lf_count,
        };

        if self.pieces.is_empty() || pos == self.total_chars {
            // 直前ピースが連続する Add ピースなら結合してピース数増加を抑える
            if let Some(last) = self.pieces.last_mut()
                && last.source == BufferSource::Add
                && last.start + last.char_len == add_start
            {
                last.char_len += char_len;
                last.lf_count += lf_count;
            } else {
                self.pieces.push(new_piece);
            }
            self.rebuild_prefixes();
            return;
        }

        let Some(idx) = self.find_piece_by_char(pos) else {
            self.pieces.push(new_piece);
            self.rebuild_prefixes();
            return;
        };
        let local = pos - self.prefixes[idx].char_start;
        if local == 0 {
            self.pieces.insert(idx, new_piece);
        } else {
            self.split_piece(idx, local);
            self.pieces.insert(idx + 1, new_piece);
        }
        self.rebuild_prefixes();
    }

    /// 指定文字オフセット `pos` から `len` 文字を削除し、削除された文字列を返します。
    pub fn delete(&mut self, pos: usize, len: usize) -> String {
        if len == 0 || pos >= self.total_chars {
            return String::new();
        }
        let actual_len = len.min(self.total_chars - pos);
        let deleted = self.get_text(pos, actual_len);
        let end_pos = pos + actual_len;

        // 終端境界で分割（先に後ろを分割すると前のインデックスがずれない）
        if end_pos < self.total_chars
            && let Some(end_idx) = self.find_piece_by_char(end_pos)
        {
            let local_end = end_pos - self.prefixes[end_idx].char_start;
            if local_end > 0 {
                self.split_piece(end_idx, local_end);
                self.rebuild_prefixes();
            }
        }

        // 開始境界で分割
        if let Some(start_idx) = self.find_piece_by_char(pos) {
            let local_start = pos - self.prefixes[start_idx].char_start;
            if local_start > 0 {
                self.split_piece(start_idx, local_start);
                self.rebuild_prefixes();
            }
        }

        // [pos, end_pos) に完全に含まれるピースを除去
        let first_rm = self.find_piece_by_char(pos).unwrap_or(self.pieces.len());
        let last_rm = if end_pos >= self.total_chars {
            self.pieces.len()
        } else {
            self.find_piece_by_char(end_pos)
                .unwrap_or(self.pieces.len())
        };
        if first_rm < last_rm {
            self.pieces.drain(first_rm..last_rm);
        }
        self.rebuild_prefixes();
        deleted
    }

    /// 全内容をメモリへ一括展開せず、ピース単位で指定エンコーディング・改行コードへ変換しながら
    /// ストリーミング書き出しします。
    pub fn write_to_writer<W: Write>(
        &self,
        writer: &mut BufWriter<W>,
        encoding: CharEncoding,
        newline: NewlineType,
    ) -> std::io::Result<()> {
        // BOM 出力
        match encoding {
            CharEncoding::Utf8Bom => writer.write_all(&[0xEF, 0xBB, 0xBF])?,
            CharEncoding::Utf16Le => writer.write_all(&[0xFF, 0xFE])?,
            CharEncoding::Utf16Be => writer.write_all(&[0xFE, 0xFF])?,
            _ => {}
        }

        let same_encoding = encoding == self.encoding;
        let same_newline = newline == self.newline;

        for piece in &self.pieces {
            // 元ファイルそのままのピースかつエンコーディング・改行コード変換不要ならゼロコピー書き出し
            if piece.source == BufferSource::Original && same_encoding && same_newline {
                let slice = &self.mmap[piece.start..piece.start + piece.byte_len];
                writer.write_all(slice)?;
                continue;
            }

            let text = self.decode_piece(piece);
            // 改行正規化してからエンコード
            let normalized = normalize_newlines_for_save(&text, newline);
            let encoded = encode_chunk_without_bom(&normalized, encoding);
            writer.write_all(&encoded)?;
        }

        writer.flush()?;
        Ok(())
    }

    /// BOM バイト長を返します（テスト・診断用）。
    pub fn bom_len(&self) -> usize {
        self.bom_len
    }
}

/// UTF-8 バイト列で `target` 位置がマルチバイト文字の途中にならない境界へ調整します。
fn align_utf8_boundary(bytes: &[u8], start: usize, target: usize) -> usize {
    let mut pos = target;
    // UTF-8 継続バイト (10xxxxxx) をスキップして次の先頭バイトへ進める
    while pos < bytes.len() && (bytes[pos] & 0xC0) == 0x80 {
        pos += 1;
    }
    if pos == start { bytes.len() } else { pos }
}

/// 非 UTF-8 バイト列で `target` 以降の直近の `\n` 直後を探し、見つからなければ `target` を返します。
fn align_newline_or_end(bytes: &[u8], _start: usize, target: usize) -> usize {
    let search_limit = (target + 4096).min(bytes.len());
    for (i, &b) in bytes[target..search_limit].iter().enumerate() {
        if b == b'\n' {
            return target + i + 1;
        }
    }
    target
}

/// スライス内の文字数と `\n` 数を高速にカウントします。
fn count_chars_and_lfs(
    slice: &[u8],
    is_utf8: bool,
    encoding_rs: &'static encoding_rs::Encoding,
) -> (usize, usize) {
    if is_utf8 {
        let mut chars = 0usize;
        let mut lfs = 0usize;
        for &b in slice {
            if (b & 0xC0) != 0x80 {
                chars += 1;
            }
            if b == b'\n' {
                lfs += 1;
            }
        }
        (chars, lfs)
    } else {
        let (decoded, _, _) = encoding_rs.decode(slice);
        let mut chars = 0usize;
        let mut lfs = 0usize;
        for ch in decoded.chars() {
            chars += 1;
            if ch == '\n' {
                lfs += 1;
            }
        }
        (chars, lfs)
    }
}

/// チャンク文字列を指定改行コードへ変換します。
fn normalize_newlines_for_save(text: &str, newline: NewlineType) -> String {
    let lf_only = text.replace("\r\n", "\n").replace('\r', "\n");
    match newline {
        NewlineType::Lf => lf_only,
        NewlineType::Crlf => lf_only.replace('\n', "\r\n"),
        NewlineType::Cr => lf_only.replace('\n', "\r"),
    }
}

/// BOM を付与せずにチャンク文字列を指定エンコーディングへ変換します。
fn encode_chunk_without_bom(text: &str, encoding: CharEncoding) -> Vec<u8> {
    match encoding {
        CharEncoding::Utf8 | CharEncoding::Utf8Bom => text.as_bytes().to_vec(),
        CharEncoding::ShiftJis => {
            let (cow, _, _) = encoding_rs::SHIFT_JIS.encode(text);
            cow.into_owned()
        }
        CharEncoding::EucJp => {
            let (cow, _, _) = encoding_rs::EUC_JP.encode(text);
            cow.into_owned()
        }
        CharEncoding::Utf16Le => {
            let mut out = Vec::with_capacity(text.len() * 2);
            for u in text.encode_utf16() {
                out.extend_from_slice(&u.to_le_bytes());
            }
            out
        }
        CharEncoding::Utf16Be => {
            let mut out = Vec::with_capacity(text.len() * 2);
            for u in text.encode_utf16() {
                out.extend_from_slice(&u.to_be_bytes());
            }
            out
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_piece_tree_open_edit_and_stream_save() {
        let dir = std::env::temp_dir();
        let src_path = dir.join(format!("vivivi_pt_src_{}.txt", std::process::id()));
        let dst_path = dir.join(format!("vivivi_pt_dst_{}.txt", std::process::id()));
        std::fs::write(&src_path, "Hello\n日本語テスト\nWorld").unwrap();

        let mut pt = PieceTreeBuffer::open(&src_path).expect("open should succeed");
        assert_eq!(pt.line_count(), 3);
        assert_eq!(pt.get_line(0).as_deref(), Some("Hello"));
        assert_eq!(pt.get_line(1).as_deref(), Some("日本語テスト"));
        assert_eq!(pt.get_line(2).as_deref(), Some("World"));

        // 挿入: "Hello" の後に ", Rust"
        pt.insert(5, ", Rust");
        assert_eq!(pt.get_line(0).as_deref(), Some("Hello, Rust"));

        // 改行を含む挿入
        let line1_start = pt.line_start_position(1);
        pt.insert(line1_start, "追加行\n");
        assert_eq!(pt.line_count(), 4);
        assert_eq!(pt.get_line(1).as_deref(), Some("追加行"));
        assert_eq!(pt.get_line(2).as_deref(), Some("日本語テスト"));

        // 削除: ", Rust" を削除
        let deleted = pt.delete(5, 6);
        assert_eq!(deleted, ", Rust");
        assert_eq!(pt.get_line(0).as_deref(), Some("Hello"));

        // ストリーミング書き出し検証
        {
            let file = File::create(&dst_path).unwrap();
            let mut writer = BufWriter::new(file);
            pt.write_to_writer(&mut writer, CharEncoding::Utf8, NewlineType::Lf)
                .unwrap();
        }
        let saved = std::fs::read_to_string(&dst_path).unwrap();
        assert_eq!(saved, "Hello\n追加行\n日本語テスト\nWorld");

        let _ = std::fs::remove_file(&src_path);
        let _ = std::fs::remove_file(&dst_path);
    }
}
