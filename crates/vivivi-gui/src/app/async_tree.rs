//! 非同期クラウド耐障害サイドバー・ファイルエクスプローラーモジュール。
//!
//! クラウドストレージ（OneDrive, Google Drive, iCloud, SMB共有等）の同期遅延や
//! I/OブロックによるGUIスレッドのフリーズを根絶するため、バックグラウンドスレッドで
//! ディレクトリ走査を行い、2.0秒タイムアウト監視と耐障害UIを提供します。

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

/// フォルダ配下ファイル数の再帰集計上限（到達時は `999+` として打ち切る）。
pub const MAX_RECURSIVE_FILE_COUNT: usize = 999;

/// フォルダ配下の再帰ファイル数集計結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecursiveFileCount {
    /// 集計されたファイル数（上限到達時は上限値）
    pub count: usize,
    /// 上限に到達して走査を打ち切ったかどうか
    pub capped: bool,
}

impl RecursiveFileCount {
    /// ツリー右端バッジ用の短い表示文字列（例: `"12"`, `"999+"`）を返します。
    pub fn format_label(&self) -> String {
        if self.capped {
            format!("{}+", self.count)
        } else {
            self.count.to_string()
        }
    }
}

/// 走査された1件のファイルまたはディレクトリのエントリ情報
#[derive(Debug, Clone)]
pub struct FileEntryNode {
    /// フルパス
    pub path: PathBuf,
    /// ファイル名またはディレクトリ名
    pub name: String,
    /// ディレクトリであるか
    pub is_dir: bool,
    /// シンボリックリンクであるか
    pub is_symlink: bool,
    /// ファイルサイズ（バイト）
    pub size_bytes: u64,
    /// クラウドオンデマンド・プレースホルダーであるか
    pub is_cloud_placeholder: bool,
    /// ツリー表示時の展開状態
    pub is_expanded: bool,
    /// 展開済みの子ノード一覧
    pub children: Vec<FileEntryNode>,
    /// 子ディレクトリが一度以上ロード済みであるか
    pub children_loaded: bool,
    /// 子ディレクトリを非同期読み込み中であるか
    pub is_loading_children: bool,
}

/// 階層展開状態を反映してフラット化された 1 行分のツリー表示項目
#[derive(Debug, Clone)]
pub struct VisibleTreeRow {
    /// 対象パス
    pub path: PathBuf,
    /// 表示名
    pub name: String,
    /// ルート直下を `0` とする階層の深さ
    pub depth: usize,
    /// ディレクトリであるか
    pub is_dir: bool,
    /// 展開中であるか
    pub is_expanded: bool,
    /// シンボリックリンクであるか
    pub is_symlink: bool,
    /// クラウドオンデマンド・プレースホルダーであるか
    pub is_cloud_placeholder: bool,
    /// 子要素をバックグラウンド読込中であるか
    pub is_loading: bool,
    /// フォルダ配下（再帰）のファイル数（計算済みフォルダのみ `Some`）
    pub file_count: Option<RecursiveFileCount>,
}

impl FileEntryNode {
    /// 拡張子を取得（小文字）
    pub fn extension(&self) -> Option<String> {
        self.path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|s| s.to_ascii_lowercase())
    }
}

/// ディレクトリ走査の進捗状態
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScanStatus {
    /// 待機中（走査要求なし）
    Idle,
    /// バックグラウンド走査中
    Scanning { started_at: Instant },
    /// 走査完了
    Ready,
    /// 2.0秒タイムアウト発生
    Timeout,
    /// アクセス拒否・切断等のエラー
    Error(String),
}

/// バックグラウンドのディレクトリ走査結果を受け取るチャネル種別
type ScanResultReceiver = Receiver<Result<Vec<FileEntryNode>, String>>;

/// サブディレクトリの非同期走査要求 1 件分の状態
struct PendingChildScan {
    req_id: usize,
    dir_path: PathBuf,
    started_at: Instant,
    rx: ScanResultReceiver,
}

/// 非同期ファイルツリー管理構造体
pub struct AsyncFileTree {
    /// 現在参照しているディレクトリパス
    pub current_dir: PathBuf,
    /// 走査済みのエントリリスト
    pub entries: Vec<FileEntryNode>,
    /// 現在の走査ステータス
    pub status: ScanStatus,
    /// タイムアウト判定閾値（デフォルト: 2.0秒）
    pub timeout_duration: Duration,
    /// バックグラウンド走査結果受信チャネル
    rx: Option<ScanResultReceiver>,
    /// 展開されたサブディレクトリのバックグラウンド走査チャネル一覧
    pending_child_scans: Vec<PendingChildScan>,
    /// リクエストの世代ID（古い走査結果を破棄するため）
    req_id: usize,
    /// 直近の走査開始（または完了）時刻（自動リフレッシュのクールダウン判定用）
    last_refresh_at: Instant,
    /// 既存リストを保持したまま裏で差し替えるサイレント更新中か
    is_silent_refresh: bool,
    /// リフレッシュ完了時に再展開・再走査するディレクトリパス集合
    pending_restore_expanded: HashSet<PathBuf>,
    /// 子ディレクトリ展開時に発生した直近のエラーメッセージ
    last_child_error: Option<String>,
    /// フォルダパスごとの配下再帰ファイル数キャッシュ
    folder_file_counts: HashMap<PathBuf, RecursiveFileCount>,
    /// 現在バックグラウンドでファイル数計算中／要求済みのフォルダ集合
    pending_count_dirs: HashSet<PathBuf>,
    /// フォルダ配下ファイル数計算結果の受信チャネル
    count_rx: Option<Receiver<(usize, PathBuf, RecursiveFileCount)>>,
}

impl AsyncFileTree {
    /// 指定された起点ディレクトリで非同期ファイルツリーを初期化し、即座に走査を開始します。
    pub fn new(initial_dir: PathBuf) -> Self {
        let mut tree = Self {
            current_dir: initial_dir.clone(),
            entries: Vec::new(),
            status: ScanStatus::Idle,
            timeout_duration: Duration::from_millis(2000),
            rx: None,
            pending_child_scans: Vec::new(),
            req_id: 0,
            last_refresh_at: Instant::now(),
            is_silent_refresh: false,
            pending_restore_expanded: HashSet::new(),
            last_child_error: None,
            folder_file_counts: HashMap::new(),
            pending_count_dirs: HashSet::new(),
            count_rx: None,
        };
        tree.request_scan(initial_dir);
        tree
    }

    /// 子ディレクトリ展開時に発生した直近のエラーメッセージを取り出します。
    pub fn take_last_child_error(&mut self) -> Option<String> {
        self.last_child_error.take()
    }

    /// ディレクトリ走査をバックグラウンドワーカースレッドに要求します。
    pub fn request_scan(&mut self, dir: PathBuf) {
        self.pending_restore_expanded.clear();
        self.is_silent_refresh = false;
        self.start_scan_internal(dir);
    }

    /// 現在のディレクトリのファイル一覧を再走査します（展開中フォルダの状態を維持）。
    ///
    /// `silent` が `true` の場合は既存の一覧表示を維持したまま裏で走査し、
    /// 完了時にチラつきなく差し替えます。
    pub fn refresh(&mut self, silent: bool) {
        let mut expanded = HashSet::new();
        collect_expanded_dirs(&self.entries, &mut expanded);
        // 既に保留中の復元対象があれば合流させる（連続リフレッシュ時も展開状態を失わない）
        expanded.extend(self.pending_restore_expanded.drain());
        self.pending_restore_expanded = expanded;
        self.is_silent_refresh = silent && !self.entries.is_empty();
        let dir = self.current_dir.clone();
        self.start_scan_internal(dir);
    }

    /// 前回のリフレッシュから `cooldown` 以上経過しており、現在走査中でない場合のみ
    /// サイレントリフレッシュを開始します。
    ///
    /// リフレッシュを開始した場合は `true`、クールダウン中または走査中でスキップした場合は `false` を返します。
    pub fn refresh_if_stale(&mut self, cooldown: Duration) -> bool {
        if self.is_scanning() || self.last_refresh_at.elapsed() < cooldown {
            return false;
        }
        self.refresh(true);
        true
    }

    /// 既存一覧を保持したままのサイレント再走査中であるかを返します。
    pub fn is_silent_refreshing(&self) -> bool {
        self.is_silent_refresh && self.is_scanning()
    }

    fn start_scan_internal(&mut self, dir: PathBuf) {
        self.req_id = self.req_id.wrapping_add(1);
        let current_req = self.req_id;
        self.current_dir = dir.clone();
        self.pending_child_scans.clear();
        self.folder_file_counts.clear();
        self.pending_count_dirs.clear();
        self.count_rx = None;
        let now = Instant::now();
        self.last_refresh_at = now;
        self.status = ScanStatus::Scanning { started_at: now };

        let (tx, rx) = channel();
        self.rx = Some(rx);

        if let Err(e) = std::thread::Builder::new()
            .name(format!("async-tree-scanner-{}", current_req))
            .spawn(move || {
                let result = scan_directory_safe(&dir);
                let _ = tx.send(result);
            })
        {
            // スレッド起動失敗時は即座にエラー通知
            let (err_tx, err_rx) = channel();
            let _ = err_tx.send(Err(format!("スレッド作成失敗: {e}")));
            self.rx = Some(err_rx);
        }
    }

    /// 毎フレーム呼び出され、バックグラウンド走査の完了またはタイムアウトを監視します。
    ///
    /// 状態が更新された場合や、スピナー描画などで再描画が必要な場合は `true` を返します。
    pub fn poll(&mut self) -> bool {
        let mut needs_repaint = false;

        if let ScanStatus::Scanning { started_at } = self.status {
            needs_repaint = true; // 走査中はスピナーアニメーションのため継続描画

            // タイムアウト監視（2.0秒超過）
            if started_at.elapsed() > self.timeout_duration {
                self.status = ScanStatus::Timeout;
                self.rx = None;
                self.is_silent_refresh = false;
                self.pending_restore_expanded.clear();
                return true;
            }

            if let Some(ref rx) = self.rx {
                match rx.try_recv() {
                    Ok(Ok(entries)) => {
                        self.entries = entries;
                        self.status = ScanStatus::Ready;
                        self.rx = None;
                        self.last_refresh_at = Instant::now();
                        self.schedule_restore_expanded_in_root();
                        if self.pending_child_scans.is_empty() {
                            self.is_silent_refresh = false;
                        }
                    }
                    Ok(Err(err_msg)) => {
                        self.status = ScanStatus::Error(err_msg);
                        self.rx = None;
                        self.is_silent_refresh = false;
                        self.pending_restore_expanded.clear();
                    }
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        self.status =
                            ScanStatus::Error("走査ワーカースレッドが切断されました".to_string());
                        self.rx = None;
                        self.is_silent_refresh = false;
                        self.pending_restore_expanded.clear();
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => {
                        // まだ走査中
                    }
                }
            }
        }

        // 展開されたサブディレクトリの非同期走査結果を受信
        if !self.pending_child_scans.is_empty() {
            needs_repaint = true;
            let active_req = self.req_id;
            let timeout = self.timeout_duration;
            let mut remaining = Vec::new();
            let mut newly_expanded_dirs = Vec::new();
            let pending = std::mem::take(&mut self.pending_child_scans);
            for scan in pending {
                if scan.req_id != active_req {
                    continue;
                }
                if scan.started_at.elapsed() > timeout {
                    if let Some(node) = find_node_mut(&mut self.entries, &scan.dir_path) {
                        node.is_loading_children = false;
                        node.is_expanded = false;
                    }
                    continue;
                }
                match scan.rx.try_recv() {
                    Ok(Ok(mut children)) => {
                        // さらに深いネストの展開状態を復元予約
                        if !self.pending_restore_expanded.is_empty() {
                            for child in &mut children {
                                if child.is_dir && self.pending_restore_expanded.remove(&child.path)
                                {
                                    child.is_expanded = true;
                                    child.is_loading_children = true;
                                    newly_expanded_dirs.push(child.path.clone());
                                }
                            }
                        }
                        if let Some(node) = find_node_mut(&mut self.entries, &scan.dir_path) {
                            node.children = children;
                            node.children_loaded = true;
                            node.is_loading_children = false;
                        }
                    }
                    Ok(Err(err_msg)) => {
                        self.last_child_error = Some(err_msg);
                        if let Some(node) = find_node_mut(&mut self.entries, &scan.dir_path) {
                            node.is_loading_children = false;
                            node.is_expanded = false;
                        }
                    }
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        if let Some(node) = find_node_mut(&mut self.entries, &scan.dir_path) {
                            node.is_loading_children = false;
                            node.is_expanded = false;
                        }
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => {
                        remaining.push(scan);
                    }
                }
            }
            self.pending_child_scans = remaining;
            for dir_path in newly_expanded_dirs {
                self.spawn_child_scan(dir_path);
            }
            if self.pending_child_scans.is_empty() {
                self.is_silent_refresh = false;
                self.pending_restore_expanded.clear();
                self.last_refresh_at = Instant::now();
            }
        }

        // フォルダ配下ファイル数の非同期計算結果をドレイン
        if let Some(ref rx) = self.count_rx {
            let active_req = self.req_id;
            let mut disconnected = false;
            loop {
                match rx.try_recv() {
                    Ok((req_id, dir_path, count)) => {
                        if req_id == active_req {
                            self.pending_count_dirs.remove(&dir_path);
                            self.folder_file_counts.insert(dir_path, count);
                            needs_repaint = true;
                        }
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                }
            }
            if disconnected {
                self.count_rx = None;
                needs_repaint = true;
            }
        }

        needs_repaint
    }

    /// フォルダ配下ファイル数の非同期計算が進行中かどうかを返します。
    pub fn is_counting_files(&self) -> bool {
        self.count_rx.is_some()
    }

    /// 指定フォルダのキャッシュ済み配下ファイル数を返します。
    pub fn folder_file_count(&self, path: &Path) -> Option<RecursiveFileCount> {
        self.folder_file_counts.get(path).copied()
    }

    /// 表示中ツリー内の未計算フォルダに対して、配下ファイル数の非同期計算を開始します。
    pub fn request_missing_file_counts(&mut self) {
        if self.count_rx.is_some() {
            return;
        }
        let mut missing = Vec::new();
        collect_missing_count_dirs(
            &self.entries,
            &self.folder_file_counts,
            &self.pending_count_dirs,
            &mut missing,
        );
        if missing.is_empty() {
            return;
        }

        for dir in &missing {
            self.pending_count_dirs.insert(dir.clone());
        }
        let req_id = self.req_id;
        let (tx, rx) = channel();
        self.count_rx = Some(rx);

        if std::thread::Builder::new()
            .name(format!("async-tree-counter-{req_id}"))
            .spawn(move || {
                for dir in missing {
                    let count = count_files_recursive_capped(&dir, MAX_RECURSIVE_FILE_COUNT);
                    if tx.send((req_id, dir, count)).is_err() {
                        break;
                    }
                }
            })
            .is_err()
        {
            self.pending_count_dirs.clear();
            self.count_rx = None;
        }
    }

    /// 展開中の全フォルダを一括で折りたたみます。
    pub fn collapse_all(&mut self) {
        collapse_all_nodes(&mut self.entries);
        self.pending_child_scans.clear();
        self.pending_restore_expanded.clear();
        self.is_silent_refresh = false;
    }

    /// 指定ディレクトリの展開／折りたたみ状態を切り替えます。
    ///
    /// 未展開かつ未読込のディレクトリを開く場合は、バックグラウンドスレッドで子要素の走査を開始します。
    pub fn toggle_expand(&mut self, dir_path: &Path) -> bool {
        let Some(node) = find_node_mut(&mut self.entries, dir_path) else {
            return false;
        };
        if !node.is_dir {
            return false;
        }
        node.is_expanded = !node.is_expanded;
        if node.is_expanded && !node.children_loaded && !node.is_loading_children {
            node.is_loading_children = true;
            let scan_path = node.path.clone();
            if !self.spawn_child_scan(scan_path)
                && let Some(node) = find_node_mut(&mut self.entries, dir_path)
            {
                node.is_loading_children = false;
                node.is_expanded = false;
            }
        }
        true
    }

    fn spawn_child_scan(&mut self, scan_path: PathBuf) -> bool {
        let current_req = self.req_id;
        let (tx, rx) = channel();
        if std::thread::Builder::new()
            .name(format!("async-subtree-scanner-{}", current_req))
            .spawn({
                let scan_path_bg = scan_path.clone();
                move || {
                    let res = scan_directory_safe(&scan_path_bg);
                    let _ = tx.send(res);
                }
            })
            .is_ok()
        {
            self.pending_child_scans.push(PendingChildScan {
                req_id: current_req,
                dir_path: scan_path,
                started_at: Instant::now(),
                rx,
            });
            true
        } else {
            false
        }
    }

    fn schedule_restore_expanded_in_root(&mut self) {
        if self.pending_restore_expanded.is_empty() {
            return;
        }
        let mut to_scan = Vec::new();
        for node in &mut self.entries {
            if node.is_dir && self.pending_restore_expanded.remove(&node.path) {
                node.is_expanded = true;
                node.is_loading_children = true;
                to_scan.push(node.path.clone());
            }
        }
        for dir_path in to_scan {
            if !self.spawn_child_scan(dir_path.clone())
                && let Some(node) = find_node_mut(&mut self.entries, &dir_path)
            {
                node.is_loading_children = false;
                node.is_expanded = false;
            }
        }
    }

    /// 展開状態を反映した階層ツリー表示用のフラット行一覧を返します。
    pub fn visible_rows(&self) -> Vec<VisibleTreeRow> {
        let mut out = Vec::new();
        collect_visible_rows(&self.entries, 0, &self.folder_file_counts, &mut out);
        out
    }

    /// 現在展開中（および復元待機中）のディレクトリ一覧をソート済みで返します。
    pub fn expanded_dirs(&self) -> Vec<PathBuf> {
        let mut out = HashSet::new();
        collect_expanded_dirs(&self.entries, &mut out);
        out.extend(self.pending_restore_expanded.iter().cloned());
        let mut list: Vec<PathBuf> = out.into_iter().collect();
        list.sort();
        list
    }

    /// セッション復元時などに初期展開ディレクトリ集合を設定します。
    /// 実在するディレクトリのみ保持し、既にルート読込済みの場合は即座に再帰展開を試みます。
    pub fn set_initial_expanded_dirs(&mut self, dirs: impl IntoIterator<Item = PathBuf>) {
        self.pending_restore_expanded = dirs.into_iter().filter(|p| p.is_dir()).collect();
        if !self.entries.is_empty() {
            self.schedule_restore_expanded_in_root();
        }
    }

    /// 指定されたディレクトリへ移動し、非同期スキャンを要求します。
    pub fn navigate_to(&mut self, target_dir: PathBuf) {
        if target_dir.is_dir() {
            self.request_scan(target_dir);
        }
    }

    /// 親ディレクトリへ移動します。
    pub fn navigate_up(&mut self) {
        if let Some(parent) = self.current_dir.parent() {
            let parent_path = parent.to_path_buf();
            self.navigate_to(parent_path);
        }
    }

    /// 現在走査中であるか
    pub fn is_scanning(&self) -> bool {
        matches!(self.status, ScanStatus::Scanning { .. }) || !self.pending_child_scans.is_empty()
    }
}

fn collect_expanded_dirs(nodes: &[FileEntryNode], out: &mut HashSet<PathBuf>) {
    for node in nodes {
        if node.is_dir && node.is_expanded {
            out.insert(node.path.clone());
            collect_expanded_dirs(&node.children, out);
        }
    }
}

fn find_node_mut<'a>(
    nodes: &'a mut [FileEntryNode],
    target: &Path,
) -> Option<&'a mut FileEntryNode> {
    for node in nodes {
        if node.path == target {
            return Some(node);
        }
        if node.is_dir
            && target.starts_with(&node.path)
            && let Some(found) = find_node_mut(&mut node.children, target)
        {
            return Some(found);
        }
    }
    None
}

fn collect_visible_rows(
    nodes: &[FileEntryNode],
    depth: usize,
    counts: &HashMap<PathBuf, RecursiveFileCount>,
    out: &mut Vec<VisibleTreeRow>,
) {
    for node in nodes {
        out.push(VisibleTreeRow {
            path: node.path.clone(),
            name: node.name.clone(),
            depth,
            is_dir: node.is_dir,
            is_expanded: node.is_expanded,
            is_symlink: node.is_symlink,
            is_cloud_placeholder: node.is_cloud_placeholder,
            is_loading: node.is_loading_children,
            file_count: node
                .is_dir
                .then(|| counts.get(&node.path).copied())
                .flatten(),
        });
        if node.is_dir && node.is_expanded && !node.children.is_empty() {
            collect_visible_rows(&node.children, depth + 1, counts, out);
        }
    }
}

fn collapse_all_nodes(nodes: &mut [FileEntryNode]) {
    for node in nodes {
        if node.is_dir {
            node.is_expanded = false;
            node.is_loading_children = false;
            collapse_all_nodes(&mut node.children);
        }
    }
}

fn collect_missing_count_dirs(
    nodes: &[FileEntryNode],
    counts: &HashMap<PathBuf, RecursiveFileCount>,
    pending: &HashSet<PathBuf>,
    out: &mut Vec<PathBuf>,
) {
    for node in nodes {
        if node.is_dir && !node.is_symlink && !node.is_cloud_placeholder {
            if !counts.contains_key(&node.path) && !pending.contains(&node.path) {
                out.push(node.path.clone());
            }
            if node.is_expanded && !node.children.is_empty() {
                collect_missing_count_dirs(&node.children, counts, pending, out);
            }
        }
    }
}

/// フォルダ配下のファイル数カウント時に除外するフォルダ名判定。
fn is_excluded_count_dir(name: &str) -> bool {
    name.starts_with('.')
        || matches!(
            name,
            "target" | "node_modules" | "build" | "dist" | "__pycache__"
        )
}

/// 指定ディレクトリ配下（再帰）のファイル数を上限 `cap` 付きで数えます。
///
/// 隠しフォルダ（`.` 始まり）、ビルド成果物（`target`, `node_modules`, `build`, `dist`, `__pycache__`）、
/// シンボリックリンク、および Windows リパースポイント／クラウドプレースホルダーは除外します。
/// 上限超過が確定した時点で即座に走査を打ち切り、`RecursiveFileCount { count: cap, capped: true }` を返します。
pub(crate) fn count_files_recursive_capped(dir: &Path, cap: usize) -> RecursiveFileCount {
    const MAX_DEPTH: usize = 32;
    let mut stack = vec![(dir.to_path_buf(), 0usize)];
    let mut count = 0usize;

    while let Some((current, depth)) = stack.pop() {
        let Ok(read_dir) = std::fs::read_dir(&current) else {
            continue;
        };
        for entry in read_dir.flatten() {
            let path = entry.path();
            let Ok(meta) = std::fs::symlink_metadata(&path) else {
                continue;
            };
            if meta.file_type().is_symlink() || is_reparse_point_or_cloud(&meta) {
                continue;
            }
            if meta.is_dir() {
                if depth >= MAX_DEPTH {
                    continue;
                }
                let name = entry.file_name();
                if is_excluded_count_dir(&name.to_string_lossy()) {
                    continue;
                }
                stack.push((path, depth + 1));
            } else if meta.is_file() {
                count += 1;
                if count > cap {
                    return RecursiveFileCount {
                        count: cap,
                        capped: true,
                    };
                }
            }
        }
    }

    RecursiveFileCount {
        count,
        capped: false,
    }
}

/// 安全なディレクトリ走査関数（シンボリックリンク循環やリパースポイントを考慮）
pub(crate) fn is_junction_or_symlink(path: &Path) -> bool {
    std::fs::symlink_metadata(path)
        .map(|meta| is_reparse_point_or_cloud(&meta) || meta.file_type().is_symlink())
        .unwrap_or(false)
}

fn scan_directory_safe(dir: &Path) -> Result<Vec<FileEntryNode>, String> {
    if !dir.exists() {
        return Err(format!("パスが存在しません: {}", dir.display()));
    }

    let read_dir = std::fs::read_dir(dir).map_err(|e| match e.kind() {
        std::io::ErrorKind::PermissionDenied => {
            if is_junction_or_symlink(dir) {
                format!(
                    "保護されたシステムジャンクションのためアクセスできません: {}",
                    dir.display()
                )
            } else {
                format!(
                    "アクセス権限がありません (Permission Denied): {}",
                    dir.display()
                )
            }
        }
        std::io::ErrorKind::NotFound => {
            format!("ディレクトリが見つかりません: {}", dir.display())
        }
        _ => format!("ディレクトリ読込エラー: {e}"),
    })?;

    let mut entries = Vec::new();

    for entry_res in read_dir {
        let entry = match entry_res {
            Ok(e) => e,
            Err(_) => continue,
        };

        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();

        // symlink_metadata でシンボリックリンクやリパースポイントを実体追従せずに安全に取得
        let meta = match std::fs::symlink_metadata(&path) {
            Ok(m) => m,
            Err(_) => continue,
        };

        let file_type = meta.file_type();
        let is_symlink = file_type.is_symlink();
        let is_dir = if is_symlink {
            // シンボリックリンク先がディレクトリであるか確認（壊れたリンクの場合は false）
            path.is_dir()
        } else {
            file_type.is_dir()
        };

        let size_bytes = if is_dir { 0 } else { meta.len() };

        // Windows リパースポイント / クラウドオンデマンドプレースホルダーの判定
        let is_cloud_placeholder = is_reparse_point_or_cloud(&meta);

        entries.push(FileEntryNode {
            path,
            name,
            is_dir,
            is_symlink,
            size_bytes,
            is_cloud_placeholder,
            is_expanded: false,
            children: Vec::new(),
            children_loaded: false,
            is_loading_children: false,
        });
    }

    // ディレクトリを先頭に、同種別は名前順（大文字小文字無視）でソート
    entries.sort_by_cached_key(|e| (!e.is_dir, e.name.to_lowercase()));

    Ok(entries)
}

/// Windows リパースポイントやクラウドプレースホルダー（OneDrive Files On-Demand 等）の判定
#[cfg(windows)]
fn is_reparse_point_or_cloud(meta: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    let attrs = meta.file_attributes();
    // FILE_ATTRIBUTE_REPARSE_POINT (0x00000400)
    // FILE_ATTRIBUTE_OFFLINE (0x00001000)
    // FILE_ATTRIBUTE_RECALL_ON_OPEN (0x00040000)
    // FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS (0x00400000)
    const REPARSE_POINT: u32 = 0x00000400;
    const OFFLINE: u32 = 0x00001000;
    const RECALL_ON_OPEN: u32 = 0x00040000;
    const RECALL_ON_DATA_ACCESS: u32 = 0x00400000;

    (attrs & (REPARSE_POINT | OFFLINE | RECALL_ON_OPEN | RECALL_ON_DATA_ACCESS)) != 0
}

#[cfg(not(windows))]
fn is_reparse_point_or_cloud(_meta: &std::fs::Metadata) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_async_file_tree_scan_current_dir() {
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let mut tree = AsyncFileTree::new(manifest_dir);

        // 走査完了まで数秒待機してポーリング
        let start = Instant::now();
        while tree.is_scanning() && start.elapsed() < Duration::from_secs(3) {
            tree.poll();
            std::thread::sleep(Duration::from_millis(20));
        }

        assert_eq!(tree.status, ScanStatus::Ready);
        assert!(!tree.entries.is_empty());
        // Cargo.toml や src が含まれていることを確認
        let has_cargo = tree.entries.iter().any(|e| e.name == "Cargo.toml");
        let has_src = tree.entries.iter().any(|e| e.name == "src" && e.is_dir);
        assert!(has_cargo);
        assert!(has_src);
    }

    #[test]
    fn test_async_file_tree_timeout_simulation() {
        let mut tree = AsyncFileTree::new(PathBuf::from(env!("CARGO_MANIFEST_DIR")));
        // タイムアウトを極小値に設定
        tree.timeout_duration = Duration::from_millis(0);
        tree.status = ScanStatus::Scanning {
            started_at: Instant::now() - Duration::from_millis(100),
        };
        tree.poll();
        assert_eq!(tree.status, ScanStatus::Timeout);
    }

    #[test]
    fn test_async_file_tree_expand_and_collapse_hierarchy() {
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let src_dir = manifest_dir.join("src");
        let mut tree = AsyncFileTree::new(manifest_dir);

        let start = Instant::now();
        while tree.is_scanning() && start.elapsed() < Duration::from_secs(3) {
            tree.poll();
            std::thread::sleep(Duration::from_millis(20));
        }

        let initial_rows = tree.visible_rows();
        assert!(initial_rows.iter().all(|r| r.depth == 0));

        // src ディレクトリを展開すると非同期走査後に depth=1 の子行が表示される
        assert!(tree.toggle_expand(&src_dir));
        let start_sub = Instant::now();
        while tree.is_scanning() && start_sub.elapsed() < Duration::from_secs(3) {
            tree.poll();
            std::thread::sleep(Duration::from_millis(20));
        }
        let expanded_rows = tree.visible_rows();
        assert!(
            expanded_rows
                .iter()
                .any(|r| r.depth == 1 && r.name == "lib.rs"),
            "展開後のツリーに src/lib.rs が depth=1 で含まれること"
        );

        // 再びクリックすると即座に折りたたまれる
        assert!(tree.toggle_expand(&src_dir));
        let collapsed_rows = tree.visible_rows();
        assert!(!collapsed_rows.iter().any(|r| r.depth >= 1));
    }

    #[test]
    fn test_async_file_tree_refresh_reflects_external_add_delete_and_preserves_expansion() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "vivivi_async_tree_refresh_{}_{}",
            std::process::id(),
            nanos
        ));
        let sub = root.join("sub");
        std::fs::create_dir_all(&sub).expect("テスト用ディレクトリ作成");
        let root_old = root.join("old_root.txt");
        let sub_old = sub.join("old_sub.txt");
        std::fs::write(&root_old, "old").unwrap();
        std::fs::write(&sub_old, "old_sub").unwrap();

        let wait_scan = |tree: &mut AsyncFileTree| {
            let start = Instant::now();
            while tree.is_scanning() && start.elapsed() < Duration::from_secs(3) {
                tree.poll();
                std::thread::sleep(Duration::from_millis(15));
            }
            assert!(!tree.is_scanning(), "走査が完了すること");
        };

        let mut tree = AsyncFileTree::new(root.clone());
        wait_scan(&mut tree);

        // sub フォルダを展開
        assert!(tree.toggle_expand(&sub));
        wait_scan(&mut tree);
        assert!(
            tree.visible_rows()
                .iter()
                .any(|r| r.depth == 1 && r.name == "old_sub.txt")
        );

        // 裏でファイルを追加・削除
        std::fs::remove_file(&root_old).unwrap();
        std::fs::remove_file(&sub_old).unwrap();
        std::fs::write(root.join("new_root.txt"), "new").unwrap();
        std::fs::write(sub.join("new_sub.txt"), "new_sub").unwrap();

        // クールダウンが長い場合はスキップされる
        assert!(!tree.refresh_if_stale(Duration::from_secs(60)));

        // クールダウン 0 ならサイレントリフレッシュが開始される
        assert!(tree.refresh_if_stale(Duration::ZERO));
        assert!(tree.is_silent_refreshing());
        wait_scan(&mut tree);

        let rows = tree.visible_rows();
        assert!(
            rows.iter()
                .any(|r| r.depth == 0 && r.name == "new_root.txt")
        );
        assert!(!rows.iter().any(|r| r.name == "old_root.txt"));
        assert!(
            rows.iter().any(|r| r.depth == 1 && r.name == "new_sub.txt"),
            "展開状態が維持されたままサブフォルダ内の新規ファイルが反映されること"
        );
        assert!(!rows.iter().any(|r| r.name == "old_sub.txt"));

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn test_take_last_child_error() {
        let mut tree = AsyncFileTree::new(PathBuf::from(env!("CARGO_MANIFEST_DIR")));
        assert!(tree.take_last_child_error().is_none());
        tree.last_child_error = Some("保護されたシステムジャンクション".to_string());
        assert_eq!(
            tree.take_last_child_error().as_deref(),
            Some("保護されたシステムジャンクション")
        );
        assert!(tree.take_last_child_error().is_none());
    }

    #[test]
    fn test_count_files_recursive_capped_and_excludes() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "vivivi_tree_count_{}_{}",
            std::process::id(),
            nanos
        ));
        std::fs::create_dir_all(root.join("sub/nested")).unwrap();
        std::fs::create_dir_all(root.join(".git")).unwrap();
        std::fs::create_dir_all(root.join("target")).unwrap();
        std::fs::create_dir_all(root.join("node_modules")).unwrap();

        std::fs::write(root.join("a.txt"), "a").unwrap();
        std::fs::write(root.join("sub/b.txt"), "b").unwrap();
        std::fs::write(root.join("sub/nested/c.txt"), "c").unwrap();
        // 除外フォルダ内は数えない
        std::fs::write(root.join(".git/config"), "git").unwrap();
        std::fs::write(root.join("target/out.bin"), "bin").unwrap();
        std::fs::write(root.join("node_modules/pkg.js"), "js").unwrap();

        let exact = count_files_recursive_capped(&root, 10);
        assert_eq!(
            exact,
            RecursiveFileCount {
                count: 3,
                capped: false
            }
        );
        assert_eq!(exact.format_label(), "3");

        let capped = count_files_recursive_capped(&root, 2);
        assert_eq!(
            capped,
            RecursiveFileCount {
                count: 2,
                capped: true
            }
        );
        assert_eq!(capped.format_label(), "2+");

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn test_async_tree_collapse_all_and_file_count_poll() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "vivivi_tree_collapse_{}_{}",
            std::process::id(),
            nanos
        ));
        let sub = root.join("folder");
        std::fs::create_dir_all(sub.join("inner")).unwrap();
        std::fs::write(sub.join("one.txt"), "1").unwrap();
        std::fs::write(sub.join("inner/two.txt"), "2").unwrap();

        let wait_scan = |tree: &mut AsyncFileTree| {
            let start = Instant::now();
            while tree.is_scanning() && start.elapsed() < Duration::from_secs(3) {
                tree.poll();
                std::thread::sleep(Duration::from_millis(15));
            }
        };

        let mut tree = AsyncFileTree::new(root.clone());
        wait_scan(&mut tree);

        // フォルダを展開
        assert!(tree.toggle_expand(&sub));
        wait_scan(&mut tree);
        assert!(tree.visible_rows().iter().any(|r| r.depth == 1));

        // 一括折りたたみ
        tree.collapse_all();
        assert!(tree.visible_rows().iter().all(|r| r.depth == 0));

        // 非同期ファイル数カウント
        tree.request_missing_file_counts();
        let start = Instant::now();
        while tree.folder_file_count(&sub).is_none() && start.elapsed() < Duration::from_secs(3) {
            tree.poll();
            std::thread::sleep(Duration::from_millis(15));
        }
        let row = tree
            .visible_rows()
            .into_iter()
            .find(|r| r.path == sub)
            .expect("folder 行が見つかること");
        assert_eq!(
            row.file_count,
            Some(RecursiveFileCount {
                count: 2,
                capped: false
            })
        );

        let _ = std::fs::remove_dir_all(&root);
    }
}
