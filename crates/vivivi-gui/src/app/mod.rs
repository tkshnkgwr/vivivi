//! エディタ画面レイアウト ＆ 共通 [`App`] コア接続・日本語 IME 統合モジュール。
//!
//! `eframe::App` のライフサイクル内で、Tokyo Night を基調とした 4 ペイン構成
//! （`panels` / `canvas` / `modals` / `settings_dialog`）を構築し、
//! `egui` 標準の `TextEdit` を一切使用せず、`ui.painter()` による等幅グリッド描画、
//! OS ネイティブの日本語 IME インライン入力・座標通知、および削除文字落下アニメーションを実現します。

pub mod async_tree;
mod canvas;
mod input;
mod modals;
pub(crate) mod panels;
mod settings_dialog;

pub use async_tree::{
    AsyncFileTree, FileEntryNode, RecursiveFileCount, ScanStatus, VisibleTreeRow,
};
pub use settings_dialog::{SettingsCategory, SettingsDialogState, SettingsSubCategory};

pub use input::egui_key_to_app_key;

use eframe::egui;
use egui::{Color32, Pos2, Rect};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use vivivi_app::App;
use vivivi_modes::TokenType;
use vivivi_vi::ViMode;

use crate::particles::ParticleManager;
#[cfg(test)]
use crate::theme::colors;

/// 左サイドバーの表示タブ種別。
///
/// # Examples
/// ```
/// use vivivi_gui::SidebarTab;
///
/// let tab = SidebarTab::Files;
/// assert_eq!(tab, SidebarTab::Files);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarTab {
    /// プロジェクト・ファイルツリー
    Files,
    /// プロジェクト内 Grep 検索
    Search,
    /// シンボル・見出しアウトライン
    Outline,
    /// Git 変更ファイル一覧・簡易 Diff プレビュー（閲覧専用）
    Git,
}

/// `vivivi-gui` デスクトップアプリケーションの全体状態。
///
/// `vivivi-app` の共通ヘッドレスコア（[`App`]）を内包し、サイドバーやミニマップの開閉状態、
/// 日本語 IME のプリエディット文字列、および削除文字パーティクル物理エンジンを管理します。
///
/// # Examples
/// ```
/// use vivivi_app::App;
/// use vivivi_core::{CharEncoding, NewlineType};
/// use vivivi_gui::ViviviGuiApp;
///
/// let core = App::new("fn main() {}", None, CharEncoding::Utf8, NewlineType::Lf);
/// let gui = ViviviGuiApp::from_core(core);
/// assert!(gui.sidebar_open);
/// assert!(gui.minimap_open);
/// ```
pub struct ViviviGuiApp {
    /// エディタ基幹セッション層（App）
    pub core: App,
    /// サイドバー開閉フラグ
    pub sidebar_open: bool,
    /// サイドバーの選択タブ
    pub sidebar_tab: SidebarTab,
    /// サイドバーの幅
    pub sidebar_width: f32,
    /// ミニマップ表示フラグ
    pub minimap_open: bool,
    /// ミニマップの幅
    pub minimap_width: f32,
    /// ファイルツリーが現在参照しているディレクトリパス
    pub current_dir: PathBuf,
    /// ファイルツリー用キャッシュ（`current_dir` 直下の項目）
    pub cached_files: Vec<PathBuf>,
    /// 日本語 IME が現在有効（変換セッション中）かどうか
    pub ime_enabled: bool,
    /// 日本語 IME の未確定文字列（Preedit）
    pub ime_preedit: String,
    /// 直近フレームで計算されたアクティブカーソルのスクリーン矩形（IME 座標通知用）
    pub last_cursor_rect: Option<Rect>,
    /// エディタのフォントサイズ（pt）
    pub font_size: f32,
    /// エディタの行高（px）
    pub line_height: f32,
    /// 削除文字の落下アニメーション用パーティクルマネージャ
    pub particles: ParticleManager,
    /// 直近フレームにおけるアクティブウィンドウ本文領域の左上スクリーン座標
    pub last_active_text_origin: Pos2,
    /// 直近フレームにおける等幅半角1文字のピクセル幅
    pub last_char_width: f32,
    /// ミニマップ構造キャッシュ（インデント幅, 長さ）のリスト
    pub minimap_cache: Vec<(f32, f32)>,
    /// ミニマップキャッシュ作成時のバッファ状態キー (文字数, 行数)
    pub minimap_cache_key: (usize, usize),
    /// ミニマップキャッシュ作成時のバッファリビジョン
    pub(crate) minimap_cache_revision: u64,
    /// 直近フレームのエディタ本文描画領域（ホイールスクロール境界判定用）
    pub last_editor_rect: Option<Rect>,
    /// 直近フレームのミニマップ描画領域（ホイールスクロール境界判定用）
    pub last_minimap_rect: Option<Rect>,
    /// 直近フレームの右端縦スクロールバー（Overview Ruler）描画領域
    pub last_scrollbar_rect: Option<Rect>,
    /// 直近フレームの下端横スクロールバー描画領域（nowrap / CSV 時のみ）
    pub last_h_scrollbar_rect: Option<Rect>,
    /// 横スクロールバー／横ホイールによる手動横スクロール中のアンカー `(cursor_pos, buffer_revision, active_window)`
    pub(crate) manual_hscroll_anchor: Option<(vivivi_core::CursorPosition, u64, usize)>,
    /// Overview Ruler / Minimap 用の検索ヒット行キャッシュ
    pub(crate) overview_search_lines: Vec<usize>,
    /// 検索ヒット行キャッシュの整合キー `(buffer_revision, regex_pattern, highlight_visible)`
    pub(crate) overview_search_key: (u64, String, bool),
    /// 構文ハイライト用行トークンキャッシュ（行テキストハッシュ + 言語 -> トークン列）
    pub syntax_cache: HashMap<u64, Vec<vivivi_modes::SyntaxToken>>,
    /// ウィンドウ表示状態（座標、サイズ、最大化フラグ）
    pub window_state: crate::window_state::WindowState,
    /// 現在適用中のカラーテーマ定義
    pub active_theme: vivivi_app::theme::Theme,
    /// 左右2ペイン設定ダイアログ状態
    pub settings_dialog: SettingsDialogState,
    /// 「名前を付けて保存 (Save As)」モーダルダイアログ状態
    pub save_as_dialog: modals::SaveAsDialogState,
    /// 非同期クラウド耐障害ファイルツリー
    pub async_tree: AsyncFileTree,
    /// プロジェクト可視化グラフ (Visualize / ViVi 4)
    pub visualize_graph: Option<crate::visualize::ForceGraph>,
    /// マウス左ドラッグ選択中の分割ウィンドウインデックス
    pub(crate) mouse_drag_window: Option<usize>,
    /// 直近フレームで GUI プレビューモーダルへ反映済みのスクロール行オフセット
    pub(crate) last_preview_scroll: Option<usize>,
    /// 直近フレームで GUI ヘルプモーダルへ反映済みのスクロール行オフセット
    pub(crate) last_help_scroll: Option<usize>,
    /// 直近フレームで egui 側ウィジェットがキーボード入力を要求しているか（DragValue 手入力等の保護）
    pub(crate) egui_wants_keyboard: bool,
    pub(crate) inputs_processed_this_frame: bool,
    pub(crate) last_vi_mode: vivivi_vi::ViMode,
    pub(crate) saved_ime_open: bool,
    /// `winit` の `set_ime_allowed(true)` 完了を待って IME ON を復元するための残りリトライ回数
    pub(crate) pending_ime_restore_frames: u8,
    /// 直近フレームで GUI Hex エディタへ反映済みのカーソル行（自動スクロール追従用）
    pub(crate) last_hex_cursor_row: Option<usize>,
    /// 設定キャンセル等で egui テーマビジュアルの再適用が必要か
    pub(crate) needs_theme_reapply: bool,
    /// 直近フレームで描画されたコマンドライン / Migemo 入力カーソルのスクリーン矩形（IME 位置通知用）
    pub(crate) last_cmdline_cursor_rect: Option<Rect>,
    /// メニューバーのキーボード操作・ドロップダウン開閉状態
    pub(crate) menu_bar: panels::MenuBarState,
    /// Markdown プレビュー用 Mermaid テクスチャキャッシュおよび拡大ビューア状態
    pub(crate) mermaid_cache: crate::mermaid::MermaidCache,
    /// 画像ファイル（SVG / 限定ラスター形式）ビューア状態およびテクスチャキャッシュ
    pub image_viewer: crate::image_viewer::ImageViewerState,
    /// 直近フレームで OS ウィンドウがフォーカスを持っていたか（フォーカス復帰検知用）
    pub(crate) last_window_focused: bool,
    /// Grep 検索クエリ（文字列または正規表現）
    pub grep_query: String,
    /// Grep 検索対象ディレクトリ（既定値は現在のルートフォルダ `current_dir`）
    pub grep_dir: String,
    /// Grep 検索で大文字小文字を区別しないか
    pub grep_ignore_case: bool,
    /// 直近実行した Grep 検索の `ignore_case` 設定（ジャンプ後の `hlsearch` 連携用）
    grep_active_ignore_case: bool,
    /// Grep 検索の拡張子フィルタ（カンマ区切り、既定値: `md,txt`）
    pub grep_ext_filter: String,
    /// Grep 検索の除外フォルダ・パターン（カンマ区切り、設定値から初期化）
    pub grep_exclude_filter: String,
    /// Grep 検索結果一覧
    pub grep_results: Vec<vivivi_modes::GrepMatch>,
    /// Grep 検索エラーメッセージ
    pub grep_error: Option<String>,
    /// Grep 検索を実行済みか
    pub grep_has_searched: bool,
    /// Grep 検索が上限件数／ファイル数で打ち切られたか
    pub grep_truncated: bool,
    /// Grep 検索がバックグラウンド実行中か
    pub grep_in_progress: bool,
    /// Grep 検索キャンセルフラグ
    grep_cancel: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    /// Grep 検索結果受信チャネル
    grep_rx: Option<std::sync::mpsc::Receiver<Result<vivivi_modes::GrepRunResult, String>>>,
    /// 直近の Grep 検索のルートディレクトリ（相対パス表示用）
    pub grep_active_dir: PathBuf,
    /// Grep 検索入力欄へフォーカスを当てる要求フラグ
    pub grep_focus_input: bool,
    /// Zen モード（集中執筆モード）が有効かどうか
    pub zen_mode: bool,
    /// Zen モード時の最大エディタ表示幅 (px)。`f32::INFINITY` の場合はウィンドウ幅いっぱいに表示。
    pub zen_max_width: f32,
    /// ポモドーロタイマー状態
    pub pomodoro: panels::PomodoroTimerState,
    /// Zen モード集中音響コントローラ
    pub ambient_audio: crate::ambient_audio::AmbientAudioController,
    /// 文書比較（2ファイル並列 Diff）モーダル状態
    pub diff_viewer: modals::DiffViewerState,
    /// サイドバー Git パネル状態（閲覧専用・簡易 Diff キャッシュ）
    pub(crate) git_panel: panels::GitPanelState,
    /// 直近のアクティブファイル外部変更チェック時刻
    pub(crate) last_external_check_at: std::time::Instant,
}

impl ViviviGuiApp {
    /// 指定されたディレクトリ直下のファイル・フォルダ一覧を読み込んでソートします。
    pub(crate) fn read_directory_entries(dir: &Path) -> Vec<PathBuf> {
        std::fs::read_dir(dir)
            .map(|read_dir| {
                let mut entries: Vec<PathBuf> =
                    read_dir.filter_map(|e| e.ok().map(|e| e.path())).collect();
                entries.sort_by(|a, b| {
                    let a_is_dir = a.is_dir();
                    let b_is_dir = b.is_dir();
                    if a_is_dir != b_is_dir {
                        b_is_dir.cmp(&a_is_dir)
                    } else {
                        a.cmp(b)
                    }
                });
                entries
            })
            .unwrap_or_default()
    }

    /// 起動時のファイルツリー初期ディレクトリを決定します。
    ///
    /// 初期ファイルが指定されている場合はその親ディレクトリ（実在するディレクトリ）を優先します。
    /// これにより、Windows の「プログラムから開く」等でプロセスのカレントディレクトリが
    /// `Windows\system32` 等になっていても、開いたファイルの所属フォルダが正しく表示されます。
    pub(crate) fn resolve_initial_dir(file_path: Option<&Path>) -> PathBuf {
        let fallback = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let Some(path) = file_path else {
            return fallback;
        };
        let Some(parent) = path.parent() else {
            return fallback;
        };
        if parent.as_os_str().is_empty() {
            return fallback;
        }
        let candidate = if parent.is_absolute() {
            parent.to_path_buf()
        } else {
            fallback.join(parent)
        };
        if candidate.is_dir() {
            candidate
        } else {
            fallback
        }
    }

    /// 共通 [`App`] コアインスタンスから [`ViviviGuiApp`] を生成します。
    ///
    /// `eframe::CreationContext` を必要としないため、ヘッドレスの結合テストや初期化処理から直接呼び出せます。
    ///
    /// # Examples
    /// ```
    /// use vivivi_app::App;
    /// use vivivi_core::{CharEncoding, NewlineType};
    /// use vivivi_gui::ViviviGuiApp;
    ///
    /// let core = App::new("hello", None, CharEncoding::Utf8, NewlineType::Lf);
    /// let gui = ViviviGuiApp::from_core(core);
    /// assert_eq!(gui.core.buffer.to_string(), "hello");
    /// ```
    pub fn from_core(core: App) -> Self {
        let current_dir = Self::resolve_initial_dir(core.file_path.as_deref());
        let initial_grep_dir = current_dir.to_string_lossy().into_owned();
        let initial_grep_active_dir = current_dir.clone();
        let cached_files = Self::read_directory_entries(&current_dir);
        let active_theme = vivivi_app::theme::Theme::load_by_name(&core.config.appearance.theme);
        let initial_config = core.config.clone();
        let async_tree = AsyncFileTree::new(current_dir.clone());
        let initial_font_size = initial_config.appearance.gui.font_size.clamp(8.0, 48.0);
        let initial_line_height = (initial_font_size
            * initial_config.appearance.gui.line_height_multiplier)
            .round()
            .max(12.0);

        Self {
            core,
            sidebar_open: true,
            sidebar_tab: SidebarTab::Files,
            sidebar_width: 220.0,
            minimap_open: initial_config.appearance.gui.show_minimap,
            minimap_width: initial_config.appearance.gui.minimap_width,
            current_dir,
            cached_files,
            ime_enabled: false,
            ime_preedit: String::new(),
            last_cursor_rect: None,
            font_size: initial_font_size,
            line_height: initial_line_height,
            particles: ParticleManager::new(),
            last_active_text_origin: Pos2::new(56.0, 56.0),
            last_char_width: 9.0,
            minimap_cache: Vec::new(),
            minimap_cache_key: (usize::MAX, usize::MAX),
            minimap_cache_revision: u64::MAX,
            last_editor_rect: None,
            last_minimap_rect: None,
            last_scrollbar_rect: None,
            last_h_scrollbar_rect: None,
            manual_hscroll_anchor: None,
            overview_search_lines: Vec::new(),
            overview_search_key: (u64::MAX, String::new(), false),
            syntax_cache: HashMap::new(),
            window_state: crate::window_state::WindowState::default(),
            active_theme,
            settings_dialog: SettingsDialogState::new(&initial_config),
            save_as_dialog: modals::SaveAsDialogState::default(),
            async_tree,
            visualize_graph: None,
            mouse_drag_window: None,
            last_preview_scroll: None,
            last_help_scroll: None,
            egui_wants_keyboard: false,
            inputs_processed_this_frame: false,
            last_vi_mode: vivivi_vi::ViMode::Normal,
            saved_ime_open: false,
            pending_ime_restore_frames: 0,
            last_hex_cursor_row: None,
            needs_theme_reapply: false,
            last_cmdline_cursor_rect: None,
            menu_bar: panels::MenuBarState::default(),
            mermaid_cache: crate::mermaid::MermaidCache::new(),
            image_viewer: crate::image_viewer::ImageViewerState::new(),
            last_window_focused: true,
            grep_query: String::new(),
            grep_dir: initial_grep_dir,
            grep_ignore_case: true,
            grep_active_ignore_case: true,
            grep_ext_filter: "md,txt".to_string(),
            grep_exclude_filter: initial_config.tools.grep_exclude_patterns.join(", "),
            grep_results: Vec::new(),
            grep_error: None,
            grep_has_searched: false,
            grep_truncated: false,
            grep_in_progress: false,
            grep_cancel: None,
            grep_rx: None,
            grep_active_dir: initial_grep_active_dir,
            grep_focus_input: false,
            zen_mode: false,
            zen_max_width: f32::INFINITY,
            pomodoro: panels::PomodoroTimerState::default(),
            ambient_audio: crate::ambient_audio::AmbientAudioController::default(),
            diff_viewer: modals::DiffViewerState::default(),
            git_panel: panels::GitPanelState::default(),
            last_external_check_at: std::time::Instant::now(),
        }
    }

    /// `eframe::run_native` の初期化コールバックから [`ViviviGuiApp`] を生成します。
    pub fn new(core: App, _cc: &eframe::CreationContext<'_>) -> Self {
        let mut app = Self::from_core(core);
        if app.core.config.appearance.gui.show_tips_on_startup {
            app.core.open_tips_dialog();
        }
        app
    }

    /// 現在の UI 表示言語が日本語かどうかを返します。
    #[inline]
    pub fn is_ja(&self) -> bool {
        self.core.is_ja()
    }

    /// 現在の UI 表示言語に応じた文字列を返します。
    #[inline]
    pub fn tr<'a>(&self, ja: &'a str, en: &'a str) -> &'a str {
        vivivi_app::tr(self.is_ja(), ja, en)
    }

    /// 設定ダイアログ内の言語選択（保存前ドラフト）が日本語かどうかを返します。
    #[inline]
    pub(crate) fn settings_is_ja(&self) -> bool {
        vivivi_app::is_japanese_lang(&self.settings_dialog.draft_config.general.menu_language)
    }

    /// サイドバーのファイルツリーを手動または明示的に再走査します（展開状態維持・サイレント更新）。
    pub fn refresh_sidebar_files(&mut self) {
        self.async_tree.refresh(true);
        #[cfg(not(test))]
        self.core
            .request_git_refresh(Some(self.current_dir.clone()));
    }

    /// サイドバーのファイルツリーが参照するディレクトリを変更し、エントリ一覧を再読み込みします。
    pub fn navigate_sidebar_dir(&mut self, target_dir: PathBuf) {
        #[cfg(not(test))]
        if target_dir != self.current_dir && target_dir.is_dir() {
            self.save_workspace_session();
        }
        self.navigate_sidebar_dir_inner(target_dir);
    }

    /// セッション保存を伴わずにサイドバーの参照ディレクトリを切り替えます（セッション復元・テスト用）。
    pub(crate) fn navigate_sidebar_dir_inner(&mut self, target_dir: PathBuf) {
        if !target_dir.is_dir() {
            return;
        }
        if let Err(e) = std::fs::read_dir(&target_dir) {
            let is_ja = self.is_ja();
            let msg = match e.kind() {
                std::io::ErrorKind::PermissionDenied => {
                    if async_tree::is_junction_or_symlink(&target_dir) {
                        if is_ja {
                            format!(
                                "保護されたシステムジャンクションのため開けません: {}",
                                target_dir.display()
                            )
                        } else {
                            format!(
                                "Cannot open protected system junction: {}",
                                target_dir.display()
                            )
                        }
                    } else if is_ja {
                        format!("アクセス権限がありません: {}", target_dir.display())
                    } else {
                        format!("Permission denied: {}", target_dir.display())
                    }
                }
                _ => {
                    if is_ja {
                        format!("フォルダを開けません: {} ({e})", target_dir.display())
                    } else {
                        format!("Cannot open folder: {} ({e})", target_dir.display())
                    }
                }
            };
            self.core.status_message = Some(msg);
            return;
        }
        let prev_dir = self.current_dir.clone();
        if self.grep_dir.trim().is_empty()
            || std::path::Path::new(self.grep_dir.trim()) == prev_dir.as_path()
        {
            self.grep_dir = target_dir.to_string_lossy().into_owned();
        }
        self.cached_files = Self::read_directory_entries(&target_dir);
        self.async_tree.navigate_to(target_dir.clone());
        self.current_dir = target_dir.clone();
        #[cfg(not(test))]
        self.core.request_git_refresh(Some(target_dir));
    }

    /// アクティブファイルの外部変更を検知し、必要に応じてキャッシュ無効化と再描画要求を行います。
    fn poll_external_file_change(&mut self, ctx: &egui::Context) {
        self.last_external_check_at = std::time::Instant::now();
        match self.core.check_external_file_change() {
            vivivi_app::tui::app::ExternalChangeOutcome::AutoReloaded => {
                self.syntax_cache.clear();
                self.git_panel.invalidate();
                ctx.request_repaint();
            }
            vivivi_app::tui::app::ExternalChangeOutcome::PendingConfirm
            | vivivi_app::tui::app::ExternalChangeOutcome::DeletedOnDisk => {
                ctx.request_repaint();
            }
            vivivi_app::tui::app::ExternalChangeOutcome::Unchanged => {}
        }
    }

    /// サイドバーを開き、Grep 検索タブへ切り替えて入力欄へフォーカスを移します。
    pub fn open_grep_search(&mut self) {
        self.sidebar_open = true;
        self.sidebar_tab = SidebarTab::Search;
        if self.grep_dir.trim().is_empty() {
            self.grep_dir = self.current_dir.to_string_lossy().into_owned();
        }
        self.grep_focus_input = true;
    }

    /// 進行中の Grep 検索を中止します。
    pub fn cancel_grep_search(&mut self) {
        if let Some(cancel) = self.grep_cancel.take() {
            cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        self.grep_rx = None;
        self.grep_in_progress = false;
        self.core.status_message = Some(
            self.tr("Grep 検索を中止しました", "Grep search cancelled")
                .to_string(),
        );
    }

    /// バックグラウンド実行中の Grep 検索結果をポーリングし、完了していれば UI 状態へ反映します。
    pub fn poll_grep_search(&mut self) -> bool {
        let Some(ref rx) = self.grep_rx else {
            return false;
        };
        match rx.try_recv() {
            Ok(result) => {
                self.grep_rx = None;
                self.grep_cancel = None;
                self.grep_in_progress = false;
                match result {
                    Ok(run_result) => {
                        if run_result.cancelled {
                            self.core.status_message = Some(
                                self.tr("Grep 検索を中止しました", "Grep search cancelled")
                                    .to_string(),
                            );
                            return true;
                        }
                        let count = run_result.session.matches.len();
                        self.grep_results = run_result.session.matches.clone();
                        self.grep_truncated = run_result.truncated;
                        self.core.vi.grep_session = Some(run_result.session);
                        self.grep_error = None;
                        if run_result.truncated {
                            self.core.status_message = Some(if self.is_ja() {
                                format!(
                                    "Grep 完了 ({count} 件・上限打ち切り): {}",
                                    self.grep_active_dir.display()
                                )
                            } else {
                                format!(
                                    "Grep done ({count} matches, truncated): {}",
                                    self.grep_active_dir.display()
                                )
                            });
                        } else {
                            self.core.status_message = Some(if self.is_ja() {
                                format!(
                                    "Grep 完了 ({count} 件): {}",
                                    self.grep_active_dir.display()
                                )
                            } else {
                                format!(
                                    "Grep done ({count} matches): {}",
                                    self.grep_active_dir.display()
                                )
                            });
                        }
                    }
                    Err(err) => {
                        self.grep_error = Some(err.clone());
                        self.grep_results.clear();
                        self.grep_truncated = false;
                        self.core.status_message = Some(if self.is_ja() {
                            format!("Grep エラー: {err}")
                        } else {
                            format!("Grep error: {err}")
                        });
                    }
                }
                true
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => false,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.grep_rx = None;
                self.grep_cancel = None;
                self.grep_in_progress = false;
                self.grep_error = Some(
                    self.tr(
                        "Grep 検索スレッドが予期せず終了しました",
                        "Grep search thread stopped unexpectedly",
                    )
                    .to_string(),
                );
                true
            }
        }
    }

    /// 現在の入力条件で Grep 検索をバックグラウンドスレッドにて開始します。
    pub fn run_grep_search(&mut self) {
        if let Some(prev_cancel) = self.grep_cancel.take() {
            prev_cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        self.grep_rx = None;

        let query = self.grep_query.trim().to_string();
        if query.is_empty() {
            self.grep_error = Some(
                self.tr(
                    "検索パターンを入力してください",
                    "Please enter a search pattern",
                )
                .to_string(),
            );
            self.grep_results.clear();
            self.grep_has_searched = false;
            self.grep_truncated = false;
            self.grep_in_progress = false;
            return;
        }

        let search_dir = if self.grep_dir.trim().is_empty() {
            self.current_dir.clone()
        } else {
            PathBuf::from(self.grep_dir.trim())
        };
        let exts: Vec<String> = self
            .grep_ext_filter
            .split(',')
            .map(|s| s.trim().trim_start_matches('.').to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let exclude_patterns: Vec<String> = self
            .grep_exclude_filter
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let ignore_case = self.grep_ignore_case;

        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let thread_cancel = std::sync::Arc::clone(&cancel);
        let thread_dir = search_dir.clone();
        let (tx, rx) = std::sync::mpsc::channel();

        self.grep_has_searched = true;
        self.grep_error = None;
        self.grep_truncated = false;
        self.grep_results.clear();
        self.grep_active_dir = search_dir.clone();
        self.grep_active_ignore_case = ignore_case;
        self.grep_cancel = Some(cancel);
        self.grep_rx = Some(rx);
        self.grep_in_progress = true;
        self.core.status_message = Some(format!("Grep 検索中...: {}", search_dir.display()));

        std::thread::spawn(move || {
            let ext_refs: Vec<&str> = exts.iter().map(|s| s.as_str()).collect();
            let options = vivivi_modes::GrepOptions {
                exclude_patterns,
                ..vivivi_modes::GrepOptions::default()
            };
            let result = vivivi_modes::execute_grep_cancellable(
                &thread_dir,
                &query,
                ignore_case,
                &ext_refs,
                &options,
                Some(&thread_cancel),
            );
            let _ = tx.send(result);
        });
    }

    /// Grep 検索結果から対象ファイルを開き、該当行・列へジャンプします。
    pub fn open_grep_match(&mut self, matched: &vivivi_modes::GrepMatch) {
        let need_open = self
            .core
            .file_path
            .as_ref()
            .is_none_or(|p| *p != matched.file_path);
        if need_open {
            if self.core.buffer.is_modified() {
                self.core.new_tab(Some(matched.file_path.clone()));
            } else if let Err(e) = self.core.open_file(matched.file_path.clone()) {
                self.core.status_message = Some(format!("ファイル読込エラー: {e}"));
                return;
            }
        }

        self.core.show_preview = false;
        self.core.cursor.pos.line = matched.lineno.saturating_sub(1);
        self.core.cursor.pos.col = matched.col.saturating_sub(1);
        self.core.clamp_cursor();
        self.core.scroll.0 = self.core.cursor.pos.line.saturating_sub(5);
        if let Some(win) = self.core.windows.get_mut(self.core.active_window) {
            win.cursor = self.core.cursor.clone();
            win.scroll = self.core.scroll;
        }
        // エディタ本文の hlsearch / n / N 移動へ検索パターンを連携
        let pattern = self
            .core
            .vi
            .grep_session
            .as_ref()
            .map(|s| s.pattern.clone())
            .filter(|p| !p.is_empty())
            .unwrap_or_else(|| self.grep_query.trim().to_string());
        if !pattern.is_empty() {
            let hl_pattern = if self.grep_active_ignore_case && !pattern.starts_with("(?i)") {
                format!("(?i){pattern}")
            } else {
                pattern
            };
            self.core.migemo_last_regex = None;
            self.core.vi.set_last_search_pattern(hl_pattern);
            self.core.is_search_highlight_visible = true;
        }
        self.core.status_message = Some(format!(
            "{}:{} | {}",
            matched.file_path.display(),
            matched.lineno,
            matched.line_text.trim()
        ));
    }

    /// テーマ名比較用に英数字のみの小文字キーへ正規化します。
    pub(crate) fn theme_name_matches(a: &str, b: &str) -> bool {
        let norm = |s: &str| s.to_lowercase().replace(['-', '_', ' '], "");
        norm(a) == norm(b)
    }

    /// 現在のアクティブテーマから導出した描画パレットを取得します。
    pub fn palette(&self) -> crate::theme::GuiPalette {
        crate::theme::GuiPalette::from_theme(&self.active_theme)
    }

    /// 現在のモードに応じたステータスバッジの背景色と文字色を取得します。
    pub(crate) fn mode_badge_color(&self, mode: ViMode) -> (Color32, Color32) {
        let bg_theme = match mode {
            ViMode::Normal => self.active_theme.modes.normal,
            ViMode::Insert => self.active_theme.modes.insert,
            ViMode::Visual | ViMode::VisualLine | ViMode::VisualBlock => {
                self.active_theme.modes.visual
            }
            ViMode::CommandLine => self.active_theme.modes.command,
            ViMode::Replace => self.active_theme.modes.replace,
        };
        let bg = crate::theme::to_color32(bg_theme);
        let luminance = 0.299 * bg.r() as f32 + 0.587 * bg.g() as f32 + 0.114 * bg.b() as f32;
        let fg = if luminance > 128.0 {
            Color32::from_rgb(16, 16, 20)
        } else {
            Color32::WHITE
        };
        (bg, fg)
    }

    /// 現在適用中のテーマに応じた構文トークン色を返します。
    pub(crate) fn syntax_token_color(&self, token_type: TokenType) -> Color32 {
        let tc = match token_type {
            TokenType::Keyword => self.active_theme.syntax.keyword,
            TokenType::Type => self.active_theme.syntax.type_name,
            TokenType::StringLiteral => self.active_theme.syntax.string,
            TokenType::Number => self.active_theme.syntax.number,
            TokenType::Comment => self.active_theme.syntax.comment,
            TokenType::Punctuation => self.active_theme.syntax.operator,
            TokenType::Text => self.active_theme.ui.fg_text,
        };
        crate::theme::to_color32(tc)
    }

    /// Ex コマンド等（`:tree`, `:explore`, `:outline`, `F8`）によるサイドバー開閉要求を GUI 状態へ同期します。
    pub fn sync_sidebar_requests(&mut self) {
        if self.core.toggle_tree_request {
            if !self.sidebar_open || self.sidebar_tab != SidebarTab::Files {
                self.sidebar_open = true;
                self.sidebar_tab = SidebarTab::Files;
            } else {
                self.sidebar_open = false;
            }
            self.core.toggle_tree_request = false;
        }

        if self.core.toggle_outline_request {
            if !self.sidebar_open || self.sidebar_tab != SidebarTab::Outline {
                self.sidebar_open = true;
                self.sidebar_tab = SidebarTab::Outline;
                self.core.show_outline = true;
                self.core.sync_outline_if_dirty();
                self.core.outline_focus = true;
            } else {
                self.sidebar_open = false;
                self.core.show_outline = false;
                self.core.outline_focus = false;
            }
            self.core.toggle_outline_request = false;
        }

        // サイドバーのアウトライン表示状態と同期（閉じているときのみフォーカスを確実に解除）
        self.core.show_outline = self.sidebar_open && self.sidebar_tab == SidebarTab::Outline;
        if !self.core.show_outline {
            self.core.outline_focus = false;
        }
    }
}

impl eframe::App for ViviviGuiApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let ctx = &ctx;
        // テーマや外観設定（Exコマンドや外部設定ファイル読込等）の動的同期
        if !Self::theme_name_matches(
            &self.core.config.appearance.theme,
            &self.active_theme.meta.name,
        ) {
            self.active_theme =
                vivivi_app::theme::Theme::load_by_name(&self.core.config.appearance.theme);
            crate::theme::apply_theme(ctx, &self.active_theme);
            self.syntax_cache.clear();
            self.needs_theme_reapply = false;
        } else if self.needs_theme_reapply {
            crate::theme::apply_theme(ctx, &self.active_theme);
            self.needs_theme_reapply = false;
        }
        if self.minimap_open != self.core.config.appearance.gui.show_minimap {
            self.minimap_open = self.core.config.appearance.gui.show_minimap;
        }
        self.minimap_width = self.core.config.appearance.gui.minimap_width;
        let target_font_size = self.core.config.appearance.gui.font_size.clamp(8.0, 48.0);
        let target_line_height = (target_font_size
            * self.core.config.appearance.gui.line_height_multiplier)
            .round()
            .max(12.0);
        self.font_size = target_font_size;
        self.line_height = target_line_height;
        if self.particles.enabled != self.core.config.appearance.gui.enable_gravity_drop {
            self.particles.enabled = self.core.config.appearance.gui.enable_gravity_drop;
        }

        // ウィンドウフォーカス復帰時に裏でのファイル追加・削除を自動反映（クールダウン 1.5 秒）
        let is_window_focused = ctx.input(|i| i.focused);
        let focus_regained = !self.last_window_focused && is_window_focused;
        if focus_regained
            && self
                .async_tree
                .refresh_if_stale(std::time::Duration::from_millis(1500))
        {
            #[cfg(not(test))]
            self.core
                .request_git_refresh(Some(self.current_dir.clone()));
        }
        if focus_regained
            || (is_window_focused
                && self.last_external_check_at.elapsed() >= std::time::Duration::from_secs(2))
        {
            self.poll_external_file_change(ctx);
        }
        self.last_window_focused = is_window_focused;

        // アプリ内の保存・別名保存・外部コマンド実行直後のファイル一覧自動更新
        if self.core.take_file_tree_refresh_request() {
            self.async_tree.refresh(true);
        }

        // 非同期ツリーの完了・タイムアウト監視と再描画要求
        if self.async_tree.poll() {
            ctx.request_repaint();
        } else if self.async_tree.is_counting_files() {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }
        if let Some(err) = self.async_tree.take_last_child_error() {
            self.core.status_message = Some(err);
        }

        // バックグラウンド Grep 検索の完了ポーリングと実行中再描画要求
        if self.poll_grep_search() {
            ctx.request_repaint();
        } else if self.grep_in_progress {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }

        // LSP バックグラウンドメッセージのポーリングと定期再描画スケジュール
        self.core.poll_lsp();
        if self.core.lsp_manager.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(150));
        }

        // Exコマンド (:tree, :explore, :outline, F8) によるサイドバー連動
        self.sync_sidebar_requests();

        // Exコマンド (:visualize, :graph) によるプロジェクト可視化グラフの同期
        if self.core.show_visualize_graph && self.visualize_graph.is_none() {
            self.visualize_graph = Some(crate::visualize::ForceGraph::build_from_dir(
                &self.current_dir,
            ));
        } else if !self.core.show_visualize_graph && self.visualize_graph.is_some() {
            self.visualize_graph = None;
        }

        // 0. ウィンドウ位置・サイズ・最大化状態の追跡
        // ※ 位置は outer_rect.min、サイズは with_inner_size と整合する inner_rect を保存して再起動膨張を防ぐ
        let (outer_rect, inner_rect, is_maximized) = ctx.input(|i| {
            let info = i.viewport();
            (
                info.outer_rect,
                info.inner_rect,
                info.maximized.unwrap_or(false),
            )
        });

        if is_maximized {
            self.window_state.is_maximized = true;
        } else {
            self.window_state.is_maximized = false;
            if let Some(pos_rect) = outer_rect.or(inner_rect)
                && pos_rect.min.x.is_finite()
                && pos_rect.min.y.is_finite()
            {
                self.window_state.x = pos_rect.min.x;
                self.window_state.y = pos_rect.min.y;
            }
            if let Some(size_rect) = inner_rect.or(outer_rect)
                && size_rect.width() >= crate::window_state::MIN_WINDOW_WIDTH
                && size_rect.height() >= crate::window_state::MIN_WINDOW_HEIGHT
            {
                self.window_state.width = size_rect.width();
                self.window_state.height = size_rect.height();
            }
        }
        // テキスト入力系モーダル・サイドバー検索タブが開いていない通常編集時は、
        // egui ウィジェット（ボタン等）のフォーカスを解放し、矢印キーや Tab キーが奪われるのを防止する
        let is_sidebar_search = self.sidebar_open && self.sidebar_tab == SidebarTab::Search;
        if !self.settings_dialog.is_open
            && !self.core.show_cmd_exec_dialog
            && !self.core.show_preview
            && !is_sidebar_search
            && let Some(focused_id) = ctx.memory(|m| m.focused())
        {
            ctx.memory_mut(|m| m.surrender_focus(focused_id));
        }

        // 0.5 入力イベント（キー・テキスト・IME・D&D）の先行ディスパッチ
        // トップ/ボトム/サイドパネル描画より先に処理することで、コマンドラインやステータス表示の1フレーム遅延を防ぐ
        self.inputs_processed_this_frame = false;
        self.process_frame_inputs(ctx);
        if self.core.show_preferences_dialog {
            self.settings_dialog.open(&self.core.config);
            self.core.show_preferences_dialog = false;
        }
        // 入力直後のサイドバー・テーマ・グラフ変更を同一フレーム内に即時同期して 1 フレーム遅延を防止
        self.sync_sidebar_requests();
        if self.core.show_visualize_graph && self.visualize_graph.is_none() {
            self.visualize_graph = Some(crate::visualize::ForceGraph::build_from_dir(
                &self.current_dir,
            ));
        } else if !self.core.show_visualize_graph && self.visualize_graph.is_some() {
            self.visualize_graph = None;
        }
        if self.needs_theme_reapply {
            crate::theme::apply_theme(ctx, &self.active_theme);
            self.needs_theme_reapply = false;
        }

        // バックグラウンドの自動アップデート状態変化を同期（進行中は定期的に再描画を要求）
        if self.core.poll_update_status() {
            ctx.request_repaint();
        }
        // バックグラウンドの Git 状態変化およびバッファ編集に伴う Git Diff を同期
        if self.core.poll_git() {
            self.git_panel.invalidate();
            ctx.request_repaint();
        } else if self.core.is_git_refresh_pending() {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }
        self.core.sync_git_diff_if_dirty();
        if matches!(
            self.core.update_status(),
            moult_update::UpdateStatus::Checking | moult_update::UpdateStatus::Downloading { .. }
        ) {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }

        if let Some(finished_phase) = self.pomodoro.tick() {
            self.core.status_message = Some(match finished_phase {
                panels::PomodoroPhase::Work => {
                    "🍅 ポモドーロ作業完了！休憩フェーズに入りました".to_string()
                }
                panels::PomodoroPhase::Break => {
                    "🍅 休憩終了！次の集中作業フェーズに入りました".to_string()
                }
            });
        }
        if self.pomodoro.running {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }

        if self.zen_mode {
            let pal = self.palette();
            self.render_zen_margins(ui, &pal);
        } else {
            // 1. トップパネル（メニューバー ＆ マルチタブバー）
            self.render_top_panel(ui);
            self.render_external_change_banner(ui);

            // 2. ボトムパネル（ステータスバー ＆ コマンドライン行）
            self.render_bottom_panel(ui);

            // 3. サイドパネル（ファイルツリー / アウトライン）
            self.render_sidebar(ui);
        }

        // 4. セントラルパネル（Painter描画、カーソル＆IME座標通知、ミニマップ）
        self.render_central_panel(ui);

        if self.zen_mode {
            let pal = self.palette();
            self.render_zen_overlay(ctx, &pal);
        }

        // 5. モーダルウィンドウ（ヘルプ、印刷プレビュー、履歴、ファイラー等）
        self.render_modals(ctx);

        // 5.5 設定モーダルダイアログ (:preferences / Ctrl+,)
        if self.core.show_preferences_dialog {
            self.settings_dialog.open(&self.core.config);
            self.core.show_preferences_dialog = false;
        }
        self.render_settings_dialog(ctx);

        // 6. OS ウィンドウの「×」閉じる要求の検知と未保存データ保護
        if ctx.input(|i| i.viewport().close_requested()) {
            let is_any_modified = self.core.buffer.is_modified()
                || self.core.tabs.iter().any(|t| t.buffer.is_modified());
            if is_any_modified && !self.core.should_quit {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.core.status_message = Some(
                    "E37: 未保存の変更があります (:w で保存、または :q! で強制終了)".to_string(),
                );
            } else {
                let _ = self.window_state.save();
                #[cfg(not(test))]
                self.save_workspace_session();
                self.core.remove_swap_file();
                self.core.should_quit = true;
            }
        }

        // 7. :q 等で終了フラグが立った場合は OS ウィンドウを閉じる
        if self.core.should_quit {
            let _ = self.window_state.save();
            #[cfg(not(test))]
            self.save_workspace_session();
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vivivi_core::{CharEncoding, NewlineType};

    #[test]
    fn test_internal_mode_badge_and_syntax_colors() {
        let mut core = App::new("", None, CharEncoding::Utf8, NewlineType::Lf);
        vivivi_app::tui::event::ex::execute_ex_command(&mut core, "colorscheme tokyo-night");
        let gui = ViviviGuiApp::from_core(core);

        assert_eq!(gui.mode_badge_color(ViMode::Normal).0, colors::ACCENT_BLUE);
        assert_eq!(gui.mode_badge_color(ViMode::Insert).0, colors::ACCENT_GREEN);
        assert_eq!(
            gui.mode_badge_color(ViMode::Visual).0,
            colors::ACCENT_PURPLE
        );
        assert_eq!(
            gui.mode_badge_color(ViMode::CommandLine).0,
            colors::ACCENT_YELLOW
        );
        assert_eq!(gui.mode_badge_color(ViMode::Replace).0, colors::ACCENT_RED);

        assert_eq!(
            gui.syntax_token_color(TokenType::Keyword),
            colors::ACCENT_PURPLE
        );
        assert_eq!(
            gui.syntax_token_color(TokenType::StringLiteral),
            colors::ACCENT_GREEN
        );
    }

    #[test]
    fn test_pomodoro_timer_state_and_diff_viewer() {
        let mut timer = panels::PomodoroTimerState::default();
        assert_eq!(timer.phase, panels::PomodoroPhase::Work);
        assert_eq!(timer.formatted_time(), "25:00");
        assert!(!timer.running);

        timer.toggle();
        assert!(timer.running);
        assert_eq!(timer.advance(60.0), None);
        assert_eq!(timer.formatted_time(), "24:00");

        // 残り24分を進めると作業完了→休憩へ自動遷移
        assert_eq!(
            timer.advance(24.0 * 60.0),
            Some(panels::PomodoroPhase::Work)
        );
        assert_eq!(timer.phase, panels::PomodoroPhase::Break);
        assert_eq!(timer.completed_cycles, 1);
        assert_eq!(timer.formatted_time(), "05:00");

        timer.reset();
        assert!(!timer.running);
        assert_eq!(timer.phase, panels::PomodoroPhase::Work);
        assert_eq!(timer.formatted_time(), "25:00");

        // 文書比較状態のリコンピュート検証
        let mut diff = modals::DiffViewerState {
            left_text: "alpha\nbeta\n".to_string(),
            right_text: "alpha\ngamma\ndelta\n".to_string(),
            ..Default::default()
        };
        diff.recompute();
        assert_eq!(diff.deleted_count, 1);
        assert_eq!(diff.added_count, 2);
        assert!(!diff.rows.is_empty());
    }
}
