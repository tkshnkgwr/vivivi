//! ヘルプビューア（TUI / GUI 共通）向けの軽量 Markdown パーサーモジュール。
//!
//! 外部クレートを増やさず、オフラインヘルプ（`doc/help/*.md`）で使用される
//! 見出し・水平線・テーブル（`\|` エスケープ対応）・コードブロック・箇条書き・引用・
//! 太字・インラインコード・リンクを構造化ブロック（[`MdBlock`]）へ変換します。

/// Markdown のブロック要素。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MdBlock {
    /// 見出し（`#`〜`####`、`level` は 1..=4）
    Heading {
        /// 見出しレベル（1〜4）
        level: u8,
        /// 見出し内のインライン要素列
        spans: Vec<MdInline>,
    },
    /// 水平線（`---` / `***` / `___`）
    Rule,
    /// フェンスドコードブロック（```` ``` ````）
    CodeBlock {
        /// 言語ヒント（未指定時は空文字）
        lang: String,
        /// コード本文の各行
        lines: Vec<String>,
    },
    /// Markdown テーブル（ヘッダー行＋データ行群）
    Table {
        /// ヘッダーセル列（各セルはインライン要素列）
        headers: Vec<Vec<MdInline>>,
        /// データ行群（各行はセルの配列）
        rows: Vec<Vec<Vec<MdInline>>>,
    },
    /// 箇条書き／番号付きリスト項目
    ListItem {
        /// 先頭インデント階層（スペース2個で1段）
        indent: usize,
        /// リストマーカー（`"•"` または `"1."` 等）
        marker: String,
        /// 項目内のインライン要素列
        spans: Vec<MdInline>,
    },
    /// 引用行（`> ...`）
    Quote {
        /// 引用内のインライン要素列
        spans: Vec<MdInline>,
    },
    /// 通常段落行
    Paragraph {
        /// 段落内のインライン要素列
        spans: Vec<MdInline>,
    },
    /// 空行（ブロック間の余白）
    Blank,
}

/// Markdown のインライン装飾要素。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MdInline {
    /// 通常テキスト
    Text(String),
    /// 太字（`**...**`）
    Bold(String),
    /// インラインコード（`` `...` ``）
    Code(String),
    /// リンク（`[label](target)`）
    Link {
        /// 表示ラベル
        label: String,
        /// リンク先ターゲット
        target: String,
    },
}

impl MdInline {
    /// 装飾を除いたプレーンテキスト表現を返します（列幅計算等に利用）。
    pub fn plain_text(&self) -> &str {
        match self {
            Self::Text(s) | Self::Bold(s) | Self::Code(s) => s.as_str(),
            Self::Link { label, .. } => label.as_str(),
        }
    }
}

/// インライン要素列のプレーンテキスト表示幅（全角2・半角1）を算出します。
pub fn inlines_display_width(spans: &[MdInline]) -> usize {
    use unicode_width::UnicodeWidthStr;
    spans
        .iter()
        .map(|s| UnicodeWidthStr::width(s.plain_text()))
        .sum()
}

/// Markdown の行配列を構造化ブロック一覧（[`MdBlock`]）へ解析します。
///
/// # Examples
///
/// ```
/// use vivivi_app::tui::ui::markdown::{MdBlock, parse_markdown};
///
/// let lines = vec!["# タイトル".to_string(), "---".to_string(), "本文".to_string()];
/// let blocks = parse_markdown(&lines);
/// assert!(matches!(blocks[0], MdBlock::Heading { level: 1, .. }));
/// assert_eq!(blocks[1], MdBlock::Rule);
/// ```
pub fn parse_markdown(lines: &[String]) -> Vec<MdBlock> {
    let mut blocks = Vec::new();
    let len = lines.len();
    let mut i = 0;

    while i < len {
        let raw = lines[i].trim_end_matches('\r');
        let trimmed = raw.trim();

        // 1. 空行（連続空行は1つに圧縮）
        if trimmed.is_empty() {
            if !matches!(blocks.last(), None | Some(MdBlock::Blank)) {
                blocks.push(MdBlock::Blank);
            }
            i += 1;
            continue;
        }

        // 2. フェンスドコードブロック (```)
        if let Some(rest) = trimmed.strip_prefix("```") {
            let lang = rest.trim().to_string();
            let mut code_lines = Vec::new();
            i += 1;
            while i < len {
                let code_raw = lines[i].trim_end_matches('\r');
                if code_raw.trim().starts_with("```") {
                    i += 1;
                    break;
                }
                code_lines.push(code_raw.to_string());
                i += 1;
            }
            blocks.push(MdBlock::CodeBlock {
                lang,
                lines: code_lines,
            });
            continue;
        }

        // 3. 水平線 (---, ***, ___)
        if is_horizontal_rule(trimmed) {
            blocks.push(MdBlock::Rule);
            i += 1;
            continue;
        }

        // 4. 見出し (# 〜 ####)
        if let Some((level, heading_text)) = parse_heading(trimmed) {
            blocks.push(MdBlock::Heading {
                level,
                spans: parse_inlines(heading_text),
            });
            i += 1;
            continue;
        }

        // 5. テーブル（ヘッダー行 + セパレータ行 + データ行群）
        if trimmed.starts_with('|')
            && i + 1 < len
            && is_table_separator(lines[i + 1].trim_end_matches('\r').trim())
        {
            let header_cells = split_table_cells(trimmed);
            let col_count = header_cells.len();
            let headers = header_cells
                .into_iter()
                .map(|c| parse_inlines(&c))
                .collect();
            i += 2; // ヘッダー行とセパレータ行を消費

            let mut rows = Vec::new();
            while i < len {
                let row_raw = lines[i].trim_end_matches('\r').trim();
                if !row_raw.starts_with('|') || is_table_separator(row_raw) {
                    break;
                }
                let mut cells = split_table_cells(row_raw);
                cells.resize(col_count, String::new());
                rows.push(cells.into_iter().map(|c| parse_inlines(&c)).collect());
                i += 1;
            }

            blocks.push(MdBlock::Table { headers, rows });
            continue;
        }

        // 6. 引用行 (> ...)
        if let Some(rest) = trimmed.strip_prefix('>') {
            let body = rest.strip_prefix(' ').unwrap_or(rest);
            blocks.push(MdBlock::Quote {
                spans: parse_inlines(body),
            });
            i += 1;
            continue;
        }

        // 7. 箇条書き・番号付きリスト
        if let Some((indent, marker, body)) = parse_list_item(raw) {
            blocks.push(MdBlock::ListItem {
                indent,
                marker,
                spans: parse_inlines(body),
            });
            i += 1;
            continue;
        }

        // 8. 通常段落
        blocks.push(MdBlock::Paragraph {
            spans: parse_inlines(trimmed),
        });
        i += 1;
    }

    if matches!(blocks.last(), Some(MdBlock::Blank)) {
        blocks.pop();
    }

    blocks
}

fn is_horizontal_rule(trimmed: &str) -> bool {
    let bytes = trimmed.as_bytes();
    if bytes.len() < 3 {
        return false;
    }
    let first = bytes[0];
    if !matches!(first, b'-' | b'*' | b'_') {
        return false;
    }
    let mut count = 0usize;
    for &b in bytes {
        if b == first {
            count += 1;
        } else if b != b' ' {
            return false;
        }
    }
    count >= 3
}

fn parse_heading(trimmed: &str) -> Option<(u8, &str)> {
    let hashes = trimmed.bytes().take_while(|&b| b == b'#').count();
    if (1..=4).contains(&hashes) {
        let rest = &trimmed[hashes..];
        if let Some(title) = rest.strip_prefix(' ') {
            return Some((hashes as u8, title.trim()));
        }
    }
    None
}

fn is_table_separator(trimmed: &str) -> bool {
    if !trimmed.starts_with('|') || !trimmed.contains('-') {
        return false;
    }
    trimmed
        .chars()
        .all(|c| matches!(c, '|' | '-' | ':' | ' ' | '\t'))
}

/// パイプ区切りの Markdown テーブル行をセル配列へ分割します（`\|` エスケープ対応）。
fn split_table_cells(trimmed: &str) -> Vec<String> {
    let inner = trimmed.strip_prefix('|').unwrap_or(trimmed);
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    let mut cells = Vec::new();
    let mut current = String::new();
    let mut chars = inner.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '\\' && chars.peek() == Some(&'|') {
            chars.next();
            current.push('|');
        } else if ch == '|' {
            cells.push(current.trim().to_string());
            current.clear();
        } else {
            current.push(ch);
        }
    }
    cells.push(current.trim().to_string());
    cells
}

fn parse_list_item(raw: &str) -> Option<(usize, String, &str)> {
    let leading_spaces = raw.bytes().take_while(|&b| b == b' ').count();
    let rest = &raw[leading_spaces..];
    let indent = leading_spaces / 2;

    if let Some(body) = rest
        .strip_prefix("- ")
        .or_else(|| rest.strip_prefix("* "))
        .or_else(|| rest.strip_prefix("+ "))
    {
        return Some((indent, "•".to_string(), body.trim()));
    }

    // 番号付きリスト (例: "1. 項目")
    let digits = rest.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits > 0 {
        let after_digits = &rest[digits..];
        if let Some(body) = after_digits.strip_prefix(". ") {
            return Some((indent, format!("{}.", &rest[..digits]), body.trim()));
        }
    }

    None
}

/// 1行内のインライン Markdown 装飾（`` `code` ``、`**bold**`、`[label](url)`）を解析します。
///
/// # Examples
///
/// ```
/// use vivivi_app::tui::ui::markdown::{MdInline, parse_inlines};
///
/// let spans = parse_inlines("**太字**と`コード`");
/// assert_eq!(
///     spans,
///     vec![
///         MdInline::Bold("太字".to_string()),
///         MdInline::Text("と".to_string()),
///         MdInline::Code("コード".to_string()),
///     ]
/// );
/// ```
pub fn parse_inlines(text: &str) -> Vec<MdInline> {
    let mut result = Vec::new();
    let mut buf = String::new();
    let chars: Vec<char> = text.chars().collect();
    let len = chars.len();
    let mut i = 0;

    let flush_text = |buf: &mut String, out: &mut Vec<MdInline>| {
        if !buf.is_empty() {
            out.push(MdInline::Text(std::mem::take(buf)));
        }
    };

    while i < len {
        // 1. インラインコード (`...`)
        if chars[i] == '`'
            && let Some(end) = ((i + 1)..len).find(|&j| chars[j] == '`')
        {
            flush_text(&mut buf, &mut result);
            let code: String = chars[(i + 1)..end].iter().collect();
            result.push(MdInline::Code(code));
            i = end + 1;
            continue;
        }

        // 2. 太字 (**...**)
        if chars[i] == '*'
            && i + 1 < len
            && chars[i + 1] == '*'
            && let Some(end) =
                ((i + 2)..len.saturating_sub(1)).find(|&j| chars[j] == '*' && chars[j + 1] == '*')
        {
            flush_text(&mut buf, &mut result);
            let bold: String = chars[(i + 2)..end].iter().collect();
            result.push(MdInline::Bold(bold));
            i = end + 2;
            continue;
        }

        // 3. リンク ([label](target))
        if chars[i] == '['
            && let Some(close_bracket) = ((i + 1)..len).find(|&j| chars[j] == ']')
            && close_bracket + 1 < len
            && chars[close_bracket + 1] == '('
            && let Some(close_paren) = ((close_bracket + 2)..len).find(|&j| chars[j] == ')')
        {
            flush_text(&mut buf, &mut result);
            let label: String = chars[(i + 1)..close_bracket].iter().collect();
            let target: String = chars[(close_bracket + 2)..close_paren].iter().collect();
            result.push(MdInline::Link { label, target });
            i = close_paren + 1;
            continue;
        }

        buf.push(chars[i]);
        i += 1;
    }

    flush_text(&mut buf, &mut result);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_markdown_table_with_escaped_pipe_and_code() {
        let lines: Vec<String> = vec![
            "# 基本操作",
            "---",
            "| モード | カーソル | 説明 |",
            "| :----- | :------: | :--- |",
            "| **Insert** | 縦線 (\\|) | `i` で開始 |",
            "```rust",
            "# not a heading",
            "```",
            "- [リンク](basic.md): テスト",
        ]
        .into_iter()
        .map(String::from)
        .collect();

        let blocks = parse_markdown(&lines);
        assert!(matches!(blocks[0], MdBlock::Heading { level: 1, .. }));
        assert_eq!(blocks[1], MdBlock::Rule);
        match &blocks[2] {
            MdBlock::Table { headers, rows } => {
                assert_eq!(headers.len(), 3);
                assert_eq!(rows.len(), 1);
                assert_eq!(rows[0][0], vec![MdInline::Bold("Insert".to_string())]);
                assert_eq!(rows[0][1], vec![MdInline::Text("縦線 (|)".to_string())]);
                assert_eq!(
                    rows[0][2],
                    vec![
                        MdInline::Code("i".to_string()),
                        MdInline::Text(" で開始".to_string())
                    ]
                );
            }
            other => panic!("Table expected, got {other:?}"),
        }
        assert_eq!(
            blocks[3],
            MdBlock::CodeBlock {
                lang: "rust".to_string(),
                lines: vec!["# not a heading".to_string()],
            }
        );
        match &blocks[4] {
            MdBlock::ListItem { marker, spans, .. } => {
                assert_eq!(marker, "•");
                assert_eq!(
                    spans[0],
                    MdInline::Link {
                        label: "リンク".to_string(),
                        target: "basic.md".to_string(),
                    }
                );
            }
            other => panic!("ListItem expected, got {other:?}"),
        }
    }
}
