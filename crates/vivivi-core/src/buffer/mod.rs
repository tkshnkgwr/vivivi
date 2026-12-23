//! GapBuffer と UndoMgr を統合したテキストバッファモジュール。
//!
//! OpenViVi の `Buffer.cpp` に対応し、高水準の行・列座標変換（CursorPosition）、
//! トランザクション対応編集、文字コード処理、アンドゥ・リドゥ機能を提供します。

mod edit;
mod lines;

use crate::encoding::{CharEncoding, NewlineType};
use crate::gap_buffer::GapBuffer;
use crate::mmap_buffer::MappedFileBuffer;
use crate::piece_tree::PieceTreeBuffer;
use crate::undo::UndoMgr;

/// 高速な編集処理とトランザクション Undo/Redo を提供するテキストバッファ。
///
/// 内部に [`GapBuffer<char>`] と [`UndoMgr`] を保持し、Vi コマンドの複合操作や
/// 保存状態（Modified フラグ）を整合的に管理します。
///
/// # Examples
///
/// ```
/// use vivivi_core::TextBuffer;
///
/// let mut buf = TextBuffer::from_text("Hello");
/// buf.insert_text(5, ", World");
/// assert_eq!(buf.to_string(), "Hello, World");
///
/// buf.undo();
/// assert_eq!(buf.to_string(), "Hello");
/// ```
#[derive(Debug, Clone, Default)]
pub struct TextBuffer {
    pub(super) data: GapBuffer<char>,
    pub(super) undo_mgr: UndoMgr,
    /// 各行の先頭文字オフセットキャッシュ（行 0 は常に 0）
    pub(super) line_starts: Vec<usize>,
    /// バッファ内容の変更回数リビジョン（AST 再同期等のダーティ検知用）
    pub(super) revision: u64,
    /// 超大容量ファイル（100MB超）向けの読み取り専用メモリマップドバッファ（Lv.2.5 互換）
    pub(super) mmap: Option<MappedFileBuffer>,
    /// 超大容量ファイル（100MB〜1GB超）向けの Piece Tree ＋ `memmap2` 編集可能バックエンド（Lv.3）
    pub(super) piece_tree: Option<PieceTreeBuffer>,
}

impl TextBuffer {
    /// 空の新しい [`TextBuffer`] を生成します。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_core::TextBuffer;
    ///
    /// let buf = TextBuffer::new();
    /// assert!(buf.is_empty());
    /// ```
    pub fn new() -> Self {
        Self {
            data: GapBuffer::new(),
            undo_mgr: UndoMgr::new(),
            line_starts: vec![0],
            revision: 0,
            mmap: None,
            piece_tree: None,
        }
    }

    /// 初期テキストを指定して新しい [`TextBuffer`] を生成します。
    ///
    /// 生成直後のバッファ状態は「保存済み（未変更）」として初期化されます。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_core::TextBuffer;
    ///
    /// let buf = TextBuffer::from_text("初期テキスト");
    /// assert_eq!(buf.len(), 6);
    /// assert!(!buf.is_modified());
    /// ```
    pub fn from_text(text: &str) -> Self {
        let chars: Vec<char> = text.chars().collect();
        let mut data = GapBuffer::with_capacity(chars.len() + 64);
        data.insert_slice(0, &chars);

        let mut undo_mgr = UndoMgr::new();
        undo_mgr.on_saved();

        let mut buf = Self {
            data,
            undo_mgr,
            line_starts: Vec::new(),
            revision: 0,
            mmap: None,
            piece_tree: None,
        };
        buf.rebuild_line_starts();
        buf
    }

    /// [`MappedFileBuffer`] から読み取り専用の超大容量 [`TextBuffer`] を生成します。
    pub fn from_mmap(mapped: MappedFileBuffer) -> Self {
        let mut undo_mgr = UndoMgr::new();
        undo_mgr.on_saved();
        Self {
            data: GapBuffer::new(),
            undo_mgr,
            line_starts: vec![0],
            revision: 0,
            mmap: Some(mapped),
            piece_tree: None,
        }
    }

    /// [`PieceTreeBuffer`] から編集可能な超大容量 [`TextBuffer`]（Lv.3）を生成します。
    pub fn from_piece_tree(pt: PieceTreeBuffer) -> Self {
        let mut undo_mgr = UndoMgr::new();
        undo_mgr.on_saved();
        Self {
            data: GapBuffer::new(),
            undo_mgr,
            line_starts: vec![0],
            revision: 0,
            mmap: None,
            piece_tree: Some(pt),
        }
    }

    /// このバッファが `memmap2` による超大容量モード（Lv.2.5 または Lv.3）かどうかを返します。
    pub fn is_mmap(&self) -> bool {
        self.mmap.is_some() || self.piece_tree.is_some()
    }

    /// このバッファが Lv.3 Piece Tree 編集可能バックエンドかどうかを返します。
    pub fn is_piece_tree(&self) -> bool {
        self.piece_tree.is_some()
    }

    /// `mmap` / `PieceTree` モード時の元ファイル総バイト数を返します（通常バッファでは `None`）。
    pub fn mmap_byte_len(&self) -> Option<usize> {
        self.piece_tree
            .as_ref()
            .map(|p| p.mmap_byte_len())
            .or_else(|| self.mmap.as_ref().map(|m| m.byte_len()))
    }

    /// Piece Tree バックエンドの内容をストリーミング書き出しします。
    /// Piece Tree モードでない場合は `Ok(false)` を返します。
    pub fn write_piece_tree_streaming<W: std::io::Write>(
        &self,
        writer: &mut std::io::BufWriter<W>,
        encoding: CharEncoding,
        newline: NewlineType,
    ) -> std::io::Result<bool> {
        if let Some(ref pt) = self.piece_tree {
            pt.write_to_writer(writer, encoding, newline)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// バッファ内容の変更リビジョン番号を返します（編集・Undo/Redo ごとに増加）。
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// バッファ内に格納されている文字数（Unicode スカラー値数）を返します。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_core::TextBuffer;
    ///
    /// let buf = TextBuffer::from_text("Rust🦀");
    /// assert_eq!(buf.len(), 5);
    /// ```
    pub fn len(&self) -> usize {
        if let Some(ref pt) = self.piece_tree {
            pt.len()
        } else if let Some(ref m) = self.mmap {
            m.byte_len()
        } else {
            self.data.len()
        }
    }

    /// バッファが空かどうかを判定します。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_core::TextBuffer;
    ///
    /// let buf = TextBuffer::new();
    /// assert!(buf.is_empty());
    /// ```
    pub fn is_empty(&self) -> bool {
        if let Some(ref pt) = self.piece_tree {
            pt.is_empty()
        } else if let Some(ref m) = self.mmap {
            m.byte_len() == 0
        } else {
            self.data.is_empty()
        }
    }

    /// 最後の保存時点からバッファが変更されたかどうかを返します。
    ///
    /// アンドゥ操作によって保存時点の状態に戻った場合、自動的に `false` と判定されます。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_core::TextBuffer;
    ///
    /// let mut buf = TextBuffer::from_text("test");
    /// assert!(!buf.is_modified());
    ///
    /// buf.insert_char(4, '!');
    /// assert!(buf.is_modified());
    ///
    /// buf.undo();
    /// assert!(!buf.is_modified());
    /// ```
    pub fn is_modified(&self) -> bool {
        self.undo_mgr.is_modified()
    }

    /// 現在のバッファ状態を「保存済み（未変更）」として記録します。
    ///
    /// 以降の [`TextBuffer::is_modified`] の判定基準となる保存点（Save Point）が更新されます。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_core::TextBuffer;
    ///
    /// let mut buf = TextBuffer::new();
    /// buf.insert_text(0, "edited");
    /// assert!(buf.is_modified());
    ///
    /// buf.on_saved();
    /// assert!(!buf.is_modified());
    /// ```
    pub fn on_saved(&mut self) {
        self.undo_mgr.on_saved();
    }

    /// 内部の [`UndoMgr`] への不変参照を返します。
    pub fn undo_mgr(&self) -> &UndoMgr {
        &self.undo_mgr
    }

    /// 内部の [`UndoMgr`] への可変参照を返します。
    pub fn undo_mgr_mut(&mut self) -> &mut UndoMgr {
        &mut self.undo_mgr
    }

    /// 指定されたファイルパスに対する Undo 永続化ファイル（undofile）のパスを生成します。
    ///
    /// Vim 互換の隠しファイル名形式（例: `.filename.un~`）を生成します。
    ///
    /// # Examples
    ///
    /// ```
    /// use std::path::Path;
    /// use vivivi_core::TextBuffer;
    ///
    /// let p = TextBuffer::undofile_path(Path::new("src/main.rs"));
    /// assert_eq!(p, Path::new("src/.main.rs.un~"));
    /// ```
    pub fn undofile_path<P: AsRef<std::path::Path>>(file_path: P) -> std::path::PathBuf {
        let p = file_path.as_ref();
        let file_name = p.file_name().and_then(|n| n.to_str()).unwrap_or("untitled");
        let undofile_name = format!(".{}.un~", file_name);
        match p.parent() {
            Some(parent) => {
                if parent.as_os_str().is_empty() {
                    std::path::PathBuf::from(undofile_name)
                } else {
                    parent.join(undofile_name)
                }
            }
            None => std::path::PathBuf::from(undofile_name),
        }
    }

    /// undofile に Undo/Redo 履歴を保存します。
    ///
    /// # Errors
    ///
    /// ファイルの作成や履歴データの書き込みに失敗した場合に [`std::io::Error`] を返します。
    ///
    /// # Examples
    ///
    /// ```rust,no_run
    /// use vivivi_core::TextBuffer;
    ///
    /// let buf = TextBuffer::from_text("sample");
    /// buf.save_undofile("sample.txt").unwrap();
    /// ```
    pub fn save_undofile<P: AsRef<std::path::Path>>(&self, file_path: P) -> std::io::Result<()> {
        let undopath = Self::undofile_path(file_path);
        self.undo_mgr.save_to_file(undopath)
    }

    /// undofile から Undo/Redo 履歴を読み込み復元します。
    ///
    /// 対象の undofile が存在しない場合は何もしません。
    ///
    /// # Errors
    ///
    /// undofile が存在し、その読み込みやデシリアライズに失敗した場合に [`std::io::Error`] を返します。
    ///
    /// # Examples
    ///
    /// ```rust,no_run
    /// use vivivi_core::TextBuffer;
    ///
    /// let mut buf = TextBuffer::new();
    /// buf.load_undofile("sample.txt").unwrap();
    /// ```
    pub fn load_undofile<P: AsRef<std::path::Path>>(
        &mut self,
        file_path: P,
    ) -> std::io::Result<()> {
        let undopath = Self::undofile_path(file_path);
        if undopath.exists() {
            let loaded = UndoMgr::load_from_file(undopath)?;
            self.undo_mgr = loaded;
        }
        Ok(())
    }
}

impl std::fmt::Display for TextBuffer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = self.get_text(0, self.len());
        write!(f, "{s}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_internal_buffer_data_and_undo_sync() {
        let mut buf = TextBuffer::new();
        // 内部フィールド data (GapBuffer) と undo_mgr の連動を直接検証
        buf.basic_insert_text(0, "abc");
        assert_eq!(buf.data.len(), 3);
        // basic_insert_text は undo_mgr に記録されない内部低レベル操作
        assert!(!buf.undo_mgr.can_undo());
    }
}
