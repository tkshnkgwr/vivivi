//! `TextBuffer` の文字・テキスト取得、編集操作、Undo/Redo 適用メソッド群。

use crate::undo::UndoAction;

use super::TextBuffer;

impl TextBuffer {
    /// 文字オフセット `pos` にある Unicode スカラー文字を取得します。
    ///
    /// # Panics
    ///
    /// パニックは発生しません。`pos` が範囲外の場合は `None` を返します。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_core::TextBuffer;
    ///
    /// let buf = TextBuffer::from_text("Rust");
    /// assert_eq!(buf.char_at(0), Some('R'));
    /// assert_eq!(buf.char_at(10), None);
    /// ```
    pub fn char_at(&self, pos: usize) -> Option<char> {
        if let Some(ref pt) = self.piece_tree {
            return pt.char_at(pos);
        }
        self.data.get(pos).copied()
    }

    /// 文字オフセット `pos` から長さ `len` の部分文字列を取得します。
    ///
    /// バッファ終端を超える範囲は自動的に切り詰められます。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_core::TextBuffer;
    ///
    /// let buf = TextBuffer::from_text("Hello World");
    /// assert_eq!(buf.get_text(0, 5), "Hello");
    /// assert_eq!(buf.get_text(6, 100), "World");
    /// ```
    pub fn get_text(&self, pos: usize, len: usize) -> String {
        if let Some(ref pt) = self.piece_tree {
            return pt.get_text(pos, len);
        }
        let end = (pos + len).min(self.data.len());
        let mut s = String::with_capacity(end.saturating_sub(pos));
        for i in pos..end {
            if let Some(&ch) = self.data.get(i) {
                s.push(ch);
            }
        }
        s
    }

    /// Undo 履歴を記録せずに直接テキストを挿入します。
    ///
    /// 主に Undo/Redo 適用処理や一括ロードなどの内部処理で使用します。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_core::TextBuffer;
    ///
    /// let mut buf = TextBuffer::from_text("ac");
    /// buf.basic_insert_text(1, "b");
    /// assert_eq!(buf.to_string(), "abc");
    /// ```
    pub fn basic_insert_text(&mut self, pos: usize, text: &str) {
        if let Some(ref mut pt) = self.piece_tree {
            if !text.is_empty() {
                pt.insert(pos, text);
                self.revision = self.revision.wrapping_add(1);
            }
            return;
        }
        let chars: Vec<char> = text.chars().collect();
        let has_newline = chars.contains(&'\n');
        let delta = chars.len();
        self.data.insert_slice(pos, &chars);

        if has_newline {
            // 改行を含む挿入は全体を再構築
            self.rebuild_line_starts();
        } else {
            // 改行を含まない挿入: pos より後ろのすべての行開始位置を delta シフト ($O(L)$)
            let line_idx = self.position_to_line(pos);
            for start in self.line_starts.iter_mut().skip(line_idx + 1) {
                *start += delta;
            }
        }
        if delta > 0 {
            self.revision = self.revision.wrapping_add(1);
        }
    }

    /// Undo 履歴を記録せずに直接テキストを削除し、削除された文字列を返します。
    ///
    /// 主に Undo/Redo 適用処理で使用します。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_core::TextBuffer;
    ///
    /// let mut buf = TextBuffer::from_text("abc");
    /// let deleted = buf.basic_delete_text(1, 1);
    /// assert_eq!(deleted, "b");
    /// assert_eq!(buf.to_string(), "ac");
    /// ```
    pub fn basic_delete_text(&mut self, pos: usize, len: usize) -> String {
        if let Some(ref mut pt) = self.piece_tree {
            let deleted = pt.delete(pos, len);
            if !deleted.is_empty() {
                self.revision = self.revision.wrapping_add(1);
            }
            return deleted;
        }
        let deleted = self.get_text(pos, len);
        let has_newline = deleted.contains('\n');
        self.data.remove_range(pos, pos + len);

        if has_newline {
            // 改行を含む削除は行構造が変わるため再構築
            self.rebuild_line_starts();
        } else {
            // 改行を含まない削除: pos より後ろのすべての行開始位置を len マイナス ($O(L)$)
            let line_idx = self.position_to_line(pos);
            for start in self.line_starts.iter_mut().skip(line_idx + 1) {
                *start = start.saturating_sub(len);
            }
        }
        if !deleted.is_empty() {
            self.revision = self.revision.wrapping_add(1);
        }
        deleted
    }

    /// 文字オフセット `pos` にテキストを挿入し、Undo マネージャに記録します。
    ///
    /// `text` が空の場合は何も行いません。直前が文字入力であればタイピングマージが試みられます。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_core::TextBuffer;
    ///
    /// let mut buf = TextBuffer::new();
    /// buf.insert_text(0, "ViVi");
    /// assert_eq!(buf.to_string(), "ViVi");
    /// ```
    pub fn insert_text(&mut self, pos: usize, text: &str) {
        if text.is_empty() {
            return;
        }
        self.basic_insert_text(pos, text);
        self.undo_mgr.push_insert(pos, text);
    }

    /// 文字オフセット `pos` に単一文字を挿入し、Undo マネージャに記録します。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_core::TextBuffer;
    ///
    /// let mut buf = TextBuffer::from_text("Hell");
    /// buf.insert_char(4, 'o');
    /// assert_eq!(buf.to_string(), "Hello");
    /// ```
    pub fn insert_char(&mut self, pos: usize, ch: char) {
        let mut s = String::with_capacity(4);
        s.push(ch);
        self.insert_text(pos, &s);
    }

    /// 文字オフセット `pos` から `len` 文字を削除し、Undo マネージャに記録します。
    ///
    /// `is_backspace` が `true` の場合、直前のバックスペース削除アクションとのマージが試行されます。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_core::TextBuffer;
    ///
    /// let mut buf = TextBuffer::from_text("Hello!");
    /// let deleted = buf.delete_text(5, 1, false);
    /// assert_eq!(deleted, "!");
    /// assert_eq!(buf.to_string(), "Hello");
    /// ```
    pub fn delete_text(&mut self, pos: usize, len: usize, is_backspace: bool) -> String {
        if len == 0 || pos >= self.data.len() {
            return String::new();
        }
        let deleted = self.basic_delete_text(pos, len);
        self.undo_mgr.push_delete(pos, &deleted, is_backspace);
        deleted
    }

    /// 範囲 `[start, end)` の文字を削除し、Undo マネージャに記録します。
    ///
    /// `end <= start` の場合は空文字列を返して何も行いません。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_core::TextBuffer;
    ///
    /// let mut buf = TextBuffer::from_text("Hello World");
    /// buf.delete_range(5, 11);
    /// assert_eq!(buf.to_string(), "Hello");
    /// ```
    pub fn delete_range(&mut self, start: usize, end: usize) -> String {
        if end <= start {
            return String::new();
        }
        self.delete_text(start, end - start, false)
    }

    /// 複合 Vi コマンド用のアトミックな Undo トランザクションブロックを開始します。
    ///
    /// ネスト呼び出しに対応しており、最外ブロックが終了するまで変更が1つのブロックにまとめられます。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_core::TextBuffer;
    ///
    /// let mut buf = TextBuffer::from_text("123");
    /// buf.open_undo_block();
    /// buf.insert_text(0, "A");
    /// buf.insert_text(4, "B");
    /// buf.close_undo_block();
    ///
    /// buf.undo();
    /// assert_eq!(buf.to_string(), "123");
    /// ```
    pub fn open_undo_block(&mut self) {
        self.undo_mgr.open_block();
    }

    /// Undo トランザクションブロックを終了します。
    ///
    /// ネスト深度が 0 に達した時点で、蓄積されたアクション群が単一の Undo ステップとしてスタックへプッシュされます。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_core::TextBuffer;
    ///
    /// let mut buf = TextBuffer::new();
    /// buf.open_undo_block();
    /// buf.insert_text(0, "test");
    /// buf.close_undo_block();
    /// assert_eq!(buf.to_string(), "test");
    /// ```
    pub fn close_undo_block(&mut self) {
        self.undo_mgr.close_block();
    }

    /// アクティブなすべての Undo トランザクションブロックを一括終了・確定します。
    pub fn close_all_undo_blocks(&mut self) {
        self.undo_mgr.close_all_blocks();
    }

    /// 直前の文字挿入アクションと以降のキータイピングのマージを明示的に禁止します。
    ///
    /// カーソル移動やモード切り替え時に呼び出すことで、別個の Undo 単位として区切ります。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_core::TextBuffer;
    ///
    /// let mut buf = TextBuffer::new();
    /// buf.insert_text(0, "a");
    /// buf.prohibit_merge_undo();
    /// buf.insert_text(1, "b");
    ///
    /// buf.undo();
    /// assert_eq!(buf.to_string(), "a");
    /// ```
    pub fn prohibit_merge_undo(&mut self) {
        self.undo_mgr.prohibit_merge();
    }

    /// Undo/Redo アクション列をバッファへ順に適用します。
    fn apply_undo_actions(&mut self, actions: Vec<UndoAction>) {
        for action in actions {
            match action {
                UndoAction::Insert { pos, text, .. } => {
                    self.basic_insert_text(pos, &text);
                }
                UndoAction::Delete { pos, text, .. } => {
                    self.basic_delete_text(pos, text.chars().count());
                }
                UndoAction::Replace {
                    pos,
                    old_text,
                    new_text,
                } => {
                    self.basic_delete_text(pos, old_text.chars().count());
                    self.basic_insert_text(pos, &new_text);
                }
            }
        }
    }

    /// 直前の編集操作（または Undo ブロック）を 1 ステップアンドゥします。
    ///
    /// 実行された場合は `true`、取り消す履歴がない場合は `false` を返します。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_core::TextBuffer;
    ///
    /// let mut buf = TextBuffer::from_text("Initial");
    /// buf.insert_text(7, " Edit");
    /// assert!(buf.undo());
    /// assert_eq!(buf.to_string(), "Initial");
    /// assert!(!buf.undo()); // これ以上アンドゥできない
    /// ```
    pub fn undo(&mut self) -> bool {
        if let Some(actions) = self.undo_mgr.pop_undo() {
            self.apply_undo_actions(actions);
            true
        } else {
            false
        }
    }

    /// アンドゥされた操作を 1 ステップやり直します（リドゥ）。
    ///
    /// 実行された場合は `true`、やり直す履歴がない場合は `false` を返します。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_core::TextBuffer;
    ///
    /// let mut buf = TextBuffer::from_text("Initial");
    /// buf.insert_text(7, " Edit");
    /// buf.undo();
    /// assert!(buf.redo());
    /// assert_eq!(buf.to_string(), "Initial Edit");
    /// assert!(!buf.redo()); // これ以上リドゥできない
    /// ```
    pub fn redo(&mut self) -> bool {
        if let Some(actions) = self.undo_mgr.pop_redo() {
            self.apply_undo_actions(actions);
            true
        } else {
            false
        }
    }
}
