//! vivivi-modes: 罫線描画、インラインCSV/TSV、Diff、アウトライン等の高度編集モード群。
//!
//! 日本語全角文字を考慮した罫線モード（[`keisen`]）、高速アライメント（[`align`]）、
//! 矩形計算（[`calc`]）、文字種変換（[`conv`]）、Migemo 検索（[`migemo`]）など、
//! ViVi の高度な拡張編集機能を純粋な Rust ロジック（UI非依存）で提供します。
//!
//! # Examples
//!
//! ```
//! use vivivi_modes::conv::{ConversionType, convert_text};
//!
//! let converted = convert_text("あいうえお", ConversionType::ToKatakana);
//! assert_eq!(converted, "アイウエオ");
//! ```

pub mod abbrev;
pub mod align;
pub mod archive;
pub mod calc;
pub mod conv;
pub mod csv;
pub mod dabbrev;
pub mod dynamic_macro;
pub mod keisen;
pub mod lex_edit;
pub mod line_edit;
pub mod migemo;
pub mod outline;
pub mod syntax;
pub mod trim;
pub mod zen_coding;

pub mod expr_subst;
pub mod fftt;
pub mod renumber;

pub mod diff;
pub mod difflog;
pub mod filer;
pub mod folding;
pub mod git;
pub mod grep;
pub mod gutter;
pub mod hex;
pub mod invisible;
pub mod lsp;
pub mod print;
pub mod project;
pub mod recent;
pub mod template;
pub mod todo;
pub mod treesitter;

pub use abbrev::AbbrevManager;
pub use align::align_lines;
pub use archive::{
    ArchiveEntry, ArchiveListingContext, MAX_ARCHIVE_ENTRIES, MAX_ARCHIVE_ENTRY_BYTES,
    build_archive_listing, decode_zip_entry_name, is_zip_path_and_magic, list_zip_entries,
    read_zip_entry_bytes, sanitize_archive_entry_name,
};
pub use calc::{BoxCalculationResult, calculate_box_lines, calculate_box_selection};
pub use conv::{ConversionType, convert_text};
pub use csv::{
    CsvCell, CsvColumnLayout, CsvGridCell, CsvMode, CsvOptions, Delimiter, is_numeric_cell,
};
pub use dabbrev::DabbrevSession;
pub use diff::{
    DiffLine, DiffType, SideBySideLine, apply_unified_patch, create_side_by_side,
    create_unified_diff, diff_lines,
};
pub use difflog::{BlameInfo, DiffLog, DiffLogEntry};
pub use dynamic_macro::DynamicMacroEngine;
pub use expr_subst::{ExprContext, ExprParser, ExprValue, execute_expr_substitute};
pub use fftt::{char_matches_fftt, find_char_backward, find_char_forward};
pub use filer::{ActiveFilerPane, FileEntry, FilerPane, TwoPaneFiler};
pub use folding::{FoldManager, FoldRange};
pub use git::{
    GitDiffSummary, GitFileStatus, GitHunk, GitHunkKind, GitLineChange, GitRepoSnapshot,
    apply_revert_hunk, compute_git_diff, fetch_head_file_lines, fetch_repo_snapshot,
    find_hunk_at_or_nearest, find_next_hunk_index, find_prev_hunk_index, normalize_git_path,
    parse_git_numstat, parse_porcelain_z, stage_file, unstage_file,
};
pub use grep::{
    DEFAULT_GREP_EXCLUDES, GrepMatch, GrepOptions, GrepRunResult, GrepSession, execute_grep,
    execute_grep_cancellable,
};
pub use gutter::{ChangeTracker, LineChangeState};
pub use hex::{
    BYTES_PER_ROW, HexAction, HexCursor, HexDocument, HexPane, HexRow, Nibble, calculate_row_count,
    format_hex_row,
};
pub use invisible::{
    InvisibleChar, ListCharsConfig, format_line_invisibles, map_original_to_invisible_ranges,
};
pub use keisen::{BoxAlignment, KeisenDirection, KeisenMode, KeisenType};
pub use lex_edit::{LexEditEngine, WordEditRecord};
pub use line_edit::{SortOptions, insert_beg_end_lines, parse_sort_flags, sort_lines};
pub use lsp::{
    CompletionItemKind, DiagnosticSeverity, JsonRpcError, JsonRpcMessage, LspClient,
    LspCompletionItem, LspDiagnostic, LspHover, LspLocation, LspManager, LspPosition, LspRange,
    PendingLspRequest, RequestId, ServerState, decode_lsp_payload, encode_lsp_payload,
};
pub use migemo::MigemoEngine;
pub use outline::{OutlineItem, OutlineKind, detect_language_from_content, parse_outline};
pub use print::{PrintPage, PrintSettings, export_to_pdf, format_preview_text, paginate_text};
pub use project::ProjectManager;
pub use recent::RecentManager;
pub use renumber::renumber_lines;
pub use syntax::{SyntaxLang, SyntaxToken, TokenType, tokenize_line};
pub use template::{TemplateManager, TemplateResult};
pub use todo::{TodoItem, TodoTag, scan_buffer_todos, scan_dir_todos};
pub use treesitter::{AstSelectionRange, AstToken, TreeSitterEngine};
pub use zen_coding::{ZenElement, expand_zen_coding};
