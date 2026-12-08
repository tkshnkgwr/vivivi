//! 印刷・日本語対応 PDF 出力・OS 印刷ダイアログ連携エンジン。
//!
//! 用紙サイズ（A4/B5/Letter）・向き（縦/横）・余白・ヘッダー/フッター・
//! カラー構文ハイライト付き印刷用 HTML 生成、ヘッドレスブラウザ（Edge/Chrome）による
//! 日本語フォント埋め込み PDF 出力、および OS ネイティブ印刷ダイアログ起動を提供します。

use std::path::{Path, PathBuf};
use std::process::Command;

use vivivi_modes::syntax::{SyntaxLang, TokenType, tokenize_line};

/// 印刷用紙サイズ。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PaperSize {
    /// A4 (210 × 297 mm)
    #[default]
    A4,
    /// B5 (176 × 250 mm)
    B5,
    /// US Letter (215.9 × 279.4 mm)
    Letter,
}

impl PaperSize {
    /// 表示用ラベルを返します。
    pub const fn label(self) -> &'static str {
        match self {
            Self::A4 => "A4",
            Self::B5 => "B5",
            Self::Letter => "Letter",
        }
    }

    /// CSS `@page` 用のサイズ指定文字列を返します。
    pub const fn css_size(self) -> &'static str {
        match self {
            Self::A4 => "A4",
            Self::B5 => "B5",
            Self::Letter => "letter",
        }
    }
}

/// 用紙の向き。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PaperOrientation {
    /// 縦向き
    #[default]
    Portrait,
    /// 横向き
    Landscape,
}

impl PaperOrientation {
    /// 表示用ラベルを返します。
    pub const fn label(self) -> &'static str {
        match self {
            Self::Portrait => "縦",
            Self::Landscape => "横",
        }
    }

    /// CSS `@page` 用の向き指定文字列を返します。
    pub const fn css_value(self) -> &'static str {
        match self {
            Self::Portrait => "portrait",
            Self::Landscape => "landscape",
        }
    }
}

/// 印刷余白プリセット。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PrintMargin {
    /// 狭め (10mm)
    Narrow,
    /// 標準 (15mm)
    #[default]
    Normal,
    /// 広め (25mm)
    Wide,
}

impl PrintMargin {
    /// 表示用ラベルを返します。
    pub const fn label(self) -> &'static str {
        match self {
            Self::Narrow => "狭め (10mm)",
            Self::Normal => "標準 (15mm)",
            Self::Wide => "広め (25mm)",
        }
    }

    /// CSS `@page` 用の余白指定文字列を返します。
    pub const fn css_value(self) -> &'static str {
        match self {
            Self::Narrow => "10mm",
            Self::Normal => "15mm",
            Self::Wide => "25mm",
        }
    }
}

/// 本格印刷・PDF 出力オプション。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrintOptions {
    /// 用紙サイズ
    pub paper_size: PaperSize,
    /// 用紙の向き（縦/横）
    pub orientation: PaperOrientation,
    /// 余白プリセット
    pub margin: PrintMargin,
    /// ヘッダー（ファイル名・日時）を表示するか
    pub show_header: bool,
    /// フッター（ページ情報）を表示するか
    pub show_footer: bool,
    /// 行番号を表示するか
    pub show_line_numbers: bool,
    /// カラー構文ハイライトを有効にするか（false の場合はモノクロ）
    pub color_syntax: bool,
}

impl Default for PrintOptions {
    fn default() -> Self {
        Self {
            paper_size: PaperSize::A4,
            orientation: PaperOrientation::Portrait,
            margin: PrintMargin::Normal,
            show_header: true,
            show_footer: true,
            show_line_numbers: true,
            color_syntax: true,
        }
    }
}

/// HTML エスケープを行います。
fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

/// 白背景印刷向けに視認性の高い構文トークン色（CSS カラーコード）を返します。
fn print_token_color(kind: TokenType) -> Option<&'static str> {
    match kind {
        TokenType::Keyword => Some("#0033b3"),
        TokenType::Type => Some("#00627a"),
        TokenType::StringLiteral => Some("#067d17"),
        TokenType::Comment => Some("#707880"),
        TokenType::Number => Some("#1750eb"),
        TokenType::Punctuation => Some("#5a5a5a"),
        TokenType::Text => None,
    }
}

/// 印刷・PDF 出力用の自己完結型 HTML ドキュメントを生成します。
///
/// `auto_print` を `true` にすると、ブラウザで開いた直後に OS ネイティブの
/// 印刷ダイアログ（`window.print()`）を自動で呼び出します。
pub fn generate_print_html(
    content: &str,
    doc_name: &str,
    date_str: &str,
    language: SyntaxLang,
    options: &PrintOptions,
    auto_print: bool,
) -> String {
    let page_size = options.paper_size.css_size();
    let orientation = options.orientation.css_value();
    let margin = options.margin.css_value();
    let escaped_doc = escape_html(doc_name);
    let escaped_date = escape_html(date_str);

    let mut body_rows = String::new();
    let lines: Vec<&str> = if content.is_empty() {
        vec![""]
    } else {
        content.lines().collect()
    };

    for (idx, line) in lines.iter().enumerate() {
        let line_no = idx + 1;
        let line_html = if options.color_syntax && language != SyntaxLang::PlainText {
            let tokens = tokenize_line(line, language);
            let mut rendered = String::new();
            for tok in tokens {
                let seg = escape_html(&tok.text);
                if let Some(color) = print_token_color(tok.token_type) {
                    rendered.push_str(&format!("<span style=\"color:{color}\">{seg}</span>"));
                } else {
                    rendered.push_str(&seg);
                }
            }
            if rendered.is_empty() {
                "&nbsp;".to_string()
            } else {
                rendered
            }
        } else if line.is_empty() {
            "&nbsp;".to_string()
        } else {
            escape_html(line)
        };

        if options.show_line_numbers {
            body_rows.push_str(&format!(
                "<tr><td class=\"ln\">{line_no}</td><td class=\"code\">{line_html}</td></tr>\n"
            ));
        } else {
            body_rows.push_str(&format!(
                "<tr><td class=\"code\">{line_html}</td></tr>\n"
            ));
        }
    }

    let header_block = if options.show_header {
        format!(
            "<header class=\"doc-header\"><span class=\"doc-title\">{escaped_doc}</span><span class=\"doc-date\">{escaped_date}</span></header>"
        )
    } else {
        String::new()
    };

    let footer_block = if options.show_footer {
        format!(
            "<footer class=\"doc-footer\"><span>{escaped_doc}</span><span>vivivi print ({page_size} / {orientation})</span></footer>"
        )
    } else {
        String::new()
    };

    let auto_print_script = if auto_print {
        "<script>window.addEventListener('load', function() { setTimeout(function() { window.print(); }, 150); });</script>"
    } else {
        ""
    };

    format!(
        r#"<!DOCTYPE html>
<html lang="ja">
<head>
<meta charset="UTF-8">
<title>{escaped_doc} - vivivi Print</title>
<style>
@page {{
    size: {page_size} {orientation};
    margin: {margin};
}}
* {{ box-sizing: border-box; }}
body {{
    margin: 0;
    padding: 0;
    background: #ffffff;
    color: #1f2328;
    font-family: "PlemolJP Console", "BIZ UDゴシック", "Yu Gothic", "Meiryo", monospace;
    font-size: 9.5pt;
    line-height: 1.45;
}}
.doc-header {{
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    border-bottom: 1px solid #d0d7de;
    padding-bottom: 4px;
    margin-bottom: 10px;
    font-size: 8.5pt;
    color: #57606a;
}}
.doc-title {{ font-weight: 700; color: #1f2328; }}
.doc-footer {{
    display: flex;
    justify-content: space-between;
    border-top: 1px solid #d0d7de;
    padding-top: 4px;
    margin-top: 12px;
    font-size: 8pt;
    color: #57606a;
}}
table.code-table {{
    width: 100%;
    border-collapse: collapse;
    table-layout: fixed;
}}
td.ln {{
    width: 44px;
    padding: 0 8px 0 0;
    text-align: right;
    vertical-align: top;
    color: #8c959f;
    border-right: 1px solid #eaeef2;
    user-select: none;
    white-space: nowrap;
}}
td.code {{
    padding: 0 0 0 8px;
    white-space: pre-wrap;
    word-break: break-all;
    vertical-align: top;
}}
</style>
{auto_print_script}
</head>
<body>
{header_block}
<table class="code-table">
<tbody>
{body_rows}
</tbody>
</table>
{footer_block}
</body>
</html>
"#
    )
}

/// ヘッドレス PDF 生成に利用可能なブラウザ実行ファイル（Edge / Chrome）を探索します。
fn find_headless_browser() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        let candidates = [
            r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
            r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
            r"C:\Program Files\Google\Chrome\Application\chrome.exe",
            r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
        ];
        for c in candidates {
            let p = PathBuf::from(c);
            if p.is_file() {
                return Some(p);
            }
        }
        None
    }
    #[cfg(not(windows))]
    {
        for bin in ["google-chrome", "chromium", "chromium-browser", "microsoft-edge"] {
            if Command::new("which")
                .arg(bin)
                .output()
                .is_ok_and(|o| o.status.success())
            {
                return Some(PathBuf::from(bin));
            }
        }
        None
    }
}

/// 印刷用 HTML からヘッドレスブラウザ（Edge / Chrome）を用いて
/// 日本語フォント埋め込み・カラー構文ハイライト付き PDF を出力します。
///
/// ブラウザが利用できない環境では `Ok(false)` を返し、呼び出し側で内蔵 PDF 出力へフォールバックできます。
pub fn try_export_rich_pdf(html: &str, output_path: &Path) -> Result<bool, String> {
    let Some(browser) = find_headless_browser() else {
        return Ok(false);
    };

    let temp_html = std::env::temp_dir().join(format!(
        "vivivi_pdf_src_{}.html",
        std::process::id()
    ));
    std::fs::write(&temp_html, html)
        .map_err(|e| format!("一時HTMLファイルの書き出しに失敗しました: {e}"))?;

    let abs_out = if output_path.is_absolute() {
        output_path.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(output_path)
    };
    if let Some(parent) = abs_out.parent()
        && !parent.as_os_str().is_empty()
    {
        let _ = std::fs::create_dir_all(parent);
    }

    let file_url = format!(
        "file:///{}",
        temp_html.to_string_lossy().replace('\\', "/")
    );
    let pdf_arg = format!("--print-to-pdf={}", abs_out.display());

    let status = Command::new(&browser)
        .args([
            "--headless=new",
            "--disable-gpu",
            "--no-pdf-header-footer",
            &pdf_arg,
            &file_url,
        ])
        .status();

    let _ = std::fs::remove_file(&temp_html);

    match status {
        Ok(s) if s.success() && abs_out.is_file() => Ok(true),
        _ => Ok(false),
    }
}

/// 印刷用 HTML を一時ファイルへ書き出し、OS 既定ブラウザで開いて
/// OS ネイティブの印刷ダイアログを起動します。
pub fn open_os_print_dialog(html: &str) -> Result<PathBuf, String> {
    let temp_html = std::env::temp_dir().join(format!(
        "vivivi_print_{}.html",
        std::process::id()
    ));
    std::fs::write(&temp_html, html)
        .map_err(|e| format!("印刷用HTMLの書き出しに失敗しました: {e}"))?;

    #[cfg(windows)]
    {
        Command::new("cmd")
            .args(["/C", "start", "", &temp_html.to_string_lossy()])
            .spawn()
            .map_err(|e| format!("OS 印刷ダイアログの起動に失敗しました: {e}"))?;
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(&temp_html)
            .spawn()
            .map_err(|e| format!("OS 印刷ダイアログの起動に失敗しました: {e}"))?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        Command::new("xdg-open")
            .arg(&temp_html)
            .spawn()
            .map_err(|e| format!("OS 印刷ダイアログの起動に失敗しました: {e}"))?;
    }

    Ok(temp_html)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_print_html_includes_page_rules_and_syntax_colors() {
        let opts = PrintOptions {
            paper_size: PaperSize::B5,
            orientation: PaperOrientation::Landscape,
            margin: PrintMargin::Narrow,
            show_header: true,
            show_footer: true,
            show_line_numbers: true,
            color_syntax: true,
        };
        let html = generate_print_html(
            "fn main() {\n    println!(\"こんにちは\");\n}",
            "main.rs",
            "2026-12-08",
            SyntaxLang::Rust,
            &opts,
            true,
        );
        assert!(html.contains("size: B5 landscape;"));
        assert!(html.contains("margin: 10mm;"));
        assert!(html.contains("main.rs"));
        assert!(html.contains("こんにちは"));
        assert!(html.contains("window.print()"));
        assert!(html.contains("<span style=\"color:"));
    }
}
