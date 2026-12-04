//! TUI / GUI 共通アプリケーション状態（[`App`]）の中核定義モジュール。

use super::window::{EditorWindow, SplitAxis, WindowDirection, WindowTreeNode};
use crate::types::{AppKeyEvent, LogicalRect};
use std::path::PathBuf;
use vivivi_core::{CharEncoding, CursorPosition, NewlineType, TextBuffer, TextCursor};
use vivivi_modes::{
    AbbrevManager, AstSelectionRange, ChangeTracker, ConversionType, CsvMode, DabbrevSession,
    DynamicMacroEngine, HexCursor, HexDocument, KeisenMode, LexEditEngine, ListCharsConfig,
    LspManager, MigemoEngine, OutlineItem, RecentManager, SyntaxLang, TreeSitterEngine,
    align_lines, calculate_box_selection, convert_text, expand_zen_coding, insert_beg_end_lines,
    parse_outline, renumber_lines,
};
use vivivi_vi::{RegisterContent, ViEngine, ViMode};

/// TUI アプリケーションのグローバル状態管理構造体。
///
/// テキストバッファ（[`TextBuffer`]）、カーソル、Viコマンド実行エンジン（[`ViEngine`]）、
/// 画面分割ウィンドウ一覧、各種編集拡張モード（罫線、CSV、Migemo、アウトライン、補完、マクロ等）の
/// 全状態を一元管理します。
///
/// # Examples
/// ```rust,ignore
/// use vivivi_app::tui::App;
///
/// let app = App::new("fn main() {}", None, Default::default(), Default::default());
/// assert_eq!(app.buffer.line_count(), 1);
/// ```
mod dialogs_and_config;
mod editing_ops;
mod files;
mod lsp_treesitter;
pub use lsp_treesitter::path_to_file_uri;
pub mod process;
mod tabs;
pub mod tools;
pub use tools::get_recent_file_path;
mod update;
mod windows;

#[cfg(test)]
mod tests;

/// ダウンロード対象のリリース情報・アセット情報のタプル
pub type UpdateTargetInfo = (
    moult_update::ReleaseInfo,
    moult_update::AssetInfo,
    Option<moult_update::AssetInfo>,
);

/// アップデート対象情報のスレッド間共有ハンドル型
pub type SharedUpdateTarget = std::sync::Arc<std::sync::Mutex<Option<UpdateTargetInfo>>>;

/// 大容量軽量モード（LargeFile Mode）を自動有効化するファイルサイズ閾値（5 MB）。
pub const LARGE_FILE_THRESHOLD_BYTES: usize = 5 * 1024 * 1024;

/// 大容量軽量モード（LargeFile Mode）を自動有効化する行数閾値（50,000 行）。
pub const LARGE_FILE_THRESHOLD_LINES: usize = 50_000;

/// 大容量軽量モード時の CSV/TSV 初期列幅サンプリング行数（先頭 1,000 行）。
pub const LARGE_FILE_CSV_SAMPLE_LINES: usize = 1_000;

pub struct App {
    /// 編集中のテキストバッファ
    pub buffer: TextBuffer,
    /// アクティブウィンドウのカーソル
    pub cursor: TextCursor,
    /// Viコマンドエンジン
    pub vi: ViEngine,
    /// インラインCSV/TSVモード
    pub csv_mode: CsvMode,
    /// 罫線描画・編集モード
    pub keisen_mode: KeisenMode,
    /// CSV整列ビューが有効かどうか
    pub is_csv_active: bool,
    /// CSV列幅計算済みのバッファリビジョン
    pub csv_widths_revision: Option<u64>,
    /// 大容量軽量モード（LargeFile Mode）が有効かどうか
    pub is_large_file_mode: bool,
    /// 読み込み専用モード（Read-Only）が有効かどうか
    pub is_read_only: bool,
    /// 文字エンコーディング（UTF-8, Shift_JIS, EUC-JP等）
    pub encoding: CharEncoding,
    /// 改行コード種別（LF, CRLF, CR）
    pub newline: NewlineType,
    /// シンタックスハイライト言語
    pub syntax_lang: SyntaxLang,
    /// スクロールオフセット (表示開始行, 表示開始列)
    pub scroll: (usize, usize),
    /// 開いているファイルのパス
    pub file_path: Option<PathBuf>,
    /// アプリケーション終了フラグ（true でメインループ脱出）
    pub should_quit: bool,
    /// 最下行ステータスバーに表示する一時通知メッセージ
    pub status_message: Option<String>,
    /// コマンドライン遷移直前のビジュアルモード種別（選択範囲付き Ex コマンド実行用）
    pub last_visual_mode: Option<ViMode>,

    // --- 画面分割 (Split / Vsplit) ---
    /// 開かれているエディタウィンドウ一覧
    pub windows: Vec<EditorWindow>,
    /// 現在フォーカスがあるウィンドウのインデックス
    pub active_window: usize,
    /// 階層的ウィンドウレイアウトツリー（Window Layout Tree）
    pub window_tree: WindowTreeNode,
    /// 各ウィンドウの最新描画領域矩形キャッシュ [(win_idx, LogicalRect)]
    pub window_rects: Vec<(usize, LogicalRect)>,
    /// 直近の分割方向 (水平/垂直)
    pub split_axis: SplitAxis,
    /// Ctrl-W ウィンドウコマンド入力待ちフラグ
    pub ctrl_w_pending: bool,

    // --- アウトライン解析 ---
    /// サイドペインにアウトラインを表示するかどうか
    pub show_outline: bool,
    /// アウトラインペインにフォーカスがあるか
    pub outline_focus: bool,
    /// 解析済みのアウトライン項目一覧
    pub outline_items: Vec<OutlineItem>,
    /// 選択中のアウトライン項目のインデックス
    pub selected_outline_idx: usize,
    /// アウトライン解析済みのバッファリビジョン
    pub outline_revision: Option<u64>,
    /// アウトライン解析時の言語種別
    pub outline_lang: SyntaxLang,

    // --- 動的補完 (dabbrev / Ctrl-L, Ctrl-M) ---
    pub dabbrev: DabbrevSession,

    // --- 静的略語展開 (abbrev / Ctrl-;) ---
    pub abbrev: AbbrevManager,

    // --- ダイナミックマクロ (Dynamic Macro / Alt-M) ---
    pub dynamic_macro: DynamicMacroEngine,

    // --- 字句編集予測 (LexEdit / Ctrl-J) ---
    pub lex_edit: LexEditEngine,

    // --- キーボードマクロ (Ctrl-Alt-R / Ctrl-Alt-P) ---
    pub is_recording_macro: bool,
    pub recorded_macro_events: Vec<AppKeyEvent>,
    pub last_macro_events: Option<Vec<AppKeyEvent>>,

    // --- クリップボード履歴 (cbHist) ---
    pub show_clipboard_hist: bool,
    pub selected_cb_idx: usize,

    // --- ローマ字日本語検索 (Migemo / g/) ---
    pub migemo: MigemoEngine,
    pub g_pending: bool,
    pub is_migemo_search: bool,
    pub migemo_query: String,
    pub migemo_last_regex: Option<regex::Regex>,
    pub is_search_highlight_visible: bool,
    /// 直前の Esc キー押下時刻（ダブル Esc 連打による検索ハイライト消去判定用）
    pub last_esc_time: Option<std::time::Instant>,

    // --- ヘルプビューア ---
    pub show_help: bool,
    pub help_title: String,
    pub help_lines: Vec<String>,
    pub help_scroll: usize,
    /// ヘルプを Markdown プレビュー形式で描画するか（`false` で生 Markdown 表示）
    pub help_markdown_preview: bool,

    // --- 印刷・整形プレビュー ---
    pub show_preview: bool,
    pub preview_lines: Vec<String>,
    pub preview_scroll: usize,
    /// 印刷プレビューおよび PDF 出力時の 1 行あたり桁数（既定 80、40〜240）
    pub preview_columns: usize,
    /// 現在表示中のプレビューが `:preview` / `:print` による印刷プレビューかどうか
    pub preview_is_print: bool,

    // --- 2ペイン ファイラー (:filer) ---
    pub show_filer: bool,
    pub filer: Option<vivivi_modes::TwoPaneFiler>,

    /// サイドバー・ファイルツリーの表示トグル要求フラグ (:tree, :explore)
    pub toggle_tree_request: bool,
    /// サイドバー・アウトラインタブの表示トグル要求フラグ (:outline, F8)
    pub toggle_outline_request: bool,
    /// プロジェクト可視化グラフ (Visualize / ViVi 4) の表示フラグ (:visualize, :graph)
    pub show_visualize_graph: bool,

    // --- 変更行ガター追跡 (Change Markers) ---
    pub change_tracker: ChangeTracker,

    // --- 最近使ったファイル & お気に入り (Recent Files / Favorites) ---
    pub recent_manager: RecentManager,
    pub show_recent_modal: bool,
    pub selected_recent_idx: usize,
    /// 設定ダイアログ（GUI / TUI）の表示フラグ
    pub show_preferences_dialog: bool,
    /// TUI 設定ダイアログの選択中カテゴリインデックス (0..6)
    pub tui_settings_category: usize,
    /// TUI 設定ダイアログの選択中項目インデックス
    pub tui_settings_item: usize,
    /// TUI 設定ダイアログで項目ペインにフォーカスがあるか
    pub tui_settings_in_items: bool,
    /// TUI 設定ダイアログを開いた時点の設定バックアップ（キャンセル・ロールバック用）
    pub tui_settings_backup: Option<crate::config::AppConfig>,

    /// 外部コマンド実行ダイアログ (cmdExecDlg) の表示フラグ
    pub show_cmd_exec_dialog: bool,
    /// 外部コマンド実行ダイアログの入力文字列
    pub cmd_exec_input: String,
    /// 外部コマンド実行ダイアログの実行モード (0: 実行のみ, 1: バッファ挿入 `:r!`, 2: 選択行置換 `:[range]!`)
    pub cmd_exec_mode: usize,
    /// 外部コマンド実行結果のプレビュー
    pub cmd_exec_output_preview: Option<String>,

    // --- 不可視文字可視化 (:set list / :set nolist) ---
    pub list_chars_config: ListCharsConfig,

    // --- 永続設定 & 表示オプション ---
    pub config: crate::config::AppConfig,
    /// 現在適用中のカラーテーマ（TUI / GUI 共通）
    pub active_theme: crate::theme::Theme,
    pub show_line_numbers: bool,
    pub relative_number: bool,
    /// エディタ上部の桁ルーラー（`----+----1----+----2...`）を表示するかどうか
    pub show_ruler: bool,
    pub tab_width: usize,
    pub wrap: bool,

    // --- クラッシュリカバリ・スワップファイル (.swp) ---
    pub key_stroke_count: usize,
    pub has_swap_warning: bool,
    /// クラッシュダンプ集約スナップショットの最終同期シグネチャ
    pub crash_dump_signature: u64,

    // --- バイナリモード (Hex Editor) ---
    pub is_hex_mode: bool,
    pub hex_doc: Option<HexDocument>,
    pub hex_cursor: HexCursor,
    pub hex_scroll: usize,

    // --- LSP (Language Server Protocol) ---
    pub lsp_manager: Option<LspManager>,
    pub lsp_hover_text: Option<String>,
    pub lsp_show_hover: bool,
    pub lsp_show_diagnostics_panel: bool,
    pub lsp_synced_revision: u64,
    pub lsp_doc_version: i32,
    pub lsp_completions: Vec<String>,

    // --- Tree-sitter 構文木解析 & スマート選択 ---
    pub treesitter: Option<TreeSitterEngine>,
    pub treesitter_revision: u64,
    pub treesitter_lang: SyntaxLang,
    pub current_smart_selection: Option<AstSelectionRange>,

    // --- マルチタブ管理 (Tab Bar UI) ---
    pub tabs: Vec<crate::tui::tab::TabPage>,
    pub active_tab: usize,
    pub next_tab_id: usize,

    // --- 自動アップデート (moult-update) ---
    /// アップデート管理エンジン
    pub update_manager: std::sync::Arc<moult_update::UpdateManager>,
    /// ダウンロード対象のリリース情報キャッシュ
    pub update_target: SharedUpdateTarget,
    /// ダウンロード・解凍済みステージングディレクトリ（適用準備完了時）
    pub update_staging_dir: std::sync::Arc<std::sync::Mutex<Option<PathBuf>>>,
}

impl App {
    /// 新規テキストまたは指定ファイルの内容から [`App`] インスタンスを初期化・生成します。
    ///
    /// 新規作成ファイルの場合は拡張子に応じたテンプレートが自動探索・展開され、
    /// 既存ファイルの場合は永続化アンドゥログ（`.undodir`）の復元と最近使ったファイル履歴の追加が行われます。
    ///
    /// # 引数
    /// - `initial_text`: 起動時の初期テキストバッファ内容
    /// - `file_path`: 開くファイルのパス（新規・無名ファイルの場合は `None`）
    /// - `encoding`: 文字エンコーディング
    /// - `newline`: 改行コード種別
    ///
    /// # Examples
    /// ```rust,ignore
    /// use vivivi_app::tui::App;
    ///
    /// let app = App::new("test content", None, Default::default(), Default::default());
    /// assert_eq!(app.buffer.line_count(), 1);
    /// ```
    pub fn new(
        initial_text: &str,
        file_path: Option<PathBuf>,
        encoding: CharEncoding,
        newline: NewlineType,
    ) -> Self {
        let mut buffer = TextBuffer::from_text(initial_text);
        let is_large_file_mode = Self::is_buffer_large(&buffer);
        if let Some(ref path) = file_path {
            if !path.exists() && initial_text.is_empty() {
                let tm = vivivi_modes::TemplateManager::new();
                let date_str = current_date_str();
                let dt_str = current_datetime_str();
                let time_str = dt_str.split_whitespace().nth(1).unwrap_or("00:00:00");
                if let Some(res) = tm.load_and_expand(path, &date_str, time_str) {
                    buffer = TextBuffer::from_text(&res.text);
                }
            } else if !is_large_file_mode {
                let _ = buffer.load_undofile(path);
            }
        }
        let is_large_file_mode = Self::is_buffer_large(&buffer);
        let mut csv_mode = CsvMode::default();
        let csv_ext = file_path.as_ref().and_then(|p| {
            p.extension()
                .and_then(|ext| ext.to_str())
                .map(|s| s.to_ascii_lowercase())
        });
        let is_csv = matches!(csv_ext.as_deref(), Some("csv" | "tsv"));
        if csv_ext.as_deref() == Some("tsv") {
            csv_mode.options.delimiter = vivivi_modes::Delimiter::Tab;
        }
        let csv_widths_revision = if is_csv {
            if is_large_file_mode {
                let sample_count = buffer.line_count().min(LARGE_FILE_CSV_SAMPLE_LINES);
                let sample_lines: Vec<String> = (0..sample_count)
                    .filter_map(|i| buffer.get_line(i))
                    .collect();
                csv_mode.calculate_widths(sample_lines.iter().map(|s| s.as_str()));
            } else {
                let all_lines = buffer.all_lines();
                csv_mode.calculate_widths(all_lines.iter().map(|s| s.as_str()));
            }
            Some(buffer.revision())
        } else {
            None
        };

        let syntax_lang = file_path
            .as_ref()
            .map(SyntaxLang::from_path)
            .unwrap_or(SyntaxLang::PlainText);

        let initial_cursor = TextCursor::new(0, 0);
        let initial_window = EditorWindow::new(0, 0);

        #[cfg(not(test))]
        let config = crate::config::AppConfig::load_or_default(None);
        #[cfg(test)]
        let config = crate::config::AppConfig::default();

        let active_theme = crate::theme::Theme::load_by_name(&config.appearance.theme);
        let show_line_numbers = config.appearance.line_number;
        let relative_number = config.appearance.relative_number;
        let show_ruler = config.appearance.ruler;
        let tab_width = config.editing.tab_width;
        let wrap = config.appearance.wrap;

        let mut vi = ViEngine::new();
        vi.ignorecase = config.editing.ignorecase;
        vi.smartcase = config.editing.smartcase;
        #[cfg(not(test))]
        let clipboard_provider = crate::tui::clipboard::SystemClipboard::new_shared();
        #[cfg(test)]
        let clipboard_provider = crate::tui::clipboard::MockClipboard::new_shared();
        vi.set_clipboard_provider(clipboard_provider);

        let cb_opt = vivivi_vi::ClipboardOption::parse(&config.general.clipboard);
        vi.set_clipboard_option(cb_opt);
        if let Some(ref path) = file_path {
            vi.current_file_path = path.to_string_lossy().to_string();
        }

        // 変更行ガター追跡の初期化（大容量モード時は全行コピー・追跡を自動オフ）
        let mut change_tracker = if is_large_file_mode {
            let mut ct = ChangeTracker::new(&[]);
            ct.enabled = false;
            ct
        } else {
            let lines: Vec<String> = buffer.all_lines();
            let mut ct = ChangeTracker::new(&lines);
            ct.enabled = config.appearance.gutter_markers;
            ct
        };
        if is_large_file_mode {
            change_tracker.enabled = false;
        }

        // 最近使ったファイルとお気に入りの読み込み
        let mut recent_manager = RecentManager::new();
        #[cfg(not(test))]
        {
            let recent_file_path = get_recent_file_path();
            let _ = recent_manager.load_from_file(&recent_file_path);
            if let Some(ref path) = file_path {
                recent_manager.add_recent(path.clone());
                let _ = recent_manager.save_to_file(&recent_file_path);
            }
        }
        #[cfg(test)]
        {
            if let Some(ref path) = file_path {
                recent_manager.add_recent(path.clone());
            }
        }

        let list_chars_config = ListCharsConfig {
            enabled: config.invisibles.enabled,
            zenkaku_space: config.invisibles.zenkaku_space.clone().into(),
            space: config.invisibles.space,
            eol: config.invisibles.eol,
            ..Default::default()
        };

        let mut has_swap_warning = false;
        let mut initial_status_message = None;
        if let Some(ref path) = file_path
            && vivivi_core::SwapFile::exists_for(path)
        {
            has_swap_warning = true;
            initial_status_message = Some(
                "⚠️ 未保存スワップファイルが存在します。復元するには ':recover' を実行してください"
                    .to_string(),
            );
        }

        // --- 自動アップデート (moult-update) マネージャー初期化 ---
        let current_exe_name = std::env::current_exe()
            .ok()
            .and_then(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .map(|s| s.to_string())
            })
            .unwrap_or_else(|| "vivivi.exe".to_string());

        let (target_bin, pair_bin) = if current_exe_name.to_lowercase().contains("gui") {
            ("vivivi-gui.exe".to_string(), "vivivi.exe".to_string())
        } else {
            ("vivivi.exe".to_string(), "vivivi-gui.exe".to_string())
        };

        let update_config = moult_update::UpdateConfig::new(
            "tkshnkgwr",
            "vivivi",
            env!("CARGO_PKG_VERSION"),
            target_bin,
        )
        .with_pair_bin(pair_bin)
        .with_asset_filter("windows-x86_64");

        let update_manager = std::sync::Arc::new(moult_update::UpdateManager::new(update_config));
        let update_target = std::sync::Arc::new(std::sync::Mutex::new(None));
        let update_staging_dir = std::sync::Arc::new(std::sync::Mutex::new(None));

        #[cfg(not(test))]
        if config.general.check_update {
            let mgr = std::sync::Arc::clone(&update_manager);
            let target_lock = std::sync::Arc::clone(&update_target);
            let _ = std::thread::Builder::new()
                .name("vivivi-update-check".to_string())
                .spawn(move || {
                    if let Ok(moult_update::UpdateCheckResult::UpdateAvailable {
                        latest_release,
                        target_asset,
                        sha256_asset,
                        ..
                    }) = mgr.check(false)
                    {
                        *target_lock.lock().unwrap_or_else(|e| e.into_inner()) =
                            Some((*latest_release, target_asset, sha256_asset));
                    }
                });
        }

        let treesitter = if is_large_file_mode {
            None
        } else {
            let mut ts_engine = TreeSitterEngine::new();
            if ts_engine.set_language(syntax_lang) {
                ts_engine.parse(initial_text);
                Some(ts_engine)
            } else {
                None
            }
        };

        let is_read_only = file_path
            .as_ref()
            .map(|p| Self::is_path_read_only(p))
            .unwrap_or(false);

        let initial_tab = crate::tui::tab::TabPage {
            id: 1,
            buffer: buffer.clone(),
            cursor: initial_cursor.clone(),
            windows: vec![initial_window.clone()],
            active_window: 0,
            window_tree: WindowTreeNode::new(0),
            split_axis: SplitAxis::Horizontal,
            file_path: file_path.clone(),
            encoding,
            newline,
            syntax_lang,
            scroll: (0, 0),
            change_tracker: change_tracker.clone(),
            is_read_only,
        };

        let treesitter_revision = buffer.revision();

        let mut app = Self {
            buffer,
            cursor: initial_cursor,
            vi,
            csv_mode,
            keisen_mode: KeisenMode::new(),
            is_csv_active: is_csv,
            csv_widths_revision,
            is_large_file_mode,
            is_read_only,
            encoding,
            newline,
            syntax_lang,
            scroll: (0, 0),
            file_path,
            should_quit: false,
            status_message: initial_status_message,
            last_visual_mode: None,

            windows: vec![initial_window],
            active_window: 0,
            window_tree: WindowTreeNode::new(0),
            window_rects: Vec::new(),
            split_axis: SplitAxis::Horizontal,
            ctrl_w_pending: false,

            show_outline: false,
            outline_focus: false,
            outline_items: Vec::new(),
            selected_outline_idx: 0,
            outline_revision: None,
            outline_lang: syntax_lang,

            dabbrev: DabbrevSession::new(),
            abbrev: AbbrevManager::new(),
            dynamic_macro: DynamicMacroEngine::new(),
            lex_edit: LexEditEngine::new(),
            is_recording_macro: false,
            recorded_macro_events: Vec::new(),
            last_macro_events: None,
            show_clipboard_hist: false,
            selected_cb_idx: 0,
            migemo: MigemoEngine::new(),
            g_pending: false,
            is_migemo_search: false,
            migemo_query: String::new(),
            migemo_last_regex: None,
            is_search_highlight_visible: true,
            last_esc_time: None,

            show_help: false,
            help_title: String::new(),
            help_lines: Vec::new(),
            help_scroll: 0,
            help_markdown_preview: true,

            show_preview: false,
            preview_lines: Vec::new(),
            preview_scroll: 0,
            preview_columns: vivivi_modes::PrintSettings::default().columns_per_line,
            preview_is_print: false,

            show_filer: false,
            filer: None,
            toggle_tree_request: false,
            toggle_outline_request: false,
            show_visualize_graph: false,

            change_tracker,
            recent_manager,
            show_recent_modal: false,
            selected_recent_idx: 0,
            show_preferences_dialog: false,
            tui_settings_category: 0,
            tui_settings_item: 0,
            tui_settings_in_items: false,
            tui_settings_backup: None,
            show_cmd_exec_dialog: false,
            cmd_exec_input: String::new(),
            cmd_exec_mode: 0,
            cmd_exec_output_preview: None,
            list_chars_config,

            active_theme,
            config,
            show_line_numbers,
            relative_number,
            show_ruler,
            tab_width,
            wrap,
            key_stroke_count: 0,
            has_swap_warning,
            crash_dump_signature: 0,

            is_hex_mode: false,
            hex_doc: None,
            hex_cursor: HexCursor::new(),
            hex_scroll: 0,

            lsp_manager: None,
            lsp_hover_text: None,
            lsp_show_hover: false,
            lsp_show_diagnostics_panel: false,
            lsp_synced_revision: 0,
            lsp_doc_version: 0,
            lsp_completions: Vec::new(),

            treesitter,
            treesitter_revision,
            treesitter_lang: syntax_lang,
            current_smart_selection: None,

            tabs: vec![initial_tab],
            active_tab: 0,
            next_tab_id: 2,

            update_manager,
            update_target,
            update_staging_dir,
        };
        app.refresh_outline();
        app
    }

    /// アクティブウィンドウにおける現在のカーソル座標を取得します。
    ///
    /// # 戻り値
    /// 行・列（0-based）を表す [`CursorPosition`]
    ///
    /// # Examples
    /// ```rust,ignore
    /// use vivivi_app::tui::App;
    ///
    /// let app = App::new("test", None, Default::default(), Default::default());
    /// assert_eq!(app.cursor_pos().line, 0);
    /// ```
    pub fn cursor_pos(&self) -> CursorPosition {
        self.cursor.pos
    }

    /// 現在の Vi 操作モード（ノーマル、挿入、ビジュアル等）を取得します。
    ///
    /// # 戻り値
    /// 現在有効な [`ViMode`]
    ///
    /// # Examples
    /// ```rust,ignore
    /// use vivivi_app::tui::App;
    /// use vivivi_vi::ViMode;
    ///
    /// let app = App::new("test", None, Default::default(), Default::default());
    /// assert_eq!(app.mode(), ViMode::Normal);
    /// ```
    pub fn mode(&self) -> ViMode {
        self.vi.mode()
    }

    /// 単一文字を Vi コマンドエンジンに投入し、確定したコマンドを実行します。
    ///
    /// 検索コマンドの場合はハイライト表示を更新し、印刷プレビュー等が要求された場合は
    /// プレビュー画面を自動展開します。
    ///
    /// # 引数
    /// - `ch`: 投入する入力文字
    ///
    /// # Examples
    /// ```rust,ignore
    /// use vivivi_app::tui::App;
    ///
    /// let mut app = App::new("hello", None, Default::default(), Default::default());
    /// app.feed_vi_char('x'); // 1文字削除
    /// ```
    pub fn feed_vi_char(&mut self, ch: char) {
        let prev_mode = self.vi.mode();
        if let Some(cmd) = self.vi.feed_char(ch) {
            if self.is_read_only && !Self::is_vi_command_allowed_in_read_only(&cmd) {
                self.vi.set_mode(prev_mode);
                self.guard_read_only();
                return;
            }
            match &cmd {
                vivivi_vi::ViCommand::SearchForward(_)
                | vivivi_vi::ViCommand::SearchBackward(_)
                | vivivi_vi::ViCommand::SearchWordUnderCursor { .. } => {
                    self.migemo_last_regex = None;
                    self.is_search_highlight_visible = true;
                }
                vivivi_vi::ViCommand::SearchNext | vivivi_vi::ViCommand::SearchPrev => {
                    self.is_search_highlight_visible = true;
                }
                vivivi_vi::ViCommand::EnterMode(mode) => {
                    if *mode == ViMode::CommandLine {
                        self.last_visual_mode = if prev_mode.is_visual() {
                            Some(prev_mode)
                        } else {
                            None
                        };
                    } else if mode.is_visual() {
                        self.last_visual_mode = Some(*mode);
                    } else if *mode == ViMode::Normal {
                        self.last_visual_mode = None;
                    }
                }
                _ => {}
            }

            // 罫線保護モード有効時の 'x' / 'X' による文字削除対応
            if self.keisen_mode.is_active {
                match cmd {
                    vivivi_vi::ViCommand::DeleteChar(count) => {
                        for _ in 0..count {
                            vivivi_modes::KeisenMode::delete_char_protected(
                                &mut self.buffer,
                                &mut self.cursor.pos,
                                false,
                            );
                        }
                        if let Some(win) = self.windows.get_mut(self.active_window) {
                            win.cursor = self.cursor.clone();
                            win.scroll = self.scroll;
                        }
                        return;
                    }
                    vivivi_vi::ViCommand::DeletePrevChar(count) => {
                        for _ in 0..count {
                            vivivi_modes::KeisenMode::delete_char_protected(
                                &mut self.buffer,
                                &mut self.cursor.pos,
                                true,
                            );
                        }
                        if let Some(win) = self.windows.get_mut(self.active_window) {
                            win.cursor = self.cursor.clone();
                            win.scroll = self.scroll;
                        }
                        return;
                    }
                    _ => {}
                }
            }

            let res = self.vi.execute(&cmd, &mut self.buffer, &mut self.cursor);
            if let Some(adjust) = res.scroll_adjust {
                match adjust {
                    vivivi_vi::ScrollTarget::Top => {
                        self.scroll.0 = self.cursor.pos.line;
                    }
                    vivivi_vi::ScrollTarget::Center => {
                        let view_height = 24usize;
                        let half = view_height / 2;
                        self.scroll.0 = self.cursor.pos.line.saturating_sub(half);
                    }
                    vivivi_vi::ScrollTarget::Bottom => {
                        let view_height = 24usize;
                        self.scroll.0 = (self.cursor.pos.line + 1).saturating_sub(view_height);
                    }
                }
            }
            if let Some(win) = self.windows.get_mut(self.active_window) {
                win.cursor = self.cursor.clone();
                win.scroll = self.scroll;
            }
            if let Some(msg) = res.message {
                self.status_message = Some(msg);
            }
            if let Some(preview_str) = res.preview_requested {
                self.preview_lines = preview_str.lines().map(|s| s.to_string()).collect();
                self.show_preview = true;
                self.preview_scroll = 0;
                self.preview_is_print = true;
            }
        }
    }

    /// 現在の表示領域の高さ・幅に合わせてエディタ画面のスクロールオフセットを自動調整します。
    ///
    /// カーソルが常に可視領域内に収まるよう、垂直・水平スクロール位置をクランプします。
    ///
    /// # 引数
    /// - `view_height`: 可視行数
    /// - `view_width`: 可視カラム幅
    ///
    /// # Examples
    /// ```rust,ignore
    /// use vivivi_app::tui::App;
    ///
    /// let mut app = App::new("test", None, Default::default(), Default::default());
    /// app.adjust_scroll(24, 80);
    /// ```
    pub fn adjust_scroll(&mut self, view_height: usize, view_width: usize) {
        let cur = self.cursor_pos();

        // 垂直スクロール
        if cur.line < self.scroll.0 {
            self.scroll.0 = cur.line;
        } else if cur.line >= self.scroll.0 + view_height {
            self.scroll.0 = cur.line - view_height + 1;
        }

        // 水平スクロール（nowrap または CSV モード時に適用、通常の wrap 時は常に0）
        if self.wrap && !self.is_csv_active {
            self.scroll.1 = 0;
        } else {
            let cur_visual_col = self.visual_col_at(cur.line, cur.col);
            if cur_visual_col < self.scroll.1 {
                self.scroll.1 = cur_visual_col;
            } else if cur_visual_col >= self.scroll.1 + view_width {
                self.scroll.1 = cur_visual_col - view_width + 1;
            }
        }

        // アクティブウィンドウの状態と同期
        if let Some(win) = self.windows.get_mut(self.active_window) {
            win.cursor = self.cursor.clone();
            win.scroll = self.scroll;
        }
    }

    /// 指定ファイルパスが OS の読み取り専用属性を持つかどうかを判定します。
    pub fn is_path_read_only(path: &std::path::Path) -> bool {
        std::fs::metadata(path)
            .map(|m| m.permissions().readonly())
            .unwrap_or(false)
    }

    /// 読み込み専用モード（Read-Only）の有効／無効を切り替えます。
    ///
    /// 有効化時に挿入／置換モード中の場合は安全のためノーマルモードへ復帰し、
    /// アクティブタブの `is_read_only` 状態も同期します。
    pub fn set_read_only(&mut self, read_only: bool) {
        self.is_read_only = read_only;
        if let Some(tab) = self.tabs.get_mut(self.active_tab) {
            tab.is_read_only = read_only;
        }
        if read_only && matches!(self.mode(), ViMode::Insert | ViMode::Replace) {
            self.vi.set_mode(ViMode::Normal);
        }
    }

    /// 読み込み専用モード中であれば警告メッセージを設定して `true` を返します。
    pub fn guard_read_only(&mut self) -> bool {
        if self.is_read_only {
            self.status_message = Some(
                "🔒 読み込み専用モードです（編集するには :set noro で解除してください）"
                    .to_string(),
            );
            true
        } else {
            false
        }
    }

    /// 読み込み専用モード中でも安全に実行できる（バッファを変更しない）Vi コマンドかを判定します。
    fn is_vi_command_allowed_in_read_only(cmd: &vivivi_vi::ViCommand) -> bool {
        use vivivi_vi::{Operator, ViCommand};
        matches!(
            cmd,
            ViCommand::Move(_)
                | ViCommand::Operate {
                    op: Operator::Yank,
                    ..
                }
                | ViCommand::OperateLine {
                    op: Operator::Yank,
                    ..
                }
                | ViCommand::VisualOperate {
                    op: Operator::Yank,
                    ..
                }
                | ViCommand::EnterMode(
                    ViMode::Normal
                        | ViMode::Visual
                        | ViMode::VisualLine
                        | ViMode::VisualBlock
                        | ViMode::CommandLine
                )
                | ViCommand::SearchForward(_)
                | ViCommand::SearchBackward(_)
                | ViCommand::SearchNext
                | ViCommand::SearchPrev
                | ViCommand::SearchWordUnderCursor { .. }
                | ViCommand::JumpToLastEdit { .. }
                | ViCommand::SetMark(_)
                | ViCommand::JumpMark { .. }
                | ViCommand::ListMarks
                | ViCommand::TagJump(_)
                | ViCommand::TagPop
                | ViCommand::ListTags
                | ViCommand::ExCommand(_)
                | ViCommand::RecordMacro(_)
                | ViCommand::StopRecordMacro
                | ViCommand::Fold(_)
                | ViCommand::ScrollAdjust(_)
        )
    }

    /// 指定バッファが大容量軽量モード（LargeFile Mode）の自動発動閾値を超えているか判定します。
    ///
    /// サイズが [`LARGE_FILE_THRESHOLD_BYTES`]（5 MB）超、または行数が [`LARGE_FILE_THRESHOLD_LINES`]（50,000 行）超で `true` を返します。
    pub fn is_buffer_large(buffer: &TextBuffer) -> bool {
        buffer.len() > LARGE_FILE_THRESHOLD_BYTES
            || buffer.line_count() > LARGE_FILE_THRESHOLD_LINES
    }

    /// 大容量軽量モード（LargeFile Mode）の有効／無効を切り替えます。
    ///
    /// 有効時は Tree-sitter・LSP 全量同期・ChangeTracker・アウトライン・クラッシュダンプスナップショットを自動抑制し、
    /// 無効時は通常設定（ガター変更追跡・Tree-sitter・アウトライン）を復元します。
    pub fn set_large_file_mode(&mut self, enabled: bool) {
        self.is_large_file_mode = enabled;
        if enabled {
            self.treesitter = None;
            self.current_smart_selection = None;
            if let Some(mut mgr) = self.lsp_manager.take() {
                mgr.stop_server();
                self.lsp_doc_version = 0;
                self.lsp_synced_revision = 0;
                self.lsp_completions.clear();
            }
            self.change_tracker = ChangeTracker::new(&[]);
            self.change_tracker.enabled = false;
            self.outline_items.clear();
            self.outline_revision = Some(self.buffer.revision());
            crate::panic_log::clear_crash_dump_snapshot();
            self.crash_dump_signature = 0;
        } else {
            let lines = self.buffer.all_lines();
            self.change_tracker = ChangeTracker::new(&lines);
            self.change_tracker.enabled = self.config.appearance.gutter_markers;
            self.reinit_treesitter();
            self.refresh_outline();
        }
        if self.is_csv_active {
            self.refresh_csv_widths();
        }
    }

    /// 現在のバッファから CSV/TSV の各列最大幅を再計算します。
    ///
    /// 大容量軽量モード時は全行を走査せず、先頭 [`LARGE_FILE_CSV_SAMPLE_LINES`] 行（1,000 行）のみを
    /// サンプリングして列幅を算出します。
    pub fn refresh_csv_widths(&mut self) {
        if self.is_large_file_mode {
            let sample_count = self.buffer.line_count().min(LARGE_FILE_CSV_SAMPLE_LINES);
            let sample_lines: Vec<String> = (0..sample_count)
                .filter_map(|i| self.buffer.get_line(i))
                .collect();
            self.csv_mode
                .calculate_widths(sample_lines.iter().map(|s| s.as_str()));
        } else {
            let lines = self.buffer.all_lines();
            self.csv_mode
                .calculate_widths(lines.iter().map(|s| s.as_str()));
        }
        self.csv_widths_revision = Some(self.buffer.revision());
    }

    /// 指定された可視行範囲の CSV 列幅のみを差分拡張します（大容量モード用）。
    pub fn update_csv_widths_for_visible_range(&mut self, start_line: usize, count: usize) {
        if !self.is_csv_active || !self.is_large_file_mode {
            return;
        }
        let total = self.buffer.line_count();
        let end = start_line.saturating_add(count).min(total);
        if start_line >= end {
            return;
        }
        let visible: Vec<String> = (start_line..end)
            .filter_map(|i| self.buffer.get_line(i))
            .collect();
        self.csv_mode
            .update_widths_for_lines(visible.iter().map(|s| s.as_str()));
    }

    /// CSV モード有効時にバッファが変更されていれば列幅キャッシュを最新化します。
    ///
    /// 大容量軽量モード時は全行再計算を行わず、編集行および現在可視範囲周辺のみを差分更新します。
    pub fn sync_csv_widths_if_dirty(&mut self) {
        if !self.is_csv_active {
            return;
        }
        let rev = self.buffer.revision();
        if self.csv_widths_revision != Some(rev) {
            if self.is_large_file_mode {
                let mut target_lines = Vec::new();
                if let Some(cur_line) = self.buffer.get_line(self.cursor.pos.line) {
                    target_lines.push(cur_line);
                }
                let vis_start = self.scroll.0;
                let vis_end = (vis_start + 80).min(self.buffer.line_count());
                for idx in vis_start..vis_end {
                    if idx != self.cursor.pos.line
                        && let Some(line) = self.buffer.get_line(idx)
                    {
                        target_lines.push(line);
                    }
                }
                self.csv_mode
                    .update_widths_for_lines(target_lines.iter().map(|s| s.as_str()));
                self.csv_widths_revision = Some(rev);
            } else {
                self.refresh_csv_widths();
            }
        }
    }

    /// 現在開いている全タブから未保存（`is_modified()`）バッファを収集し、
    /// `vivicrsh.out` 集約ダンプ用のエントリ一覧を返します。
    ///
    /// 大容量閾値を超えるバッファはメモリ枯渇防止のため全本文コピーを抑制します。
    pub fn collect_unsaved_crash_dump_entries(&self) -> Vec<crate::panic_log::CrashDumpEntry> {
        let mut entries = Vec::new();
        let format_label = |path: Option<&PathBuf>| -> String {
            path.map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_else(|| "[無名]".to_string())
        };

        if self.tabs.is_empty() {
            if self.buffer.is_modified()
                && !self.is_large_file_mode
                && !Self::is_buffer_large(&self.buffer)
            {
                entries.push(crate::panic_log::CrashDumpEntry {
                    label: format_label(self.file_path.as_ref()),
                    content: self.buffer.to_string(),
                });
            }
            return entries;
        }

        for (idx, tab) in self.tabs.iter().enumerate() {
            if idx == self.active_tab {
                if self.buffer.is_modified()
                    && !self.is_large_file_mode
                    && !Self::is_buffer_large(&self.buffer)
                {
                    entries.push(crate::panic_log::CrashDumpEntry {
                        label: format_label(self.file_path.as_ref()),
                        content: self.buffer.to_string(),
                    });
                }
            } else if tab.buffer.is_modified() && !Self::is_buffer_large(&tab.buffer) {
                entries.push(crate::panic_log::CrashDumpEntry {
                    label: format_label(tab.file_path.as_ref()),
                    content: tab.buffer.to_string(),
                });
            }
        }

        entries
    }

    /// 未保存バッファ構成が変化した際のみ、パニックフック用のクラッシュダンプスナップショットを更新します。
    ///
    /// 大容量軽量モード時は全本文コピーによるメモリ圧迫を防止するためスナップショット更新を抑制します。
    pub fn sync_crash_dump_snapshot(&mut self) {
        if self.is_large_file_mode {
            if self.crash_dump_signature != 0 {
                crate::panic_log::clear_crash_dump_snapshot();
                self.crash_dump_signature = 0;
            }
            return;
        }
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();
        self.active_tab.hash(&mut hasher);
        self.tabs.len().hash(&mut hasher);
        self.buffer.revision().hash(&mut hasher);
        self.buffer.is_modified().hash(&mut hasher);
        self.file_path.hash(&mut hasher);
        for (idx, tab) in self.tabs.iter().enumerate() {
            if idx != self.active_tab {
                tab.id.hash(&mut hasher);
                tab.buffer.revision().hash(&mut hasher);
                tab.buffer.is_modified().hash(&mut hasher);
                tab.file_path.hash(&mut hasher);
            }
        }
        let sig = hasher.finish();
        if sig == self.crash_dump_signature {
            return;
        }
        self.crash_dump_signature = sig;

        let entries = self.collect_unsaved_crash_dump_entries();
        crate::panic_log::update_crash_dump_snapshot(entries);
    }

    /// 現在開いている全未保存バッファを `vivicrsh.out` 形式で単一ファイルへ集約ダンプします。
    ///
    /// `path` が `None` の場合は [`crate::panic_log::default_crash_dump_path`] へ保存します。
    /// 未保存バッファが 1 件もない場合はファイルを作成せず `Ok(None)` を返します。
    ///
    /// # Errors
    /// ディレクトリ作成またはファイル書き込みに失敗した場合に [`std::io::Error`] を返します。
    pub fn export_crash_dump(
        &self,
        path: Option<&std::path::Path>,
    ) -> std::io::Result<Option<PathBuf>> {
        let entries = self.collect_unsaved_crash_dump_entries();
        let target = path
            .map(|p| p.to_path_buf())
            .unwrap_or_else(crate::panic_log::default_crash_dump_path);
        crate::panic_log::write_crash_dump_to_path(&target, &entries)
    }

    /// フロントエンド非依存のキーイベントを処理します（GUI / TUI 共通）。
    pub fn handle_key(&mut self, event: impl Into<AppKeyEvent>) {
        let app_ev: AppKeyEvent = event.into();
        crate::tui::event::handle_key_event(self, app_ev.into());
    }

    /// Exコマンド文字列を実行します（`:w`, `:q`, `:set fenc=...` 等、GUI / TUI 共通）。
    pub fn execute_ex(&mut self, cmd: &str) {
        crate::tui::event::execute_ex_command(self, cmd);
    }
}

/// 現在日時（UTC）を YYYY-MM-DD HH:MM:SS 形式の文字列で取得します。
pub fn current_datetime_str() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    crate::panic_log::format_utc_datetime_from_secs(secs)
}

/// 現在日付（UTC）を YYYY-MM-DD 形式の文字列で取得します。
pub fn current_date_str() -> String {
    current_datetime_str()[..10].to_string()
}
