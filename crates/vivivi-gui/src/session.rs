//! ワークスペース／セッションの永続化および復元モジュール。
//!
//! プロジェクト（ワークスペース）単位で、開いているタブ・分割レイアウト・カーソル／スクロール位置・
//! サイドバー開閉状態・ファイルツリー展開状態を JSON へ保存し、次回起動時に安全ガード付きで復元します。

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use vivivi_app::{EditorWindow, SplitAxis, WindowTreeNode};
use vivivi_core::CursorPosition;

use crate::ViviviGuiApp;

/// セッション保存フォーマットの現在バージョン。
pub const SESSION_SCHEMA_VERSION: u32 = 1;

/// 保存用の分割軸種別。
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SavedSplitAxis {
    /// 上下分割
    Horizontal,
    /// 左右分割
    Vertical,
}

impl From<SplitAxis> for SavedSplitAxis {
    fn from(axis: SplitAxis) -> Self {
        match axis {
            SplitAxis::Horizontal => Self::Horizontal,
            SplitAxis::Vertical => Self::Vertical,
        }
    }
}

impl From<SavedSplitAxis> for SplitAxis {
    fn from(axis: SavedSplitAxis) -> Self {
        match axis {
            SavedSplitAxis::Horizontal => Self::Horizontal,
            SavedSplitAxis::Vertical => Self::Vertical,
        }
    }
}

/// 保存用の個別ウィンドウ状態（カーソル・スクロール位置）。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SavedWindowLayout {
    /// カーソル行（0-based）
    pub cursor_line: usize,
    /// カーソル列（0-based）
    pub cursor_col: usize,
    /// スクロール開始行（0-based）
    pub scroll_line: usize,
    /// スクロール開始列（0-based）
    pub scroll_col: usize,
}

/// 保存用の階層的ウィンドウ分割ツリーノード。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum SavedWindowTree {
    /// 個別ウィンドウ葉ノード
    Leaf {
        /// `windows` 配列内のインデックス
        index: usize,
    },
    /// 分割コンテナノード
    Split {
        /// 分割軸
        axis: SavedSplitAxis,
        /// 子ノード列
        children: Vec<SavedWindowTree>,
    },
}

impl SavedWindowTree {
    /// [`WindowTreeNode`] から保存用ツリーへ変換します。
    pub fn from_node(node: &WindowTreeNode) -> Self {
        match node {
            WindowTreeNode::Leaf(idx) => Self::Leaf { index: *idx },
            WindowTreeNode::Split { axis, children } => Self::Split {
                axis: (*axis).into(),
                children: children.iter().map(Self::from_node).collect(),
            },
        }
    }

    /// 保存用ツリーを [`WindowTreeNode`] へ復元します。
    /// すべての葉インデックスが `0..window_count` に収まる場合のみ `Some` を返します。
    pub fn to_node(&self, window_count: usize) -> Option<WindowTreeNode> {
        match self {
            Self::Leaf { index } => (*index < window_count).then_some(WindowTreeNode::Leaf(*index)),
            Self::Split { axis, children } => {
                if children.is_empty() {
                    return None;
                }
                let mut restored = Vec::with_capacity(children.len());
                for ch in children {
                    restored.push(ch.to_node(window_count)?);
                }
                Some(WindowTreeNode::Split {
                    axis: (*axis).into(),
                    children: restored,
                })
            }
        }
    }
}

/// 保存用の 1 タブ分のセッション状態。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SavedTabState {
    /// タブで開いていたファイルの絶対／正規化パス
    pub file_path: PathBuf,
    /// アクティブウィンドウのカーソル行（0-based）
    pub cursor_line: usize,
    /// アクティブウィンドウのカーソル列（0-based）
    pub cursor_col: usize,
    /// アクティブウィンドウのスクロール開始行（0-based）
    pub scroll_line: usize,
    /// アクティブウィンドウのスクロール開始列（0-based）
    pub scroll_col: usize,
    /// アクティブウィンドウインデックス
    #[serde(default)]
    pub active_window: usize,
    /// 分割ウィンドウ一覧
    #[serde(default)]
    pub windows: Vec<SavedWindowLayout>,
    /// 分割レイアウトツリー
    #[serde(default)]
    pub window_tree: Option<SavedWindowTree>,
}

/// ワークスペース単位のセッション永続化データ。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorkspaceSession {
    /// スキーマバージョン
    #[serde(default = "default_version")]
    pub version: u32,
    /// 対象ワークスペース（ルートフォルダ）パス
    pub workspace_dir: PathBuf,
    /// 保存されたタブ一覧
    #[serde(default)]
    pub tabs: Vec<SavedTabState>,
    /// アクティブタブのインデックス（`tabs` 内 0-based）
    #[serde(default)]
    pub active_tab: usize,
    /// サイドバーの開閉状態
    #[serde(default = "default_true")]
    pub sidebar_open: bool,
    /// サイドバーの幅 (px)
    #[serde(default = "default_sidebar_width")]
    pub sidebar_width: f32,
    /// 展開中フォルダパス一覧
    #[serde(default)]
    pub expanded_dirs: Vec<PathBuf>,
}

fn default_version() -> u32 {
    SESSION_SCHEMA_VERSION
}

fn default_true() -> bool {
    true
}

fn default_sidebar_width() -> f32 {
    220.0
}

/// 直近に開いていたワークスペースを記録する軽量 JSON。
#[derive(Debug, Clone, Serialize, Deserialize)]
struct LastWorkspaceRecord {
    workspace_dir: PathBuf,
}

/// ワークスペースパス文字列から決定論的な 64bit FNV-1a ハッシュ（16桁16進）を生成します。
fn stable_path_hash(path: &Path) -> String {
    let normalized = path
        .canonicalize()
        .unwrap_or_else(|_| path.to_path_buf())
        .to_string_lossy()
        .replace('\\', "/")
        .to_ascii_lowercase();
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in normalized.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

/// キャッシュ用ベースディレクトリ（`%USERPROFILE%\.vivivi\cache` 等）を返します。
fn cache_base_dir() -> PathBuf {
    crate::window_state::WindowState::default_cache_path()
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from(".vivivi").join("cache"))
}

/// セッション保存ディレクトリ（`cache/sessions`）を返します。
pub fn sessions_dir() -> PathBuf {
    cache_base_dir().join("sessions")
}

/// 指定ワークスペース用のセッション JSON パスを返します。
pub fn session_path_for(workspace_dir: &Path) -> PathBuf {
    sessions_dir().join(format!("{}.json", stable_path_hash(workspace_dir)))
}

/// 直近ワークスペース記録ファイルのパスを返します。
pub fn last_workspace_path() -> PathBuf {
    cache_base_dir().join("last_workspace.json")
}

/// 直近に開いていたワークスペースパスを保存します。
pub fn save_last_workspace(workspace_dir: &Path) -> Result<(), anyhow::Error> {
    let path = last_workspace_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let rec = LastWorkspaceRecord {
        workspace_dir: workspace_dir.to_path_buf(),
    };
    std::fs::write(path, serde_json::to_string_pretty(&rec)?)?;
    Ok(())
}

/// 直近に開いていたワークスペースパスを読み込みます。
pub fn load_last_workspace() -> Option<PathBuf> {
    let content = std::fs::read_to_string(last_workspace_path()).ok()?;
    let rec: LastWorkspaceRecord = serde_json::from_str(&content).ok()?;
    Some(rec.workspace_dir)
}

impl WorkspaceSession {
    /// 指定されたパスへセッションを JSON 保存します。
    pub fn save_to_path(&self, path: &Path) -> Result<(), anyhow::Error> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(path, json)?;
        Ok(())
    }

    /// 指定されたパスからセッションを読み込みます。
    pub fn load_from_path(path: &Path) -> Option<Self> {
        let content = std::fs::read_to_string(path).ok()?;
        serde_json::from_str(&content).ok()
    }

    /// `self.workspace_dir` に対応する既定セッションファイルへ保存します。
    pub fn save_for_workspace(&self) -> Result<(), anyhow::Error> {
        self.save_to_path(&session_path_for(&self.workspace_dir))
    }

    /// 指定ワークスペースの既定セッションファイルを読み込みます。
    pub fn load_for_workspace(workspace_dir: &Path) -> Option<Self> {
        Self::load_from_path(&session_path_for(workspace_dir))
    }
}

/// バッファ範囲内に安全にクランプされたカーソル位置を返します。
fn clamp_cursor_to_buffer(
    buf: &vivivi_core::TextBuffer,
    line: usize,
    col: usize,
) -> CursorPosition {
    let max_line = buf.line_count().max(1).saturating_sub(1);
    let clamped_line = line.min(max_line);
    let max_col = buf
        .line_text(clamped_line)
        .map(|s| s.chars().count())
        .unwrap_or(0)
        .saturating_sub(1);
    CursorPosition::new(clamped_line, col.min(max_col))
}

impl ViviviGuiApp {
    /// 現在の GUI 状態から [`WorkspaceSession`] スナップショットを抽出します。
    pub fn capture_workspace_session(&mut self) -> WorkspaceSession {
        self.core.sync_active_tab_state();

        let mut tabs = Vec::new();
        let mut mapped_active_tab = 0usize;

        for (idx, tab) in self.core.tabs.iter().enumerate() {
            if tab.archive_context.is_some() || tab.virtual_title.is_some() {
                continue;
            }
            let Some(ref path) = tab.file_path else {
                continue;
            };
            if idx == self.core.active_tab {
                mapped_active_tab = tabs.len();
            }
            let windows: Vec<SavedWindowLayout> = tab
                .windows
                .iter()
                .map(|w| SavedWindowLayout {
                    cursor_line: w.cursor.pos.line,
                    cursor_col: w.cursor.pos.col,
                    scroll_line: w.scroll.0,
                    scroll_col: w.scroll.1,
                })
                .collect();
            let window_tree = Some(SavedWindowTree::from_node(&tab.window_tree));
            tabs.push(SavedTabState {
                file_path: path.clone(),
                cursor_line: tab.cursor.pos.line,
                cursor_col: tab.cursor.pos.col,
                scroll_line: tab.scroll.0,
                scroll_col: tab.scroll.1,
                active_window: tab.active_window,
                windows,
                window_tree,
            });
        }

        WorkspaceSession {
            version: SESSION_SCHEMA_VERSION,
            workspace_dir: self.current_dir.clone(),
            tabs,
            active_tab: mapped_active_tab,
            sidebar_open: self.sidebar_open,
            sidebar_width: self.sidebar_width,
            expanded_dirs: self.async_tree.expanded_dirs(),
        }
    }

    /// 保存済み [`WorkspaceSession`] を安全ガード付きで GUI 状態へ適用し、復元できたタブ数を返します。
    pub fn apply_workspace_session(&mut self, session: &WorkspaceSession) -> usize {
        if session.workspace_dir.is_dir() {
            self.navigate_sidebar_dir_inner(session.workspace_dir.clone());
        }
        self.sidebar_open = session.sidebar_open;
        self.sidebar_width = session.sidebar_width.clamp(160.0, 450.0);
        self.async_tree
            .set_initial_expanded_dirs(session.expanded_dirs.iter().cloned());

        let valid_tabs: Vec<&SavedTabState> = session
            .tabs
            .iter()
            .filter(|t| t.file_path.is_file())
            .collect();
        if valid_tabs.is_empty() {
            return 0;
        }

        let mut restored_count = 0usize;
        let mut target_active_idx = 0usize;

        for (saved_pos, saved) in session.tabs.iter().enumerate() {
            if !saved.file_path.is_file() {
                continue;
            }
            if saved_pos == session.active_tab {
                target_active_idx = restored_count;
            }

            if restored_count == 0 {
                if self.core.open_file(saved.file_path.clone()).is_err() {
                    continue;
                }
            } else {
                self.core.new_tab(Some(saved.file_path.clone()));
            }

            let max_line = self.core.buffer.line_count().max(1).saturating_sub(1);
            if !saved.windows.is_empty() {
                let mut restored_windows = Vec::with_capacity(saved.windows.len());
                for w in &saved.windows {
                    let mut ew = EditorWindow::new(0, 0);
                    ew.cursor.pos =
                        clamp_cursor_to_buffer(&self.core.buffer, w.cursor_line, w.cursor_col);
                    ew.scroll = (w.scroll_line.min(max_line), w.scroll_col);
                    restored_windows.push(ew);
                }
                let win_count = restored_windows.len();
                self.core.windows = restored_windows;
                self.core.active_window = saved.active_window.min(win_count.saturating_sub(1));
                self.core.window_tree = saved
                    .window_tree
                    .as_ref()
                    .and_then(|t| t.to_node(win_count))
                    .unwrap_or_else(|| WindowTreeNode::new(0));
            }

            self.core.cursor.pos =
                clamp_cursor_to_buffer(&self.core.buffer, saved.cursor_line, saved.cursor_col);
            self.core.cursor.anchor = None;
            self.core.scroll = (saved.scroll_line.min(max_line), saved.scroll_col);
            self.core.sync_active_tab_state();
            restored_count += 1;
        }

        if restored_count > 0 {
            let active_1based = target_active_idx.min(restored_count.saturating_sub(1)) + 1;
            self.core.switch_tab_1based(active_1based);
            self.syntax_cache.clear();
            self.git_panel.invalidate();
        }
        restored_count
    }

    /// 設定 `restore_session` が有効な場合に現在のワークスペースセッションを保存します。
    pub fn save_workspace_session(&mut self) {
        if !self.core.config.general.restore_session {
            return;
        }
        let session = self.capture_workspace_session();
        let _ = session.save_for_workspace();
        let _ = save_last_workspace(&self.current_dir);
    }

    /// 設定 `restore_session` が有効で保存済みセッションが存在する場合に復元します。
    pub fn restore_workspace_session_for(&mut self, workspace_dir: &Path) -> bool {
        if !self.core.config.general.restore_session {
            return false;
        }
        let Some(session) = WorkspaceSession::load_for_workspace(workspace_dir) else {
            return false;
        };
        self.apply_workspace_session(&session) > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vivivi_app::App;
    use vivivi_core::{CharEncoding, NewlineType};

    fn make_temp_workspace(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "vivivi_session_{}_{}_{}",
            label,
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        std::fs::create_dir_all(dir.join("sub")).expect("一時ワークスペース作成");
        dir
    }

    #[test]
    fn test_workspace_session_roundtrip_tabs_split_and_sidebar() {
        let dir = make_temp_workspace("roundtrip");
        let file_a = dir.join("a.txt");
        let file_b = dir.join("sub").join("b.txt");
        let session_file = dir.join("session.json");
        std::fs::write(&file_a, "line0\nline1\nline2\nline3\nline4\n").expect("a.txt作成");
        std::fs::write(&file_b, "b0\nb1\nb2\nb3\n").expect("b.txt作成");

        let core = App::new("", None, CharEncoding::Utf8, NewlineType::Lf);
        let mut gui = ViviviGuiApp::from_core(core);
        gui.navigate_sidebar_dir_inner(dir.clone());
        gui.sidebar_open = false;
        gui.sidebar_width = 285.0;
        gui.async_tree.set_initial_expanded_dirs([dir.join("sub")]);

        // タブ1: a.txt + 垂直分割
        gui.core.open_file(file_a.clone()).expect("a.txt開く");
        gui.core.cursor.pos = CursorPosition::new(2, 3);
        gui.core.scroll = (1, 0);
        gui.core.split_vertical();
        if let Some(w1) = gui.core.windows.get_mut(1) {
            w1.cursor.pos = CursorPosition::new(4, 2);
            w1.scroll = (2, 0);
        }
        gui.core.active_window = 1;

        // タブ2: b.txt をアクティブにする
        gui.core.new_tab(Some(file_b.clone()));
        gui.core.cursor.pos = CursorPosition::new(1, 1);
        gui.core.scroll = (1, 0);

        let captured = gui.capture_workspace_session();
        captured
            .save_to_path(&session_file)
            .expect("セッション保存");

        let loaded = WorkspaceSession::load_from_path(&session_file).expect("セッション読込");
        assert_eq!(loaded.tabs.len(), 2);
        assert_eq!(loaded.active_tab, 1);
        assert!(!loaded.sidebar_open);
        assert_eq!(loaded.sidebar_width, 285.0);
        assert!(loaded.expanded_dirs.contains(&dir.join("sub")));

        // 別の GUI インスタンスへ復元
        let fresh_core = App::new("", None, CharEncoding::Utf8, NewlineType::Lf);
        let mut restored = ViviviGuiApp::from_core(fresh_core);
        let count = restored.apply_workspace_session(&loaded);
        assert_eq!(count, 2);
        assert!(!restored.sidebar_open);
        assert_eq!(restored.sidebar_width, 285.0);
        assert_eq!(restored.core.active_tab, 1);
        assert_eq!(restored.core.file_path.as_deref(), Some(file_b.as_path()));
        assert_eq!(restored.core.cursor.pos, CursorPosition::new(1, 1));
        assert_eq!(restored.core.scroll, (1, 0));

        // タブ1 の分割レイアウトとカーソル位置確認
        restored.core.switch_tab_1based(1);
        assert_eq!(restored.core.file_path.as_deref(), Some(file_a.as_path()));
        assert_eq!(restored.core.windows.len(), 2);
        assert_eq!(restored.core.active_window, 1);
        assert_eq!(
            restored.core.windows[1].cursor.pos,
            CursorPosition::new(4, 2)
        );
        assert!(matches!(
            restored.core.window_tree,
            WindowTreeNode::Split {
                axis: SplitAxis::Vertical,
                ..
            }
        ));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_workspace_session_skips_missing_files_and_clamps_cursor() {
        let dir = make_temp_workspace("missing");
        let existing = dir.join("keep.txt");
        let missing = dir.join("gone.txt");
        std::fs::write(&existing, "ab\ncd\n").expect("keep.txt作成");

        let session = WorkspaceSession {
            version: SESSION_SCHEMA_VERSION,
            workspace_dir: dir.clone(),
            tabs: vec![
                SavedTabState {
                    file_path: missing,
                    cursor_line: 0,
                    cursor_col: 0,
                    scroll_line: 0,
                    scroll_col: 0,
                    active_window: 0,
                    windows: vec![],
                    window_tree: None,
                },
                SavedTabState {
                    file_path: existing.clone(),
                    cursor_line: 99,
                    cursor_col: 99,
                    scroll_line: 50,
                    scroll_col: 0,
                    active_window: 5,
                    windows: vec![SavedWindowLayout {
                        cursor_line: 99,
                        cursor_col: 99,
                        scroll_line: 50,
                        scroll_col: 0,
                    }],
                    window_tree: Some(SavedWindowTree::Leaf { index: 99 }),
                },
            ],
            active_tab: 1,
            sidebar_open: true,
            sidebar_width: 999.0,
            expanded_dirs: vec![dir.join("nonexistent")],
        };

        let fresh_core = App::new("", None, CharEncoding::Utf8, NewlineType::Lf);
        let mut gui = ViviviGuiApp::from_core(fresh_core);
        let count = gui.apply_workspace_session(&session);
        assert_eq!(count, 1);
        assert_eq!(gui.core.file_path.as_deref(), Some(existing.as_path()));
        assert_eq!(gui.sidebar_width, 450.0);
        // 末尾改行を含む "ab\ncd\n" は 3 行目（空行）まで有効なため (2, 0) へ安全にクランプされること
        assert_eq!(gui.core.cursor.pos, CursorPosition::new(2, 0));
        assert_eq!(gui.core.active_window, 0);
        assert_eq!(gui.core.window_tree, WindowTreeNode::Leaf(0));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
