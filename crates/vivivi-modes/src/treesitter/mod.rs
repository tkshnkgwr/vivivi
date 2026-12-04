//! Tree-sitter 構文木解析・AST ハイライト・スマート選択エンジン
//!
//! 多言語の抽象構文木（AST）解析エンジン `tree-sitter` を統合し、
//! ネストされたスコープや括弧・識別子の高精度シンタックスハイライト、
//! AST ノードに基づくスマート選択（拡大/縮小）、
//! およびタイピング遅延ゼロのインクリメンタルパース（差分構文解析）を提供します。

mod highlight;

use tree_sitter::{InputEdit, Language, Node, Parser, Point, Tree};

use crate::syntax::{SyntaxLang, SyntaxToken, TokenType};

/// 構文木解析に基づくハイライトトークン（行内カラム範囲付き）
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AstToken {
    /// トークン文字列
    pub text: String,
    /// 構文種別
    pub token_type: TokenType,
    /// 行内の開始列 (0-based)
    pub start_col: usize,
    /// 行内の終了列 (0-based)
    pub end_col: usize,
}

impl AstToken {
    /// 既存の [`SyntaxToken`] へ変換します。
    pub fn to_syntax_token(&self) -> SyntaxToken {
        SyntaxToken {
            text: self.text.clone(),
            token_type: self.token_type,
        }
    }
}

/// 構文木ノードに基づくテキスト選択範囲（バイト単位および行・列単位）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AstSelectionRange {
    /// 開始バイトオフセット
    pub start_byte: usize,
    /// 終了バイトオフセット
    pub end_byte: usize,
    /// 開始行 (0-based)
    pub start_line: usize,
    /// 開始列 (0-based)
    pub start_col: usize,
    /// 終了行 (0-based)
    pub end_line: usize,
    /// 終了列 (0-based)
    pub end_col: usize,
}

impl AstSelectionRange {
    /// Tree-sitter の Node から選択範囲を生成します。
    pub fn from_node(node: &Node) -> Self {
        let start_pos = node.start_position();
        let end_pos = node.end_position();
        Self {
            start_byte: node.start_byte(),
            end_byte: node.end_byte(),
            start_line: start_pos.row,
            start_col: start_pos.column,
            end_line: end_pos.row,
            end_col: end_pos.column,
        }
    }
}

/// Tree-sitter 構文解析エンジン
///
/// # Examples
/// ```
/// use vivivi_modes::{SyntaxLang, TreeSitterEngine};
///
/// let mut engine = TreeSitterEngine::new();
/// assert!(engine.set_language(SyntaxLang::Rust));
/// assert!(engine.parse("fn main() { let x = 42; }"));
/// assert!(engine.has_tree());
///
/// let tokens = engine.highlight_line(0, "fn main() { let x = 42; }");
/// assert!(!tokens.is_empty());
/// ```
pub struct TreeSitterEngine {
    /// Tree-sitter パーサーインスタンス
    parser: Parser,
    /// 現在ロードされている言語
    current_lang: Option<SyntaxLang>,
    /// キャッシュされた最新の構文木 (AST)
    tree: Option<Tree>,
    /// 差分計算用に保持する直近パース済みソーステキスト
    last_source: String,
    /// スマート選択の拡大履歴スタック（縮小用）
    selection_history: Vec<AstSelectionRange>,
}

impl TreeSitterEngine {
    /// 新規 TreeSitterEngine を作成します。
    pub fn new() -> Self {
        Self {
            parser: Parser::new(),
            current_lang: None,
            tree: None,
            last_source: String::new(),
            selection_history: Vec::new(),
        }
    }

    /// 言語種別に応じた Tree-sitter 言語文法を設定します。
    ///
    /// 対応言語: Rust, C/C++, Python, JavaScript/TypeScript, JSON, Markdown, SQL, PL/SQL,
    /// Java, HTML, Bash, Go, Ruby, TOML, PowerShell, YAML, XML, Batch（計 18 言語）
    ///
    /// # 戻り値
    /// 設定に成功した場合は `true`、未対応の言語の場合は `false` を返します。
    pub fn set_language(&mut self, lang: SyntaxLang) -> bool {
        let ts_lang: Option<Language> = match lang {
            SyntaxLang::Rust => Some(tree_sitter_rust::LANGUAGE.into()),
            SyntaxLang::Cpp => Some(tree_sitter_cpp::LANGUAGE.into()),
            SyntaxLang::Python => Some(tree_sitter_python::LANGUAGE.into()),
            SyntaxLang::JavaScript => Some(tree_sitter_javascript::LANGUAGE.into()),
            SyntaxLang::Json => Some(tree_sitter_json::LANGUAGE.into()),
            SyntaxLang::Markdown => Some(tree_sitter_md::LANGUAGE.into()),
            SyntaxLang::Sql | SyntaxLang::PlSql => Some(tree_sitter_sequel::LANGUAGE.into()),
            SyntaxLang::Java => Some(tree_sitter_java::LANGUAGE.into()),
            SyntaxLang::Html => Some(tree_sitter_html::LANGUAGE.into()),
            SyntaxLang::Bash => Some(tree_sitter_bash::LANGUAGE.into()),
            SyntaxLang::Go => Some(tree_sitter_go::LANGUAGE.into()),
            SyntaxLang::Ruby => Some(tree_sitter_ruby::LANGUAGE.into()),
            SyntaxLang::Toml => Some(tree_sitter_toml_ng::LANGUAGE.into()),
            SyntaxLang::PowerShell => Some(tree_sitter_powershell::LANGUAGE.into()),
            SyntaxLang::Yaml => Some(tree_sitter_yaml::LANGUAGE.into()),
            SyntaxLang::Xml => Some(tree_sitter_xml::LANGUAGE_XML.into()),
            SyntaxLang::Batch => Some(tree_sitter_batch::LANGUAGE.into()),
            _ => None,
        };

        if let Some(ts_lang) = ts_lang
            && self.parser.set_language(&ts_lang).is_ok()
        {
            self.current_lang = Some(lang);
            self.tree = None;
            self.last_source.clear();
            self.selection_history.clear();
            return true;
        }

        self.current_lang = None;
        self.tree = None;
        self.last_source.clear();
        false
    }

    /// 現在設定されている言語を取得します。
    pub fn current_language(&self) -> Option<SyntaxLang> {
        self.current_lang
    }

    /// ソースコード全体をパースし、構文木（AST）を更新します。
    ///
    /// 既存の構文木が存在する場合は、既存のツリーを再利用して再構築します。
    pub fn parse(&mut self, source_code: &str) -> bool {
        if self.current_lang.is_none() {
            return false;
        }

        let new_tree = self.parser.parse(source_code, self.tree.as_ref());
        if let Some(tree) = new_tree {
            self.tree = Some(tree);
            self.last_source.clear();
            self.last_source.push_str(source_code);
            true
        } else {
            false
        }
    }

    /// 前回パースしたソースとの差分を自動検出し、[`Self::edit`] を適用したうえでインクリメンタルパースを行います。
    ///
    /// 前回の構文木が存在しない場合は通常の [`Self::parse`] にフォールバックし、
    /// テキスト内容が同一の場合は再パースをスキップして `true` を返します。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_modes::{SyntaxLang, TreeSitterEngine};
    ///
    /// let mut engine = TreeSitterEngine::new();
    /// assert!(engine.set_language(SyntaxLang::Rust));
    /// assert!(engine.parse("fn main() { let x = 1; }"));
    /// assert!(engine.parse_incremental("fn main() { let x = 42; }"));
    /// ```
    pub fn parse_incremental(&mut self, source_code: &str) -> bool {
        if self.current_lang.is_none() {
            return false;
        }
        if self.tree.is_none() {
            return self.parse(source_code);
        }
        if self.last_source == source_code {
            return true;
        }

        let old = self.last_source.as_str();
        let old_bytes = old.as_bytes();
        let new_bytes = source_code.as_bytes();

        // 先頭共通プレフィックスを探索し、双方の文字境界へ揃える
        let min_len = old_bytes.len().min(new_bytes.len());
        let mut start_byte = 0usize;
        while start_byte < min_len && old_bytes[start_byte] == new_bytes[start_byte] {
            start_byte += 1;
        }
        while start_byte > 0
            && (!old.is_char_boundary(start_byte) || !source_code.is_char_boundary(start_byte))
        {
            start_byte -= 1;
        }

        // 末尾共通サフィックスを探索し、双方の文字境界へ揃える
        let max_suffix = (old_bytes.len() - start_byte).min(new_bytes.len() - start_byte);
        let mut suffix = 0usize;
        while suffix < max_suffix
            && old_bytes[old_bytes.len() - 1 - suffix] == new_bytes[new_bytes.len() - 1 - suffix]
        {
            suffix += 1;
        }
        while suffix > 0
            && (!old.is_char_boundary(old_bytes.len() - suffix)
                || !source_code.is_char_boundary(new_bytes.len() - suffix))
        {
            suffix -= 1;
        }

        let old_end_byte = old_bytes.len() - suffix;
        let new_end_byte = new_bytes.len() - suffix;

        let start_point = Self::byte_offset_to_point(old, start_byte);
        let old_end_point = Self::byte_offset_to_point(old, old_end_byte);
        let new_end_point = Self::byte_offset_to_point(source_code, new_end_byte);

        self.edit(
            start_byte,
            old_end_byte,
            new_end_byte,
            start_point,
            old_end_point,
            new_end_point,
        );

        let new_tree = self.parser.parse(source_code, self.tree.as_ref());
        if let Some(tree) = new_tree {
            self.tree = Some(tree);
            self.last_source.clear();
            self.last_source.push_str(source_code);
            true
        } else {
            false
        }
    }

    /// テキスト内のバイトオフセットから `(row, col)` を計算します。
    fn byte_offset_to_point(text: &str, byte_offset: usize) -> (usize, usize) {
        let clamped = byte_offset.min(text.len());
        let prefix = &text[..clamped];
        let row = prefix.bytes().filter(|&b| b == b'\n').count();
        let col = prefix
            .rfind('\n')
            .map(|pos| clamped - (pos + 1))
            .unwrap_or(clamped);
        (row, col)
    }

    /// テキスト変更時のインクリメンタル編集（InputEdit）を構文木に適用します。
    ///
    /// # 引数
    /// * `start_byte` - 変更開始バイト位置
    /// * `old_end_byte` - 変更前の終了バイト位置
    /// * `new_end_byte` - 変更後の終了バイト位置
    /// * `start_point` - 変更開始行・列 (row, col)
    /// * `old_end_point` - 変更前の終了行・列 (row, col)
    /// * `new_end_point` - 変更後の終了行・列 (row, col)
    pub fn edit(
        &mut self,
        start_byte: usize,
        old_end_byte: usize,
        new_end_byte: usize,
        start_point: (usize, usize),
        old_end_point: (usize, usize),
        new_end_point: (usize, usize),
    ) {
        if let Some(ref mut tree) = self.tree {
            let edit = InputEdit {
                start_byte,
                old_end_byte,
                new_end_byte,
                start_position: Point {
                    row: start_point.0,
                    column: start_point.1,
                },
                old_end_position: Point {
                    row: old_end_point.0,
                    column: old_end_point.1,
                },
                new_end_position: Point {
                    row: new_end_point.0,
                    column: new_end_point.1,
                },
            };
            tree.edit(&edit);
        }
    }

    /// 現在の構文木が存在するかどうかを取得します。
    pub fn has_tree(&self) -> bool {
        self.tree.is_some()
    }

    /// ルート構文木ノードを取得します。
    pub fn root_node(&self) -> Option<Node<'_>> {
        self.tree.as_ref().map(|t| t.root_node())
    }

    /// 構文木全体の S 式（S-expression）文字列表現を取得します。
    pub fn to_sexp(&self) -> Option<String> {
        self.root_node().map(|r| r.to_sexp())
    }

    /// カーソル位置（行・列）にある最小の AST ノードを取得します。
    pub fn node_at_point(&self, line: usize, col: usize) -> Option<Node<'_>> {
        let tree = self.tree.as_ref()?;
        let point = Point {
            row: line,
            column: col,
        };
        tree.root_node().descendant_for_point_range(point, point)
    }

    /// 構文木ノードに基づくスマート選択拡大（Expand Selection）を実行します。
    ///
    /// カーソル位置の最小ノード（識別子など）から開始し、
    /// 呼び出すごとにより上位の親ノード（式、文、ブロック、関数全体）へ
    /// 選択範囲を段階的に拡大します。
    pub fn smart_expand_selection(
        &mut self,
        line: usize,
        col: usize,
        current_range: Option<AstSelectionRange>,
    ) -> Option<AstSelectionRange> {
        let tree = self.tree.as_ref()?;
        let root = tree.root_node();

        let new_range = match current_range {
            None => {
                // 初回: カーソル直下の最小ノードを選択
                let point = Point {
                    row: line,
                    column: col,
                };
                let leaf = root.descendant_for_point_range(point, point)?;
                let range = AstSelectionRange::from_node(&leaf);
                self.selection_history.clear();
                self.selection_history.push(range);
                range
            }
            Some(curr) => {
                // 拡大: 現在の選択範囲を包含する親ノードを探索
                let start_point = Point {
                    row: curr.start_line,
                    column: curr.start_col,
                };
                let end_point = Point {
                    row: curr.end_line,
                    column: curr.end_col,
                };

                let mut node = root.descendant_for_point_range(start_point, end_point)?;

                // 現在の範囲より確実に大きい親ノードが見つかるまで親を辿る
                while let Some(parent) = node.parent() {
                    let p_range = AstSelectionRange::from_node(&parent);
                    if p_range.start_byte < curr.start_byte || p_range.end_byte > curr.end_byte {
                        self.selection_history.push(curr);
                        return Some(p_range);
                    }
                    node = parent;
                }
                curr
            }
        };

        Some(new_range)
    }

    /// スマート選択縮小（Shrink Selection）を実行します。
    ///
    /// 拡大履歴スタックから直前の選択範囲を復元します。
    pub fn smart_shrink_selection(&mut self) -> Option<AstSelectionRange> {
        self.selection_history.pop()
    }
}

impl Default for TreeSitterEngine {
    fn default() -> Self {
        Self::new()
    }
}
