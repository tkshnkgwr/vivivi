//! ヘルプビューア・Markdown プレビュー・最近使ったファイルおよびコマンド履歴永続化モジュール。

use super::super::*;

impl App {
    // --- ヘルプビューア (:help / F1) ---

    /// ヘルプドキュメント画面をモーダルビューとして開きます (`:help` または `F1` 相当)。
    ///
    /// 指定されたトピック名（例: `"keisen"`, `"csv"`）に対応する Markdown ヘルプを探索・ロードします。
    /// トピックが省略された場合は総合インデックス（`index.md`）を表示します。
    ///
    /// # 引数
    /// - `topic`: 閲覧したいヘルプトピック名（オプション）
    ///
    /// # Examples
    /// ```rust,ignore
    /// use vivivi_app::tui::App;
    ///
    /// let mut app = App::new("", None, Default::default(), Default::default());
    /// app.open_help(Some("keisen"));
    /// assert!(app.show_help);
    /// ```
    pub fn open_help(&mut self, topic: Option<&str>) {
        let topic_name = topic.unwrap_or("index").trim();
        let file_name = if topic_name.ends_with(".md") {
            topic_name.to_string()
        } else {
            format!("{topic_name}.md")
        };

        // 探索候補パス（doc/help, docs/help, help, ../../doc/help 等）
        let mut candidates = vec![
            PathBuf::from("doc").join("help").join(&file_name),
            PathBuf::from("docs").join("help").join(&file_name),
            PathBuf::from("help").join(&file_name),
            PathBuf::from("..")
                .join("..")
                .join("doc")
                .join("help")
                .join(&file_name),
            PathBuf::from("..")
                .join("..")
                .join("docs")
                .join("help")
                .join(&file_name),
        ];
        if let Ok(manifest_dir) = std::env::var("CARGO_MANIFEST_DIR") {
            candidates.push(
                PathBuf::from(manifest_dir)
                    .join("..")
                    .join("..")
                    .join("doc")
                    .join("help")
                    .join(&file_name),
            );
        }

        let mut content = None;
        let mut loaded_path = None;
        for path in &candidates {
            if let Ok(text) = std::fs::read_to_string(path) {
                content = Some(text);
                loaded_path = Some(path.display().to_string());
                break;
            }
        }

        let (text, title) = match (content, loaded_path) {
            (Some(text), Some(path)) => (text, path),
            _ => {
                // 外部ファイルが見つからない場合（自動アップデート後や単体バイナリ起動時）は
                // バイナリ内蔵ヘルプを参照し、未知のトピックのみ index.md へフォールバックする
                if let Some(embedded) = Self::embedded_help_doc(&file_name) {
                    (embedded.to_string(), format!("ヘルプ: {file_name} (内蔵)"))
                } else {
                    (
                        include_str!("../../../../../../doc/help/index.md").to_string(),
                        format!("ヘルプ: {topic_name}"),
                    )
                }
            }
        };

        self.help_title = title;
        self.help_lines = text.lines().map(|s| s.to_string()).collect();
        self.help_scroll = 0;
        self.help_max_scroll = None;
        self.show_help = true;
        self.status_message = Some(format!(
            "ヘルプを開きました (j/k:スクロール, q/Esc:閉じる): {topic_name}"
        ));
    }

    /// バイナリに内蔵された `doc/help/*.md` をファイル名から取得します。
    ///
    /// 自動アップデートで実行バイナリのみ差し替わった場合や、別ディレクトリから
    /// 単体起動した場合でも、全ヘルプトピックと目次リンクを確実に閲覧できるようにします。
    pub fn embedded_help_doc(file_name: &str) -> Option<&'static str> {
        match file_name {
            "basic.md" => Some(include_str!("../../../../../../doc/help/basic.md")),
            "calc.md" => Some(include_str!("../../../../../../doc/help/calc.md")),
            "cbhist.md" => Some(include_str!("../../../../../../doc/help/cbhist.md")),
            "clipboard.md" => Some(include_str!("../../../../../../doc/help/clipboard.md")),
            "config.md" => Some(include_str!("../../../../../../doc/help/config.md")),
            "conv.md" => Some(include_str!("../../../../../../doc/help/conv.md")),
            "csv.md" => Some(include_str!("../../../../../../doc/help/csv.md")),
            "dabbrev.md" => Some(include_str!("../../../../../../doc/help/dabbrev.md")),
            "expr_subst.md" => Some(include_str!("../../../../../../doc/help/expr_subst.md")),
            "index.md" => Some(include_str!("../../../../../../doc/help/index.md")),
            "keisen.md" => Some(include_str!("../../../../../../doc/help/keisen.md")),
            "migemo.md" => Some(include_str!("../../../../../../doc/help/migemo.md")),
            "outline.md" => Some(include_str!("../../../../../../doc/help/outline.md")),
            "recovery.md" => Some(include_str!("../../../../../../doc/help/recovery.md")),
            "split.md" => Some(include_str!("../../../../../../doc/help/split.md")),
            "syntax.md" => Some(include_str!("../../../../../../doc/help/syntax.md")),
            "tab.md" => Some(include_str!("../../../../../../doc/help/tab.md")),
            "theme.md" => Some(include_str!("../../../../../../doc/help/theme.md")),
            "tools.md" => Some(include_str!("../../../../../../doc/help/tools.md")),
            "visual.md" => Some(include_str!("../../../../../../doc/help/visual.md")),
            "vivi_cmd.md" => Some(include_str!("../../../../../../doc/help/vivi_cmd.md")),
            "zen.md" => Some(include_str!("../../../../../../doc/help/zen.md")),
            _ => None,
        }
    }

    /// 現在編集中のバッファ内容を Markdown プレビューモーダルとして開きます (`:mdpreview` / `:mdp` 相当)。
    ///
    /// ヘルプビューアの Markdown プレビュー描画機構（TUI / GUI 共通）を再利用し、
    /// `m` キーまたは GUI ボタンでプレビュー表示と生 Markdown 表示を切り替えられます。
    pub fn open_markdown_preview(&mut self) {
        let name = self
            .file_path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("[無名]");
        self.help_title = format!("Markdown Preview: {name}");
        self.help_lines = self.buffer.all_lines();
        self.help_scroll = 0;
        self.help_max_scroll = None;
        self.help_markdown_preview = true;
        self.show_help = true;
        self.status_message = Some(
            "Markdown プレビューを開きました (m:表示切替, j/k:スクロール, q/Esc:閉じる)"
                .to_string(),
        );
    }

    /// ヘルプ／Markdown プレビューの有効な最大スクロール行数を返します。
    ///
    /// GUI 描画側から実測値（[`Self::help_max_scroll`]）が報告されている場合はそれを優先し、
    /// 未設定時（TUI 等）は Markdown プレビュー展開後の行数または生テキスト行数を返します。
    pub fn effective_help_max_scroll(&self) -> usize {
        if let Some(measured) = self.help_max_scroll {
            return measured;
        }
        if self.help_markdown_preview {
            crate::tui::ui::help::render_markdown_preview_lines(&self.help_lines, 80)
                .len()
                .saturating_sub(1)
        } else {
            self.help_lines.len().saturating_sub(1)
        }
    }
}

/// 最近使ったファイルおよびお気に入りの永続化保存ファイルパスを取得します。
///
/// Windows では `%USERPROFILE%/.vivivi/recent.txt`、Linux/macOS では `~/.vivivi/recent.txt` を返します。
///
/// # Examples
/// ```rust,ignore
/// use vivivi_app::tui::app::get_recent_file_path;
///
/// let path = get_recent_file_path();
/// assert!(path.ends_with("recent.txt"));
/// ```
pub fn get_recent_file_path() -> PathBuf {
    if let Ok(userprofile) = std::env::var("USERPROFILE") {
        PathBuf::from(userprofile)
            .join(".vivivi")
            .join("recent.txt")
    } else if let Ok(home) = std::env::var("HOME") {
        PathBuf::from(home).join(".vivivi").join("recent.txt")
    } else {
        PathBuf::from(".vivivi_recent.txt")
    }
}

/// コマンド履歴・検索履歴の永続化ファイルパスを取得します。
pub fn get_history_file_path() -> PathBuf {
    if let Ok(userprofile) = std::env::var("USERPROFILE") {
        PathBuf::from(userprofile)
            .join(".vivivi")
            .join("history.toml")
    } else if let Ok(home) = std::env::var("HOME") {
        PathBuf::from(home).join(".vivivi").join("history.toml")
    } else {
        PathBuf::from(".vivivi_history.toml")
    }
}

/// コマンド履歴・検索履歴のシリアライズ用構造体。
#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
struct PersistedCommandHistory {
    #[serde(default)]
    ex: Vec<String>,
    #[serde(default)]
    search: Vec<String>,
}

impl App {
    /// 指定されたパスからコマンド履歴・検索履歴を読み込んで復元します。
    pub fn load_command_history_from(&mut self, path: &std::path::Path) {
        let Ok(content) = std::fs::read_to_string(path) else {
            return;
        };
        let Ok(hist) = toml::from_str::<PersistedCommandHistory>(&content) else {
            return;
        };
        self.vi.parser_mut().set_histories(hist.ex, hist.search);
    }

    /// 現在のコマンド履歴・検索履歴を指定されたパスへ保存します。
    pub fn save_command_history_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)?;
        }
        let hist = PersistedCommandHistory {
            ex: self.vi.parser().ex_history().to_vec(),
            search: self.vi.parser().search_history().to_vec(),
        };
        let toml_text = toml::to_string_pretty(&hist)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        std::fs::write(path, toml_text)
    }

    /// 既定の履歴ファイルからコマンド履歴・検索履歴を読み込みます。
    pub fn load_command_history(&mut self) {
        self.load_command_history_from(&get_history_file_path());
    }

    /// 既定の履歴ファイルへコマンド履歴・検索履歴を保存します。
    pub fn save_command_history(&self) {
        let _ = self.save_command_history_to(&get_history_file_path());
    }
}
