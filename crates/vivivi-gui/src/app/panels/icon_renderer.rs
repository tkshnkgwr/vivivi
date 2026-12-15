//! サイドバー・タブバー共通の 9 テーマ対応ベクターファイルアイコン描画モジュール。
//!
//! 外部画像や SVG 依存を増やさず、`egui::Painter` で高 DPI 環境でもくっきり表示される
//! 9 種類のアイコンテーマ（Emoji / Catppuccin / Tabler / Phosphor / Lucide /
//! Material / Seti / Symbols / VSCode）を即時切り替え描画します。

use std::path::Path;

use eframe::egui;
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Stroke, Vec2};
use vivivi_app::config::IconTheme;

use crate::theme::GuiPalette;

/// ファイルパスから分類されるアイコン種別。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FileIconKind {
    /// 閉じたフォルダ
    FolderClosed,
    /// 展開中のフォルダ
    FolderOpen,
    /// Rust (`*.rs`)
    Rust,
    /// Cargo / TOML / 設定 (`Cargo.toml`, `*.toml`, `*.ini`, `*.env`)
    Toml,
    /// TypeScript (`*.ts`, `*.tsx`)
    TypeScript,
    /// JavaScript (`*.js`, `*.jsx`)
    JavaScript,
    /// Python (`*.py`)
    Python,
    /// Go (`*.go`)
    Go,
    /// HTML / XML (`*.html`, `*.xml`, `*.svg`)
    Html,
    /// CSS / SCSS (`*.css`, `*.scss`)
    Css,
    /// Shell / PowerShell / Batch (`*.sh`, `*.ps1`, `*.bat`)
    Shell,
    /// JSON (`*.json`)
    Json,
    /// YAML (`*.yml`, `*.yaml`)
    Yaml,
    /// Markdown (`*.md`, `README*`)
    Markdown,
    /// CSV / TSV (`*.csv`, `*.tsv`)
    Csv,
    /// Docker (`Dockerfile`)
    Docker,
    /// Git 関連 (`.gitignore`, `.gitattributes`)
    Git,
    /// C / C++ (`*.c`, `*.cpp`, `*.h`)
    C,
    /// Java / Kotlin (`*.java`, `*.kt`)
    Java,
    /// Ruby (`*.rb`)
    Ruby,
    /// 画像 (`*.png`, `*.jpg`, `*.webp`, ...)
    Image,
    /// アーカイブ (`*.zip`, `*.tar`, `*.gz`, ...)
    Archive,
    /// PDF (`*.pdf`)
    Pdf,
    /// バイナリ / 実行ファイル (`*.exe`, `*.dll`, ...)
    Binary,
    /// 汎用テキスト／その他ファイル
    Default,
}

/// パスとディレクトリ属性から [`FileIconKind`] を判定します。
pub(crate) fn classify_file_icon(path: &Path, is_dir: bool, is_expanded: bool) -> FileIconKind {
    if is_dir {
        return if is_expanded {
            FileIconKind::FolderOpen
        } else {
            FileIconKind::FolderClosed
        };
    }

    if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
        match name.to_ascii_lowercase().as_str() {
            "cargo.toml" | "cargo.lock" => return FileIconKind::Toml,
            "dockerfile" => return FileIconKind::Docker,
            ".gitignore" | ".gitattributes" | ".gitmodules" => return FileIconKind::Git,
            "readme" | "readme.md" | "readme.txt" => return FileIconKind::Markdown,
            _ => {}
        }
    }

    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .as_deref()
    {
        Some("rs") => FileIconKind::Rust,
        Some("ts" | "mts" | "cts" | "tsx") => FileIconKind::TypeScript,
        Some("js" | "mjs" | "cjs" | "jsx") => FileIconKind::JavaScript,
        Some("py" | "pyw" | "pyi") => FileIconKind::Python,
        Some("go") => FileIconKind::Go,
        Some("html" | "htm" | "xml" | "svg") => FileIconKind::Html,
        Some("css" | "scss" | "sass" | "less") => FileIconKind::Css,
        Some("sh" | "bash" | "zsh" | "fish" | "ps1" | "psm1" | "bat" | "cmd") => {
            FileIconKind::Shell
        }
        Some("json" | "jsonc" | "json5") => FileIconKind::Json,
        Some("toml" | "ini" | "cfg" | "conf" | "env") => FileIconKind::Toml,
        Some("yml" | "yaml") => FileIconKind::Yaml,
        Some("md" | "markdown" | "mdx") => FileIconKind::Markdown,
        Some("csv" | "tsv") => FileIconKind::Csv,
        Some("c" | "h" | "cpp" | "cc" | "cxx" | "hpp" | "hxx") => FileIconKind::C,
        Some("java" | "kt" | "kts") => FileIconKind::Java,
        Some("rb") => FileIconKind::Ruby,
        Some("png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "ico") => FileIconKind::Image,
        Some("zip" | "tar" | "gz" | "xz" | "7z" | "rar") => FileIconKind::Archive,
        Some("pdf") => FileIconKind::Pdf,
        Some("exe" | "dll" | "so" | "dylib" | "bin") => FileIconKind::Binary,
        _ => FileIconKind::Default,
    }
}

/// テーマ別カラーを解決します。
fn icon_color(kind: FileIconKind, theme: IconTheme, pal: &GuiPalette) -> Color32 {
    if theme == IconTheme::Lucide {
        return match kind {
            FileIconKind::FolderClosed | FileIconKind::FolderOpen => pal.fg_text,
            _ => pal.fg_dimmed,
        };
    }

    match theme {
        IconTheme::Catppuccin => match kind {
            FileIconKind::FolderClosed | FileIconKind::FolderOpen | FileIconKind::Shell => {
                Color32::from_rgb(166, 227, 161) // Green
            }
            FileIconKind::Rust | FileIconKind::Archive => Color32::from_rgb(250, 179, 135), // Peach
            FileIconKind::TypeScript | FileIconKind::Docker => Color32::from_rgb(116, 199, 236), // Sapphire
            FileIconKind::JavaScript | FileIconKind::Json => Color32::from_rgb(249, 226, 175), // Yellow
            FileIconKind::Python | FileIconKind::Markdown | FileIconKind::C => {
                Color32::from_rgb(137, 180, 250) // Blue
            }
            FileIconKind::Go | FileIconKind::Csv => Color32::from_rgb(148, 226, 213), // Teal
            FileIconKind::Html
            | FileIconKind::Yaml
            | FileIconKind::Git
            | FileIconKind::Ruby
            | FileIconKind::Pdf => {
                Color32::from_rgb(243, 139, 168) // Red
            }
            FileIconKind::Css | FileIconKind::Image | FileIconKind::Binary => {
                Color32::from_rgb(203, 166, 247) // Mauve
            }
            FileIconKind::Java => Color32::from_rgb(245, 194, 231), // Pink
            FileIconKind::Toml | FileIconKind::Default => Color32::from_rgb(186, 194, 222), // Subtext1
        },
        IconTheme::Tabler => match kind {
            FileIconKind::FolderClosed | FileIconKind::FolderOpen => {
                Color32::from_rgb(96, 165, 250)
            }
            FileIconKind::Rust | FileIconKind::Java | FileIconKind::Archive => {
                Color32::from_rgb(251, 146, 60)
            }
            FileIconKind::TypeScript | FileIconKind::Python | FileIconKind::C => {
                Color32::from_rgb(96, 165, 250)
            }
            FileIconKind::JavaScript | FileIconKind::Json => Color32::from_rgb(251, 191, 36),
            FileIconKind::Markdown | FileIconKind::Docker | FileIconKind::Go => {
                Color32::from_rgb(56, 189, 248)
            }
            FileIconKind::Shell | FileIconKind::Csv => Color32::from_rgb(74, 222, 128),
            FileIconKind::Git
            | FileIconKind::Html
            | FileIconKind::Yaml
            | FileIconKind::Ruby
            | FileIconKind::Pdf => Color32::from_rgb(248, 113, 113),
            FileIconKind::Css | FileIconKind::Image | FileIconKind::Binary => {
                Color32::from_rgb(192, 132, 252)
            }
            FileIconKind::Toml | FileIconKind::Default => Color32::from_rgb(148, 163, 184),
        },
        IconTheme::Phosphor => match kind {
            FileIconKind::FolderClosed | FileIconKind::FolderOpen => {
                Color32::from_rgb(167, 139, 250)
            }
            FileIconKind::Rust | FileIconKind::Archive => Color32::from_rgb(251, 146, 60),
            FileIconKind::TypeScript | FileIconKind::Python | FileIconKind::C => {
                Color32::from_rgb(96, 165, 250)
            }
            FileIconKind::JavaScript | FileIconKind::Json => Color32::from_rgb(250, 204, 21),
            FileIconKind::Markdown | FileIconKind::Docker | FileIconKind::Go => {
                Color32::from_rgb(56, 189, 248)
            }
            FileIconKind::Shell | FileIconKind::Csv => Color32::from_rgb(52, 211, 153),
            FileIconKind::Git | FileIconKind::Ruby | FileIconKind::Yaml | FileIconKind::Pdf => {
                Color32::from_rgb(244, 114, 182)
            }
            FileIconKind::Html | FileIconKind::Java => Color32::from_rgb(251, 113, 133),
            FileIconKind::Css | FileIconKind::Image | FileIconKind::Binary => {
                Color32::from_rgb(192, 132, 252)
            }
            FileIconKind::Toml | FileIconKind::Default => Color32::from_rgb(203, 213, 225),
        },
        IconTheme::Material => match kind {
            FileIconKind::FolderClosed | FileIconKind::FolderOpen => Color32::from_rgb(76, 175, 80),
            FileIconKind::Rust | FileIconKind::Html => Color32::from_rgb(255, 112, 67),
            FileIconKind::TypeScript | FileIconKind::Python => Color32::from_rgb(25, 118, 210),
            FileIconKind::JavaScript | FileIconKind::Json => Color32::from_rgb(251, 192, 45),
            FileIconKind::Markdown | FileIconKind::Docker | FileIconKind::Go => {
                Color32::from_rgb(66, 165, 245)
            }
            FileIconKind::Shell | FileIconKind::Csv => Color32::from_rgb(102, 187, 106),
            FileIconKind::Git | FileIconKind::Ruby | FileIconKind::Pdf => {
                Color32::from_rgb(244, 81, 30)
            }
            FileIconKind::Css | FileIconKind::Image => Color32::from_rgb(171, 71, 188),
            FileIconKind::Yaml | FileIconKind::Java => Color32::from_rgb(239, 83, 80),
            FileIconKind::C | FileIconKind::Binary => Color32::from_rgb(92, 107, 192),
            FileIconKind::Archive => Color32::from_rgb(141, 110, 99),
            FileIconKind::Toml | FileIconKind::Default => Color32::from_rgb(120, 144, 156),
        },
        IconTheme::Seti => match kind {
            FileIconKind::FolderClosed | FileIconKind::FolderOpen => {
                Color32::from_rgb(143, 163, 173)
            }
            FileIconKind::Rust | FileIconKind::Html => Color32::from_rgb(204, 102, 51),
            FileIconKind::TypeScript
            | FileIconKind::Markdown
            | FileIconKind::Go
            | FileIconKind::Docker => Color32::from_rgb(81, 154, 186),
            FileIconKind::JavaScript | FileIconKind::Json => Color32::from_rgb(203, 203, 65),
            FileIconKind::Python | FileIconKind::Shell | FileIconKind::Csv => {
                Color32::from_rgb(141, 193, 73)
            }
            FileIconKind::Toml | FileIconKind::Css | FileIconKind::Image => {
                Color32::from_rgb(160, 116, 196)
            }
            FileIconKind::Git | FileIconKind::Ruby | FileIconKind::Pdf | FileIconKind::Yaml => {
                Color32::from_rgb(204, 62, 68)
            }
            FileIconKind::C
            | FileIconKind::Java
            | FileIconKind::Archive
            | FileIconKind::Binary
            | FileIconKind::Default => Color32::from_rgb(109, 128, 134),
        },
        IconTheme::Symbols => match kind {
            FileIconKind::FolderClosed | FileIconKind::FolderOpen => {
                Color32::from_rgb(86, 156, 214)
            }
            FileIconKind::Rust | FileIconKind::Archive => Color32::from_rgb(249, 115, 22),
            FileIconKind::TypeScript | FileIconKind::Python | FileIconKind::C => {
                Color32::from_rgb(59, 130, 246)
            }
            FileIconKind::JavaScript | FileIconKind::Json => Color32::from_rgb(250, 204, 21),
            FileIconKind::Markdown | FileIconKind::Go | FileIconKind::Docker => {
                Color32::from_rgb(56, 189, 248)
            }
            FileIconKind::Shell | FileIconKind::Csv => Color32::from_rgb(34, 197, 94),
            FileIconKind::Git
            | FileIconKind::Html
            | FileIconKind::Yaml
            | FileIconKind::Ruby
            | FileIconKind::Pdf => Color32::from_rgb(251, 113, 133),
            FileIconKind::Css | FileIconKind::Image | FileIconKind::Binary => {
                Color32::from_rgb(168, 85, 247)
            }
            FileIconKind::Java => Color32::from_rgb(244, 63, 94),
            FileIconKind::Toml | FileIconKind::Default => Color32::from_rgb(100, 116, 139),
        },
        IconTheme::Vscode => match kind {
            FileIconKind::FolderClosed | FileIconKind::FolderOpen => {
                Color32::from_rgb(217, 160, 91)
            }
            FileIconKind::Rust => Color32::from_rgb(222, 165, 132),
            FileIconKind::TypeScript => Color32::from_rgb(49, 120, 198),
            FileIconKind::JavaScript | FileIconKind::Json => Color32::from_rgb(245, 222, 25),
            FileIconKind::Python => Color32::from_rgb(55, 118, 171),
            FileIconKind::Markdown => Color32::from_rgb(8, 63, 161),
            FileIconKind::Toml => Color32::from_rgb(156, 66, 33),
            FileIconKind::Git | FileIconKind::Html | FileIconKind::Pdf => {
                Color32::from_rgb(240, 80, 50)
            }
            FileIconKind::Css | FileIconKind::Image => Color32::from_rgb(66, 165, 245),
            FileIconKind::Shell | FileIconKind::Csv => Color32::from_rgb(78, 170, 37),
            FileIconKind::Go | FileIconKind::Docker => Color32::from_rgb(0, 173, 216),
            FileIconKind::Yaml | FileIconKind::Ruby | FileIconKind::Java => {
                Color32::from_rgb(204, 52, 45)
            }
            FileIconKind::C
            | FileIconKind::Archive
            | FileIconKind::Binary
            | FileIconKind::Default => Color32::from_rgb(144, 164, 174),
        },
        IconTheme::Emoji | IconTheme::Lucide => pal.fg_dimmed,
    }
}

/// ファイル種別の短縮グリフ（バッジ内部文字）を返します。
fn short_glyph(kind: FileIconKind) -> &'static str {
    match kind {
        FileIconKind::Rust => "R",
        FileIconKind::TypeScript => "TS",
        FileIconKind::JavaScript => "JS",
        FileIconKind::Python => "PY",
        FileIconKind::Go => "GO",
        FileIconKind::Html => "<>",
        FileIconKind::Css => "#",
        FileIconKind::Shell => ">_",
        FileIconKind::Toml => "T",
        FileIconKind::Json => "{}",
        FileIconKind::Yaml => "Y",
        FileIconKind::Markdown => "M",
        FileIconKind::Csv => "⊞",
        FileIconKind::Docker => "D",
        FileIconKind::Git => "⎇",
        FileIconKind::C => "C",
        FileIconKind::Java => "J",
        FileIconKind::Ruby => "♦",
        FileIconKind::Image => "▣",
        FileIconKind::Archive => "Z",
        FileIconKind::Pdf => "P",
        FileIconKind::Binary => "01",
        FileIconKind::Default | FileIconKind::FolderClosed | FileIconKind::FolderOpen => "",
    }
}

/// 指定した矩形 `rect` 内に、選択中 `theme` のスタイルでファイル／フォルダアイコンを描画します。
pub(crate) fn paint_file_icon(
    painter: &egui::Painter,
    rect: Rect,
    kind: FileIconKind,
    theme: IconTheme,
    pal: &GuiPalette,
    emoji_fallback: Option<&str>,
) {
    if theme == IconTheme::Emoji {
        let glyph = emoji_fallback.unwrap_or(match kind {
            FileIconKind::FolderClosed => "📁",
            FileIconKind::FolderOpen => "📂",
            FileIconKind::Rust => "🦀",
            FileIconKind::Toml => "📦",
            FileIconKind::Markdown => "📝",
            FileIconKind::Json => "📋",
            FileIconKind::Git => "🔀",
            FileIconKind::TypeScript => "🔷",
            FileIconKind::JavaScript => "🟨",
            FileIconKind::Python => "🐍",
            _ => "📄",
        });
        let color = match kind {
            FileIconKind::FolderClosed | FileIconKind::FolderOpen => pal.accent_yellow,
            _ => pal.fg_text,
        };
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            glyph,
            FontId::proportional((rect.height() * 0.85).clamp(11.0, 14.0)),
            color,
        );
        return;
    }

    let color = icon_color(kind, theme, pal);
    match kind {
        FileIconKind::FolderClosed | FileIconKind::FolderOpen => {
            paint_folder(
                painter,
                rect,
                kind == FileIconKind::FolderOpen,
                color,
                theme,
            );
        }
        FileIconKind::Git => {
            paint_git_icon(painter, rect, color, theme);
        }
        _ => {
            paint_file_badge(painter, rect, kind, color, theme, pal);
        }
    }
}

/// フォルダアイコンをテーマスタイル別に描画します。
fn paint_folder(
    painter: &egui::Painter,
    rect: Rect,
    is_open: bool,
    color: Color32,
    theme: IconTheme,
) {
    let r = rect.shrink(1.0);
    let w = r.width();
    let h = r.height();
    let tab_rect = Rect::from_min_size(
        Pos2::new(r.left(), r.top() + h * 0.12),
        Vec2::new(w * 0.45, h * 0.24),
    );
    let body_top = r.top() + h * 0.26;
    let body_rect = Rect::from_min_max(
        Pos2::new(r.left(), body_top),
        Pos2::new(r.right(), r.bottom() - h * 0.08),
    );

    let radius = match theme {
        IconTheme::Seti | IconTheme::Vscode => 1.0,
        IconTheme::Symbols | IconTheme::Catppuccin => 2.5,
        _ => 1.8,
    };

    let (fill_alpha, stroke_w) = match theme {
        IconTheme::Material | IconTheme::Symbols | IconTheme::Vscode | IconTheme::Seti => {
            (235, 0.0)
        }
        IconTheme::Catppuccin => (52, 1.35),
        IconTheme::Phosphor => (68, 1.4),
        IconTheme::Tabler | IconTheme::Lucide => (0, 1.35),
        IconTheme::Emoji => (0, 0.0),
    };

    if fill_alpha > 0 {
        let fill = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), fill_alpha);
        painter.rect_filled(tab_rect, CornerRadius::same(radius as u8), fill);
        painter.rect_filled(body_rect, CornerRadius::same(radius as u8), fill);
    }
    if stroke_w > 0.0 {
        let st = Stroke::new(stroke_w, color);
        painter.rect_stroke(
            tab_rect,
            CornerRadius::same(radius as u8),
            st,
            egui::StrokeKind::Inside,
        );
        painter.rect_stroke(
            body_rect,
            CornerRadius::same(radius as u8),
            st,
            egui::StrokeKind::Inside,
        );
    }
    if is_open {
        // 展開中フォルダは前面フラップのアクセントラインを描画して開閉を明示
        let flap_y = body_top + (body_rect.height() * 0.35);
        let flap_color = if fill_alpha > 180 {
            Color32::from_rgba_unmultiplied(255, 255, 255, 110)
        } else {
            color
        };
        painter.line_segment(
            [
                Pos2::new(body_rect.left() + 1.5, flap_y),
                Pos2::new(body_rect.right() - 1.5, flap_y),
            ],
            Stroke::new(1.2, flap_color),
        );
    }
}

/// Git アイコン（ブランチノード表現）をテーマ別に描画します。
fn paint_git_icon(painter: &egui::Painter, rect: Rect, color: Color32, theme: IconTheme) {
    let r = rect.shrink(1.5);
    let fill_bg = matches!(
        theme,
        IconTheme::Symbols | IconTheme::Material | IconTheme::Vscode
    );
    if fill_bg {
        let cr = if theme == IconTheme::Symbols { 3 } else { 2 };
        painter.rect_filled(r, CornerRadius::same(cr), color);
    } else if matches!(theme, IconTheme::Catppuccin | IconTheme::Phosphor) {
        let alpha = if theme == IconTheme::Phosphor { 64 } else { 44 };
        painter.rect_filled(
            r,
            CornerRadius::same(3),
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha),
        );
        painter.rect_stroke(
            r,
            CornerRadius::same(3),
            Stroke::new(1.2, color),
            egui::StrokeKind::Inside,
        );
    }

    let fg = if fill_bg { Color32::WHITE } else { color };
    let lx = r.left() + r.width() * 0.32;
    let rx = r.left() + r.width() * 0.70;
    let ty = r.top() + r.height() * 0.28;
    let by = r.top() + r.height() * 0.74;
    let my = r.top() + r.height() * 0.50;

    painter.line_segment([Pos2::new(lx, ty), Pos2::new(lx, by)], Stroke::new(1.4, fg));
    painter.line_segment([Pos2::new(lx, my), Pos2::new(rx, ty)], Stroke::new(1.3, fg));
    painter.circle_filled(Pos2::new(lx, ty), 1.7, fg);
    painter.circle_filled(Pos2::new(lx, by), 1.7, fg);
    painter.circle_filled(Pos2::new(rx, ty), 1.7, fg);
}

/// ファイルアイコン（テーマごとのベースシェイプ＋種別シンボル）を描画します。
fn paint_file_badge(
    painter: &egui::Painter,
    rect: Rect,
    kind: FileIconKind,
    color: Color32,
    theme: IconTheme,
    pal: &GuiPalette,
) {
    let r = rect.shrink(1.0);
    let glyph = short_glyph(kind);

    let (fill_alpha, stroke_w, cr, glyph_on_solid) = match theme {
        IconTheme::Material => (235, 0.0, 2, true),
        IconTheme::Vscode => (230, 0.0, 1, true),
        IconTheme::Symbols => (235, 0.0, 4, true),
        IconTheme::Seti => (0, 1.2, 0, false),
        IconTheme::Catppuccin => (48, 1.35, 3, false),
        IconTheme::Phosphor => (64, 1.4, 2, false),
        IconTheme::Tabler => (0, 1.3, 2, false),
        IconTheme::Lucide => (0, 1.3, 2, false),
        IconTheme::Emoji => (0, 0.0, 0, false),
    };

    if fill_alpha > 0 {
        painter.rect_filled(
            r,
            CornerRadius::same(cr),
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), fill_alpha),
        );
    }
    if stroke_w > 0.0 && theme != IconTheme::Seti {
        painter.rect_stroke(
            r,
            CornerRadius::same(cr),
            Stroke::new(stroke_w, color),
            egui::StrokeKind::Inside,
        );
    }

    // Phosphor / Lucide / Tabler では右上のページ折り角アクセントを表現
    if matches!(theme, IconTheme::Phosphor | IconTheme::Lucide) {
        let fold = r.width() * 0.28;
        let corner = Pos2::new(r.right() - fold, r.top() + fold);
        painter.line_segment(
            [Pos2::new(r.right() - fold, r.top()), corner],
            Stroke::new(1.0, color),
        );
        painter.line_segment(
            [corner, Pos2::new(r.right(), r.top() + fold)],
            Stroke::new(1.0, color),
        );
    }

    let glyph_color = if glyph_on_solid {
        // 明るい黄色背景（JS/JSON等）は暗文字、それ以外は白文字で高コントラストを維持
        let lum = (color.r() as u32 * 299 + color.g() as u32 * 587 + color.b() as u32 * 114) / 1000;
        if lum > 175 {
            Color32::from_rgb(24, 26, 36)
        } else {
            Color32::WHITE
        }
    } else if theme == IconTheme::Lucide {
        pal.fg_dimmed
    } else {
        color
    };

    if !glyph.is_empty() {
        let font_size = if glyph.len() >= 2 {
            (r.height() * 0.56).clamp(7.0, 8.5)
        } else {
            (r.height() * 0.66).clamp(8.0, 10.0)
        };
        painter.text(
            r.center(),
            Align2::CENTER_CENTER,
            glyph,
            FontId::monospace(font_size),
            glyph_color,
        );
    } else {
        // Default 汎用テキストファイルは 2 本のミニ横線でドキュメントを表現
        let x1 = r.left() + r.width() * 0.24;
        let x2 = r.right() - r.width() * 0.24;
        let y1 = r.top() + r.height() * 0.42;
        let y2 = r.top() + r.height() * 0.66;
        painter.line_segment(
            [Pos2::new(x1, y1), Pos2::new(x2, y1)],
            Stroke::new(1.2, glyph_color),
        );
        painter.line_segment(
            [Pos2::new(x1, y2), Pos2::new(x1 + (x2 - x1) * 0.7, y2)],
            Stroke::new(1.2, glyph_color),
        );
    }
}
