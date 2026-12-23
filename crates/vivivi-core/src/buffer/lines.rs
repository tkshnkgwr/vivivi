//! `TextBuffer` の行インデックスキャッシュ管理・座標変換・行取得メソッド群。

use crate::cursor::CursorPosition;

use super::TextBuffer;

impl TextBuffer {
    /// 全文走査して各行の先頭文字オフセットキャッシュを再構築します。
    pub(super) fn rebuild_line_starts(&mut self) {
        let mut starts = Vec::with_capacity(self.data.len() / 40 + 8);
        starts.push(0);
        for i in 0..self.data.len() {
            if let Some(&'\n') = self.data.get(i) {
                starts.push(i + 1);
            }
        }
        self.line_starts = starts;
    }

    /// ドキュメント内の総行数を返します（空バッファでも最低 1 行）。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_core::TextBuffer;
    ///
    /// let buf = TextBuffer::from_text("Line 1\nLine 2\nLine 3");
    /// assert_eq!(buf.line_count(), 3);
    /// ```
    pub fn line_count(&self) -> usize {
        if let Some(ref pt) = self.piece_tree {
            pt.line_count()
        } else if let Some(ref m) = self.mmap {
            m.line_count()
        } else {
            self.line_starts.len().max(1)
        }
    }

    /// 0始まりの行番号に対応する先頭文字オフセット位置を算出します。
    ///
    /// `target_line` が総行数を超える場合はバッファ終端位置を返します。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_core::TextBuffer;
    ///
    /// let buf = TextBuffer::from_text("abc\ndef");
    /// assert_eq!(buf.line_start_position(0), 0);
    /// assert_eq!(buf.line_start_position(1), 4);
    /// ```
    pub fn line_start_position(&self, target_line: usize) -> usize {
        if let Some(ref pt) = self.piece_tree {
            return pt.line_start_position(target_line);
        }
        if target_line >= self.line_starts.len() {
            self.data.len()
        } else {
            self.line_starts[target_line]
        }
    }

    /// 文字オフセット位置を 0 始まりの行番号へ二分探索 ($O(\log L)$) で変換します。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_core::TextBuffer;
    ///
    /// let buf = TextBuffer::from_text("abc\ndef");
    /// assert_eq!(buf.position_to_line(0), 0);
    /// assert_eq!(buf.position_to_line(4), 1);
    /// ```
    pub fn position_to_line(&self, pos: usize) -> usize {
        if let Some(ref pt) = self.piece_tree {
            return pt.position_to_line(pos);
        }
        match self.line_starts.binary_search(&pos) {
            Ok(idx) => idx,
            Err(idx) => idx.saturating_sub(1),
        }
    }

    /// 文字オフセット位置を行・列座標（[`CursorPosition`]）へ変換します。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_core::{CursorPosition, TextBuffer};
    ///
    /// let buf = TextBuffer::from_text("abc\ndef");
    /// assert_eq!(buf.position_to_cursor(5), CursorPosition::new(1, 1));
    /// ```
    pub fn position_to_cursor(&self, pos: usize) -> CursorPosition {
        let line = self.position_to_line(pos);
        let line_start = self.line_start_position(line);
        let col = pos.saturating_sub(line_start);
        CursorPosition::new(line, col)
    }

    /// 行・列座標（[`CursorPosition`]）を文字オフセット位置へ変換します。
    ///
    /// 列番号（`col`）が行の実際の長さを超える場合は行末にクランプされます。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_core::{CursorPosition, TextBuffer};
    ///
    /// let buf = TextBuffer::from_text("abc\ndef");
    /// assert_eq!(buf.cursor_to_position(CursorPosition::new(1, 1)), 5);
    /// ```
    pub fn cursor_to_position(&self, cursor: CursorPosition) -> usize {
        let line_start = self.line_start_position(cursor.line);
        let next_line_start = self.line_start_position(cursor.line + 1);
        let line_len = if cursor.line + 1 < self.line_count() {
            next_line_start.saturating_sub(line_start + 1) // 改行文字を除く
        } else {
            self.len().saturating_sub(line_start)
        };
        line_start + cursor.col.min(line_len)
    }

    /// 指定行の文字列（末尾の改行コードを除く）を取得します。
    ///
    /// # Panics
    ///
    /// パニックは発生しません。行番号が範囲外の場合は `None` を返します。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_core::TextBuffer;
    ///
    /// let buf = TextBuffer::from_text("Hello\nWorld");
    /// assert_eq!(buf.line_text(0), Some("Hello".to_string()));
    /// assert_eq!(buf.line_text(1), Some("World".to_string()));
    /// assert_eq!(buf.line_text(2), None);
    /// ```
    pub fn line_text(&self, line: usize) -> Option<String> {
        if let Some(ref pt) = self.piece_tree {
            return pt.get_line(line);
        }
        if let Some(ref m) = self.mmap {
            return m.get_line(line);
        }
        if line >= self.line_count() {
            return None;
        }
        let start = self.line_start_position(line);
        let next_start = if line + 1 < self.line_count() {
            self.line_start_position(line + 1)
        } else {
            self.data.len()
        };

        // 次の行開始位置の直前にある改行（\r\n または \n）を除外した長さ
        let mut end = next_start;
        if end > start && self.data.get(end - 1) == Some(&'\n') {
            end -= 1;
            if end > start && self.data.get(end - 1) == Some(&'\r') {
                end -= 1;
            }
        }

        let len = end.saturating_sub(start);
        Some(self.get_text(start, len))
    }

    /// バッファ内の全行の文字列（末尾の改行コードを除く）を一括取得します ($O(N)$)。
    ///
    /// 各行を個別に取得する場合に比べ、内部スライス走査を一度に行うため極めて高速です。
    pub fn all_lines(&self) -> Vec<String> {
        let total = self.line_count();
        let mut lines = Vec::with_capacity(total);
        for l in 0..total {
            if let Some(s) = self.line_text(l) {
                lines.push(s);
            }
        }
        lines
    }

    /// [`TextBuffer::line_text`] の別名エイリアスです。
    pub fn get_line(&self, line: usize) -> Option<String> {
        self.line_text(line)
    }
}
