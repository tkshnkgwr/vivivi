//! カラーテーマ管理モジュール (`themes/<name>.toml`)。
//!
//! TUI (Ratatui) および GUI (egui) で共通の 24bit RGB カラーパレットを管理し、
//! `%USERPROFILE%\.vivivi\themes\` からの動的読み込み、内蔵プリセットテーマ、
//! および初期ブートストラップ展開を提供します。

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::path::PathBuf;

/// 24bit RGB カラー表現。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl ThemeColor {
    /// RGB 成分から作成します。
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// 16進数文字列（例: `"#1a1b26"` または `"1a1b26"`）からパースします。
    pub fn from_hex(hex: &str) -> Result<Self, String> {
        let hex = hex.trim().trim_start_matches('#');
        if hex.len() != 6 {
            return Err(format!("不正なカラーコード長: {}", hex));
        }
        let r = u8::from_str_radix(&hex[0..2], 16)
            .map_err(|e| format!("赤成分のパースエラー: {}", e))?;
        let g = u8::from_str_radix(&hex[2..4], 16)
            .map_err(|e| format!("緑成分のパースエラー: {}", e))?;
        let b = u8::from_str_radix(&hex[4..6], 16)
            .map_err(|e| format!("青成分のパースエラー: {}", e))?;
        Ok(Self { r, g, b })
    }

    /// 16進数文字列（`"#RRGGBB"`）へ変換します。
    pub fn to_hex(&self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    /// Ratatui 互換のカラーを取得します。
    pub fn to_ratatui(&self) -> ratatui::style::Color {
        ratatui::style::Color::Rgb(self.r, self.g, self.b)
    }

    /// RGB のタプルを取得します。
    pub const fn rgb(&self) -> (u8, u8, u8) {
        (self.r, self.g, self.b)
    }
}

impl Serialize for ThemeColor {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_hex())
    }
}

impl<'de> Deserialize<'de> for ThemeColor {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        Self::from_hex(&s).map_err(serde::de::Error::custom)
    }
}

/// テーマメタ情報。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeMeta {
    pub name: String,
    pub author: String,
    pub variant: String, // "dark" または "light"
    /// テーマの特徴や雰囲気を表す日本語説明文（既存 TOML 互換のため省略可）
    #[serde(default)]
    pub description: String,
    /// テーマの特徴や雰囲気を表す英語説明文（既存 TOML 互換のため省略可）
    #[serde(default)]
    pub description_en: String,
}

/// UI 背景・前景カラー定義。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeUi {
    pub bg_editor: ThemeColor,
    pub bg_panel: ThemeColor,
    pub bg_statusline: ThemeColor,
    pub bg_selection: ThemeColor,
    pub bg_hover: ThemeColor,
    pub bg_active: ThemeColor,

    pub fg_text: ThemeColor,
    pub fg_dimmed: ThemeColor,
    pub fg_linenumber: ThemeColor,
    pub fg_cursor: ThemeColor,
    pub bg_cursor: ThemeColor,
}

/// Vi モードバッジカラー定義。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeModes {
    pub normal: ThemeColor,
    pub insert: ThemeColor,
    pub visual: ThemeColor,
    pub command: ThemeColor,
    pub replace: ThemeColor,
    pub keisen: ThemeColor,
}

/// 変更行ガターカラー定義。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeGutter {
    pub change_modified: ThemeColor,
    pub change_saved: ThemeColor,
}

/// 構文ハイライトカラー定義。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeSyntax {
    pub keyword: ThemeColor,
    #[serde(rename = "type")]
    pub type_name: ThemeColor,
    pub function: ThemeColor,
    pub string: ThemeColor,
    pub number: ThemeColor,
    pub comment: ThemeColor,
    #[serde(rename = "macro")]
    pub macro_name: ThemeColor,
    pub operator: ThemeColor,
}

/// 統合カラーテーマ。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Theme {
    pub meta: ThemeMeta,
    pub ui: ThemeUi,
    pub modes: ThemeModes,
    pub gutter: ThemeGutter,
    pub syntax: ThemeSyntax,
}

impl Theme {
    /// TOML 文字列からテーマをパースします。
    pub fn from_toml(content: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(content)
    }

    /// テーマを TOML 文字列へシリアライズします。
    pub fn to_toml(&self) -> Result<String, toml::ser::Error> {
        toml::to_string_pretty(self)
    }

    /// 標準プリセット: Tokyo Night (Dark)
    pub fn builtin_tokyo_night() -> Self {
        Self {
            meta: ThemeMeta {
                name: "Tokyo Night".to_string(),
                author: "folke / vivivi port".to_string(),
                variant: "dark".to_string(),
                description: "モダンな青藍系ダークテーマ。高コントラストで視認性抜群".to_string(),
                description_en: "Modern indigo dark theme with crisp contrast".to_string(),
            },
            ui: ThemeUi {
                bg_editor: ThemeColor::new(0x1a, 0x1b, 0x26),
                bg_panel: ThemeColor::new(0x16, 0x16, 0x1e),
                bg_statusline: ThemeColor::new(0x1f, 0x23, 0x35),
                bg_selection: ThemeColor::new(0x28, 0x34, 0x57),
                bg_hover: ThemeColor::new(0x29, 0x2e, 0x42),
                bg_active: ThemeColor::new(0x41, 0x48, 0x68),
                fg_text: ThemeColor::new(0xc0, 0xca, 0xf5),
                fg_dimmed: ThemeColor::new(0x56, 0x5f, 0x89),
                fg_linenumber: ThemeColor::new(0x3b, 0x42, 0x61),
                fg_cursor: ThemeColor::new(0xc0, 0xca, 0xf5),
                bg_cursor: ThemeColor::new(0x7a, 0xa2, 0xf7),
            },
            modes: ThemeModes {
                normal: ThemeColor::new(0x7a, 0xa2, 0xf7),
                insert: ThemeColor::new(0x9e, 0xce, 0x6a),
                visual: ThemeColor::new(0xbb, 0x9a, 0xf7),
                command: ThemeColor::new(0xe0, 0xaf, 0x68),
                replace: ThemeColor::new(0xf7, 0x76, 0x8e),
                keisen: ThemeColor::new(0x7d, 0xcf, 0xff),
            },
            gutter: ThemeGutter {
                change_modified: ThemeColor::new(0xe0, 0xaf, 0x68),
                change_saved: ThemeColor::new(0x9e, 0xce, 0x6a),
            },
            syntax: ThemeSyntax {
                keyword: ThemeColor::new(0xbb, 0x9a, 0xf7),
                type_name: ThemeColor::new(0x7d, 0xcf, 0xff),
                function: ThemeColor::new(0x7a, 0xa2, 0xf7),
                string: ThemeColor::new(0x9e, 0xce, 0x6a),
                number: ThemeColor::new(0xff, 0x9e, 0x64),
                comment: ThemeColor::new(0x56, 0x5f, 0x89),
                macro_name: ThemeColor::new(0x7d, 0xcf, 0xff),
                operator: ThemeColor::new(0x89, 0xdd, 0xff),
            },
        }
    }

    /// 標準プリセット: OpenViVi (Dark)
    pub fn builtin_openvivi() -> Self {
        Self {
            meta: ThemeMeta {
                name: "OpenViVi".to_string(),
                author: "vivisuke / vivivi port".to_string(),
                variant: "dark".to_string(),
                description: "Qt版 OpenViVi 復刻テーマ。黒基調に深みのあるアクセント".to_string(),
                description_en: "Classic Qt OpenViVi palette with deep accents".to_string(),
            },
            ui: ThemeUi {
                bg_editor: ThemeColor::new(0x1e, 0x1e, 0x1e),
                bg_panel: ThemeColor::new(0x25, 0x25, 0x26),
                bg_statusline: ThemeColor::new(0x2d, 0x2d, 0x30),
                bg_selection: ThemeColor::new(0x26, 0x4f, 0x78),
                bg_hover: ThemeColor::new(0x3e, 0x3e, 0x42),
                bg_active: ThemeColor::new(0x00, 0x7a, 0xcc),
                fg_text: ThemeColor::new(0xd4, 0xd4, 0xd4),
                fg_dimmed: ThemeColor::new(0x80, 0x80, 0x80),
                fg_linenumber: ThemeColor::new(0x5a, 0x5a, 0x5a),
                fg_cursor: ThemeColor::new(0xff, 0xff, 0xff),
                bg_cursor: ThemeColor::new(0x00, 0x7a, 0xcc),
            },
            modes: ThemeModes {
                normal: ThemeColor::new(0x00, 0x7a, 0xcc),
                insert: ThemeColor::new(0x4e, 0xc9, 0xb0),
                visual: ThemeColor::new(0xc5, 0x86, 0xc0),
                command: ThemeColor::new(0xdc, 0xdc, 0xaa),
                replace: ThemeColor::new(0xf4, 0x47, 0x47),
                keisen: ThemeColor::new(0x4f, 0xc1, 0xff),
            },
            gutter: ThemeGutter {
                change_modified: ThemeColor::new(0xdc, 0xdc, 0xaa),
                change_saved: ThemeColor::new(0x4e, 0xc9, 0xb0),
            },
            syntax: ThemeSyntax {
                keyword: ThemeColor::new(0xc5, 0x86, 0xc0),
                type_name: ThemeColor::new(0x4e, 0xc9, 0xb0),
                function: ThemeColor::new(0xdc, 0xdc, 0xaa),
                string: ThemeColor::new(0xce, 0x91, 0x78),
                number: ThemeColor::new(0xb5, 0xce, 0xa8),
                comment: ThemeColor::new(0x6a, 0x99, 0x55),
                macro_name: ThemeColor::new(0x4f, 0xc1, 0xff),
                operator: ThemeColor::new(0xd4, 0xd4, 0xd4),
            },
        }
    }

    /// 標準プリセット: ViVi Classic (Light)
    pub fn builtin_vivi_classic() -> Self {
        Self {
            meta: ThemeMeta {
                name: "ViVi Classic".to_string(),
                author: "Tsuda Nobuhide / vivivi port".to_string(),
                variant: "light".to_string(),
                description: "ViVi 3/4 伝統のクラシック白背景配色。明瞭なエディタ表示".to_string(),
                description_en: "Traditional ViVi 3/4 light theme with crisp contrast".to_string(),
            },
            ui: ThemeUi {
                bg_editor: ThemeColor::new(0xff, 0xff, 0xff),
                bg_panel: ThemeColor::new(0xf0, 0xf0, 0xf0),
                bg_statusline: ThemeColor::new(0xe0, 0xe0, 0xe0),
                bg_selection: ThemeColor::new(0xb5, 0xd5, 0xff),
                bg_hover: ThemeColor::new(0xe8, 0xe8, 0xe8),
                bg_active: ThemeColor::new(0xd0, 0xd0, 0xd0),
                fg_text: ThemeColor::new(0x00, 0x00, 0x00),
                fg_dimmed: ThemeColor::new(0x70, 0x70, 0x70),
                fg_linenumber: ThemeColor::new(0x88, 0x88, 0x88),
                fg_cursor: ThemeColor::new(0x00, 0x00, 0x00),
                bg_cursor: ThemeColor::new(0x00, 0x00, 0xff),
            },
            modes: ThemeModes {
                normal: ThemeColor::new(0x00, 0x00, 0xcc),
                insert: ThemeColor::new(0x00, 0x88, 0x00),
                visual: ThemeColor::new(0x88, 0x00, 0x88),
                command: ThemeColor::new(0xbb, 0x88, 0x00),
                replace: ThemeColor::new(0xcc, 0x00, 0x00),
                keisen: ThemeColor::new(0x00, 0x88, 0xaa),
            },
            gutter: ThemeGutter {
                change_modified: ThemeColor::new(0xbb, 0x88, 0x00),
                change_saved: ThemeColor::new(0x00, 0x88, 0x00),
            },
            syntax: ThemeSyntax {
                keyword: ThemeColor::new(0x00, 0x00, 0xff),
                type_name: ThemeColor::new(0x00, 0x88, 0xaa),
                function: ThemeColor::new(0x88, 0x00, 0x00),
                string: ThemeColor::new(0xa3, 0x15, 0x15),
                number: ThemeColor::new(0x09, 0x86, 0x58),
                comment: ThemeColor::new(0x00, 0x80, 0x00),
                macro_name: ThemeColor::new(0x79, 0x5e, 0x26),
                operator: ThemeColor::new(0x00, 0x00, 0x00),
            },
        }
    }

    /// 標準プリセット: vivivi Dark (Dark)
    pub fn builtin_vivivi_dark() -> Self {
        Self {
            meta: ThemeMeta {
                name: "vivivi Dark".to_string(),
                author: "vivivi developers".to_string(),
                variant: "dark".to_string(),
                description: "vivivi 独自設計のミニマル・フラットダークテーマ".to_string(),
                description_en: "Minimal flat dark theme designed for vivivi".to_string(),
            },
            ui: ThemeUi {
                bg_editor: ThemeColor::new(0x12, 0x12, 0x14),
                bg_panel: ThemeColor::new(0x18, 0x18, 0x1c),
                bg_statusline: ThemeColor::new(0x20, 0x20, 0x26),
                bg_selection: ThemeColor::new(0x2c, 0x32, 0x44),
                bg_hover: ThemeColor::new(0x26, 0x26, 0x30),
                bg_active: ThemeColor::new(0x36, 0x36, 0x46),
                fg_text: ThemeColor::new(0xe2, 0xe4, 0xea),
                fg_dimmed: ThemeColor::new(0x6c, 0x70, 0x86),
                fg_linenumber: ThemeColor::new(0x45, 0x47, 0x5a),
                fg_cursor: ThemeColor::new(0xe2, 0xe4, 0xea),
                bg_cursor: ThemeColor::new(0x89, 0xb4, 0xfa),
            },
            modes: ThemeModes {
                normal: ThemeColor::new(0x89, 0xb4, 0xfa),
                insert: ThemeColor::new(0xa6, 0xe3, 0xa1),
                visual: ThemeColor::new(0xcb, 0xa6, 0xf7),
                command: ThemeColor::new(0xf9, 0xe2, 0xaf),
                replace: ThemeColor::new(0xf3, 0x8b, 0xa8),
                keisen: ThemeColor::new(0x94, 0xe2, 0xd5),
            },
            gutter: ThemeGutter {
                change_modified: ThemeColor::new(0xf9, 0xe2, 0xaf),
                change_saved: ThemeColor::new(0xa6, 0xe3, 0xa1),
            },
            syntax: ThemeSyntax {
                keyword: ThemeColor::new(0xcb, 0xa6, 0xf7),
                type_name: ThemeColor::new(0x94, 0xe2, 0xd5),
                function: ThemeColor::new(0x89, 0xb4, 0xfa),
                string: ThemeColor::new(0xa6, 0xe3, 0xa1),
                number: ThemeColor::new(0xfa, 0xb3, 0x87),
                comment: ThemeColor::new(0x6c, 0x70, 0x86),
                macro_name: ThemeColor::new(0x74, 0xc7, 0xec),
                operator: ThemeColor::new(0x89, 0xdc, 0xeb),
            },
        }
    }

    /// 標準プリセット: vivivi Light (Light)
    pub fn builtin_vivivi_light() -> Self {
        Self {
            meta: ThemeMeta {
                name: "vivivi Light".to_string(),
                author: "vivivi developers".to_string(),
                variant: "light".to_string(),
                description: "目に優しいウォーム系ペーパーホワイト調のライトテーマ".to_string(),
                description_en: "Warm paper-white light theme easy on the eyes".to_string(),
            },
            ui: ThemeUi {
                bg_editor: ThemeColor::new(0xfa, 0xf8, 0xf5),
                bg_panel: ThemeColor::new(0xf2, 0xee, 0xe8),
                bg_statusline: ThemeColor::new(0xe8, 0xe2, 0xd8),
                bg_selection: ThemeColor::new(0xdc, 0xd4, 0xc6),
                bg_hover: ThemeColor::new(0xed, 0xe6, 0xdc),
                bg_active: ThemeColor::new(0xdf, 0xd7, 0xcb),
                fg_text: ThemeColor::new(0x3c, 0x38, 0x36),
                fg_dimmed: ThemeColor::new(0x7c, 0x6f, 0x64),
                fg_linenumber: ThemeColor::new(0xa8, 0x99, 0x84),
                fg_cursor: ThemeColor::new(0x3c, 0x38, 0x36),
                bg_cursor: ThemeColor::new(0x07, 0x66, 0x78),
            },
            modes: ThemeModes {
                normal: ThemeColor::new(0x07, 0x66, 0x78),
                insert: ThemeColor::new(0x79, 0x74, 0x0e),
                visual: ThemeColor::new(0x8f, 0x3f, 0x71),
                command: ThemeColor::new(0xb5, 0x76, 0x14),
                replace: ThemeColor::new(0x9d, 0x00, 0x06),
                keisen: ThemeColor::new(0x42, 0x7b, 0x58),
            },
            gutter: ThemeGutter {
                change_modified: ThemeColor::new(0xb5, 0x76, 0x14),
                change_saved: ThemeColor::new(0x79, 0x74, 0x0e),
            },
            syntax: ThemeSyntax {
                keyword: ThemeColor::new(0x8f, 0x3f, 0x71),
                type_name: ThemeColor::new(0x42, 0x7b, 0x58),
                function: ThemeColor::new(0x07, 0x66, 0x78),
                string: ThemeColor::new(0x79, 0x74, 0x0e),
                number: ThemeColor::new(0xd6, 0x5d, 0x0e),
                comment: ThemeColor::new(0x92, 0x83, 0x74),
                macro_name: ThemeColor::new(0xb1, 0x62, 0x86),
                operator: ThemeColor::new(0x3c, 0x38, 0x36),
            },
        }
    }

    /// 標準プリセット: Zed One Dark (Dark)
    pub fn builtin_zed_one_dark() -> Self {
        Self {
            meta: ThemeMeta {
                name: "Zed One Dark".to_string(),
                author: "vivivi developers".to_string(),
                variant: "dark".to_string(),
                description: "Zed エディタに着想を得たモダンで落ち着いたダークテーマ".to_string(),
                description_en: "Calm modern dark theme inspired by Zed".to_string(),
            },
            ui: ThemeUi {
                bg_editor: ThemeColor::new(0x28, 0x2c, 0x33),
                bg_panel: ThemeColor::new(0x21, 0x25, 0x2b),
                bg_statusline: ThemeColor::new(0x2f, 0x34, 0x3e),
                bg_selection: ThemeColor::new(0x3a, 0x42, 0x50),
                bg_hover: ThemeColor::new(0x32, 0x36, 0x40),
                bg_active: ThemeColor::new(0x3b, 0x40, 0x48),
                fg_text: ThemeColor::new(0xdc, 0xe0, 0xe5),
                fg_dimmed: ThemeColor::new(0x6c, 0x72, 0x80),
                fg_linenumber: ThemeColor::new(0x4e, 0x54, 0x61),
                fg_cursor: ThemeColor::new(0xdc, 0xe0, 0xe5),
                bg_cursor: ThemeColor::new(0x61, 0xaf, 0xef),
            },
            modes: ThemeModes {
                normal: ThemeColor::new(0x61, 0xaf, 0xef),
                insert: ThemeColor::new(0x98, 0xc3, 0x79),
                visual: ThemeColor::new(0xc6, 0x78, 0xdd),
                command: ThemeColor::new(0xe5, 0xc0, 0x7b),
                replace: ThemeColor::new(0xe0, 0x6c, 0x75),
                keisen: ThemeColor::new(0x56, 0xb6, 0xc2),
            },
            gutter: ThemeGutter {
                change_modified: ThemeColor::new(0xe5, 0xc0, 0x7b),
                change_saved: ThemeColor::new(0x98, 0xc3, 0x79),
            },
            syntax: ThemeSyntax {
                keyword: ThemeColor::new(0xc6, 0x78, 0xdd),
                type_name: ThemeColor::new(0xe5, 0xc0, 0x7b),
                function: ThemeColor::new(0x61, 0xaf, 0xef),
                string: ThemeColor::new(0x98, 0xc3, 0x79),
                number: ThemeColor::new(0xd1, 0x9a, 0x66),
                comment: ThemeColor::new(0x5c, 0x63, 0x70),
                macro_name: ThemeColor::new(0xe0, 0x6c, 0x75),
                operator: ThemeColor::new(0x56, 0xb6, 0xc2),
            },
        }
    }

    /// 標準プリセット: Zed One Light (Light)
    pub fn builtin_zed_one_light() -> Self {
        Self {
            meta: ThemeMeta {
                name: "Zed One Light".to_string(),
                author: "vivivi developers".to_string(),
                variant: "light".to_string(),
                description: "Zed エディタに着想を得たクリーンで高視認なライトテーマ".to_string(),
                description_en: "Clean high-legibility light theme inspired by Zed".to_string(),
            },
            ui: ThemeUi {
                bg_editor: ThemeColor::new(0xfa, 0xfa, 0xfa),
                bg_panel: ThemeColor::new(0xf0, 0xf0, 0xf1),
                bg_statusline: ThemeColor::new(0xe5, 0xe5, 0xe6),
                bg_selection: ThemeColor::new(0xd7, 0xdc, 0xe5),
                bg_hover: ThemeColor::new(0xea, 0xea, 0xeb),
                bg_active: ThemeColor::new(0xdd, 0xdd, 0xdf),
                fg_text: ThemeColor::new(0x38, 0x3a, 0x42),
                fg_dimmed: ThemeColor::new(0x69, 0x6c, 0x77),
                fg_linenumber: ThemeColor::new(0x9d, 0x9d, 0x9f),
                fg_cursor: ThemeColor::new(0x38, 0x3a, 0x42),
                bg_cursor: ThemeColor::new(0x40, 0x78, 0xf2),
            },
            modes: ThemeModes {
                normal: ThemeColor::new(0x40, 0x78, 0xf2),
                insert: ThemeColor::new(0x50, 0xa1, 0x4f),
                visual: ThemeColor::new(0xa6, 0x26, 0xa4),
                command: ThemeColor::new(0xc1, 0x84, 0x01),
                replace: ThemeColor::new(0xe4, 0x56, 0x49),
                keisen: ThemeColor::new(0x01, 0x84, 0xbc),
            },
            gutter: ThemeGutter {
                change_modified: ThemeColor::new(0xc1, 0x84, 0x01),
                change_saved: ThemeColor::new(0x50, 0xa1, 0x4f),
            },
            syntax: ThemeSyntax {
                keyword: ThemeColor::new(0xa6, 0x26, 0xa4),
                type_name: ThemeColor::new(0xc1, 0x84, 0x01),
                function: ThemeColor::new(0x40, 0x78, 0xf2),
                string: ThemeColor::new(0x50, 0xa1, 0x4f),
                number: ThemeColor::new(0x98, 0x68, 0x01),
                comment: ThemeColor::new(0xa0, 0xa1, 0xa7),
                macro_name: ThemeColor::new(0xe4, 0x56, 0x49),
                operator: ThemeColor::new(0x01, 0x84, 0xbc),
            },
        }
    }

    /// 標準プリセット: Desert (Dark)
    ///
    /// gVim 伝統の砂色・暖色クラシックテーマを vivivi 向けに移植したパレットを返します。
    pub fn builtin_desert() -> Self {
        Self {
            meta: ThemeMeta {
                name: "Desert".to_string(),
                author: "Hans Fugal / vivivi port".to_string(),
                variant: "dark".to_string(),
                description: "gVim 伝統の砂色・暖色クラシックテーマ".to_string(),
                description_en: "Classic warm sandy dark theme from gVim".to_string(),
            },
            ui: ThemeUi {
                bg_editor: ThemeColor::new(0x33, 0x33, 0x33),
                bg_panel: ThemeColor::new(0x26, 0x26, 0x26),
                bg_statusline: ThemeColor::new(0x40, 0x40, 0x40),
                bg_selection: ThemeColor::new(0x55, 0x55, 0x3b),
                bg_hover: ThemeColor::new(0x3d, 0x3d, 0x3d),
                bg_active: ThemeColor::new(0x4d, 0x4d, 0x4d),
                fg_text: ThemeColor::new(0xff, 0xff, 0xff),
                fg_dimmed: ThemeColor::new(0x99, 0x99, 0x99),
                fg_linenumber: ThemeColor::new(0xc2, 0xbf, 0xa5),
                fg_cursor: ThemeColor::new(0x1a, 0x1a, 0x1a),
                bg_cursor: ThemeColor::new(0xf0, 0xe6, 0x8c),
            },
            modes: ThemeModes {
                normal: ThemeColor::new(0x87, 0xce, 0xeb),
                insert: ThemeColor::new(0x98, 0xfb, 0x98),
                visual: ThemeColor::new(0xf0, 0xe6, 0x8c),
                command: ThemeColor::new(0xff, 0xa0, 0xa0),
                replace: ThemeColor::new(0xcd, 0x5c, 0x5c),
                keisen: ThemeColor::new(0xbd, 0xb7, 0x6b),
            },
            gutter: ThemeGutter {
                change_modified: ThemeColor::new(0xf0, 0xe6, 0x8c),
                change_saved: ThemeColor::new(0x98, 0xfb, 0x98),
            },
            syntax: ThemeSyntax {
                keyword: ThemeColor::new(0xf0, 0xe6, 0x8c),
                type_name: ThemeColor::new(0xbd, 0xb7, 0x6b),
                function: ThemeColor::new(0x98, 0xfb, 0x98),
                string: ThemeColor::new(0xff, 0xa0, 0xa0),
                number: ThemeColor::new(0xff, 0xa0, 0xa0),
                comment: ThemeColor::new(0x87, 0xce, 0xeb),
                macro_name: ThemeColor::new(0xcd, 0x5c, 0x5c),
                operator: ThemeColor::new(0xd4, 0xc4, 0xa8),
            },
        }
    }

    /// 標準プリセット: Gruvbox Dark (Dark)
    ///
    /// 暖色レトロ・アースカラーの王道テーマを vivivi 向けに移植したパレットを返します。
    pub fn builtin_gruvbox_dark() -> Self {
        Self {
            meta: ThemeMeta {
                name: "Gruvbox Dark".to_string(),
                author: "morhetz / vivivi port".to_string(),
                variant: "dark".to_string(),
                description: "暖色レトロ・アースカラーの王道ダークテーマ".to_string(),
                description_en: "Retro warm earthy dark theme".to_string(),
            },
            ui: ThemeUi {
                bg_editor: ThemeColor::new(0x28, 0x28, 0x28),
                bg_panel: ThemeColor::new(0x1d, 0x20, 0x21),
                bg_statusline: ThemeColor::new(0x3c, 0x38, 0x36),
                bg_selection: ThemeColor::new(0x50, 0x49, 0x45),
                bg_hover: ThemeColor::new(0x32, 0x30, 0x2f),
                bg_active: ThemeColor::new(0x66, 0x5c, 0x54),
                fg_text: ThemeColor::new(0xeb, 0xdb, 0xb2),
                fg_dimmed: ThemeColor::new(0x92, 0x83, 0x74),
                fg_linenumber: ThemeColor::new(0x7c, 0x6f, 0x64),
                fg_cursor: ThemeColor::new(0x28, 0x28, 0x28),
                bg_cursor: ThemeColor::new(0xeb, 0xdb, 0xb2),
            },
            modes: ThemeModes {
                normal: ThemeColor::new(0x83, 0xa5, 0x98),
                insert: ThemeColor::new(0xb8, 0xbb, 0x26),
                visual: ThemeColor::new(0xd3, 0x86, 0x9b),
                command: ThemeColor::new(0xfa, 0xbd, 0x2f),
                replace: ThemeColor::new(0xfb, 0x49, 0x34),
                keisen: ThemeColor::new(0x8e, 0xc0, 0x7c),
            },
            gutter: ThemeGutter {
                change_modified: ThemeColor::new(0xfa, 0xbd, 0x2f),
                change_saved: ThemeColor::new(0xb8, 0xbb, 0x26),
            },
            syntax: ThemeSyntax {
                keyword: ThemeColor::new(0xfb, 0x49, 0x34),
                type_name: ThemeColor::new(0xfa, 0xbd, 0x2f),
                function: ThemeColor::new(0xb8, 0xbb, 0x26),
                string: ThemeColor::new(0xb8, 0xbb, 0x26),
                number: ThemeColor::new(0xd3, 0x86, 0x9b),
                comment: ThemeColor::new(0x92, 0x83, 0x74),
                macro_name: ThemeColor::new(0x8e, 0xc0, 0x7c),
                operator: ThemeColor::new(0xfe, 0x80, 0x19),
            },
        }
    }

    /// 標準プリセット: Molokai (Dark)
    ///
    /// 高コントラストでビビッドな定番ダークテーマを vivivi 向けに移植したパレットを返します。
    pub fn builtin_molokai() -> Self {
        Self {
            meta: ThemeMeta {
                name: "Molokai".to_string(),
                author: "Tomas Restrepo / vivivi port".to_string(),
                variant: "dark".to_string(),
                description: "高コントラストでビビッドな定番ダークテーマ".to_string(),
                description_en: "Vivid high-contrast classic dark theme".to_string(),
            },
            ui: ThemeUi {
                bg_editor: ThemeColor::new(0x1b, 0x1d, 0x1e),
                bg_panel: ThemeColor::new(0x14, 0x15, 0x16),
                bg_statusline: ThemeColor::new(0x29, 0x37, 0x39),
                bg_selection: ThemeColor::new(0x40, 0x3d, 0x3d),
                bg_hover: ThemeColor::new(0x23, 0x25, 0x26),
                bg_active: ThemeColor::new(0x46, 0x54, 0x57),
                fg_text: ThemeColor::new(0xf8, 0xf8, 0xf2),
                fg_dimmed: ThemeColor::new(0x7e, 0x8e, 0x91),
                fg_linenumber: ThemeColor::new(0x5e, 0x6d, 0x70),
                fg_cursor: ThemeColor::new(0x1b, 0x1d, 0x1e),
                bg_cursor: ThemeColor::new(0xf8, 0xf8, 0xf0),
            },
            modes: ThemeModes {
                normal: ThemeColor::new(0x66, 0xd9, 0xef),
                insert: ThemeColor::new(0xa6, 0xe2, 0x2e),
                visual: ThemeColor::new(0xae, 0x81, 0xff),
                command: ThemeColor::new(0xe6, 0xdb, 0x74),
                replace: ThemeColor::new(0xf9, 0x26, 0x72),
                keisen: ThemeColor::new(0xfd, 0x97, 0x1f),
            },
            gutter: ThemeGutter {
                change_modified: ThemeColor::new(0xfd, 0x97, 0x1f),
                change_saved: ThemeColor::new(0xa6, 0xe2, 0x2e),
            },
            syntax: ThemeSyntax {
                keyword: ThemeColor::new(0xf9, 0x26, 0x72),
                type_name: ThemeColor::new(0x66, 0xd9, 0xef),
                function: ThemeColor::new(0xa6, 0xe2, 0x2e),
                string: ThemeColor::new(0xe6, 0xdb, 0x74),
                number: ThemeColor::new(0xae, 0x81, 0xff),
                comment: ThemeColor::new(0x7e, 0x8e, 0x91),
                macro_name: ThemeColor::new(0xfd, 0x97, 0x1f),
                operator: ThemeColor::new(0xf9, 0x26, 0x72),
            },
        }
    }

    /// 標準プリセット: Solarized Light (Light)
    ///
    /// 目に優しいクリーム色背景の定番ライトテーマを vivivi 向けに移植したパレットを返します。
    pub fn builtin_solarized_light() -> Self {
        Self {
            meta: ThemeMeta {
                name: "Solarized Light".to_string(),
                author: "Ethan Schoonover / vivivi port".to_string(),
                variant: "light".to_string(),
                description: "目に優しいクリーム色背景の定番ライトテーマ".to_string(),
                description_en: "Classic light theme with soothing cream background".to_string(),
            },
            ui: ThemeUi {
                bg_editor: ThemeColor::new(0xfd, 0xf6, 0xe3),
                bg_panel: ThemeColor::new(0xee, 0xe8, 0xd5),
                bg_statusline: ThemeColor::new(0xe4, 0xdd, 0xc8),
                bg_selection: ThemeColor::new(0xd3, 0xcb, 0xb7),
                bg_hover: ThemeColor::new(0xe9, 0xe2, 0xce),
                bg_active: ThemeColor::new(0xc9, 0xc1, 0xad),
                fg_text: ThemeColor::new(0x65, 0x7b, 0x83),
                fg_dimmed: ThemeColor::new(0x93, 0xa1, 0xa1),
                fg_linenumber: ThemeColor::new(0x93, 0xa1, 0xa1),
                fg_cursor: ThemeColor::new(0xfd, 0xf6, 0xe3),
                bg_cursor: ThemeColor::new(0x58, 0x6e, 0x75),
            },
            modes: ThemeModes {
                normal: ThemeColor::new(0x26, 0x8b, 0xd2),
                insert: ThemeColor::new(0x85, 0x99, 0x00),
                visual: ThemeColor::new(0x6c, 0x71, 0xc4),
                command: ThemeColor::new(0xb5, 0x89, 0x00),
                replace: ThemeColor::new(0xdc, 0x32, 0x2f),
                keisen: ThemeColor::new(0x2a, 0xa1, 0x98),
            },
            gutter: ThemeGutter {
                change_modified: ThemeColor::new(0xb5, 0x89, 0x00),
                change_saved: ThemeColor::new(0x85, 0x99, 0x00),
            },
            syntax: ThemeSyntax {
                keyword: ThemeColor::new(0x85, 0x99, 0x00),
                type_name: ThemeColor::new(0xb5, 0x89, 0x00),
                function: ThemeColor::new(0x26, 0x8b, 0xd2),
                string: ThemeColor::new(0x2a, 0xa1, 0x98),
                number: ThemeColor::new(0xd3, 0x36, 0x82),
                comment: ThemeColor::new(0x93, 0xa1, 0xa1),
                macro_name: ThemeColor::new(0xcb, 0x4b, 0x16),
                operator: ThemeColor::new(0xcb, 0x4b, 0x16),
            },
        }
    }

    /// 標準プリセット: Nord (Dark)
    ///
    /// 寒色・北欧ブルーグレーの端正な配色を vivivi 向けに移植したパレットを返します。
    pub fn builtin_nord() -> Self {
        Self {
            meta: ThemeMeta {
                name: "Nord".to_string(),
                author: "Arctic Ice Studio / vivivi port".to_string(),
                variant: "dark".to_string(),
                description: "寒色・北欧ブルーグレーの端正なダークテーマ".to_string(),
                description_en: "Cool arctic blue-grey minimalist dark theme".to_string(),
            },
            ui: ThemeUi {
                bg_editor: ThemeColor::new(0x2e, 0x34, 0x40),
                bg_panel: ThemeColor::new(0x27, 0x2c, 0x36),
                bg_statusline: ThemeColor::new(0x3b, 0x42, 0x52),
                bg_selection: ThemeColor::new(0x43, 0x4c, 0x5e),
                bg_hover: ThemeColor::new(0x35, 0x3b, 0x49),
                bg_active: ThemeColor::new(0x4c, 0x56, 0x6a),
                fg_text: ThemeColor::new(0xd8, 0xde, 0xe9),
                fg_dimmed: ThemeColor::new(0x61, 0x6e, 0x88),
                fg_linenumber: ThemeColor::new(0x4c, 0x56, 0x6a),
                fg_cursor: ThemeColor::new(0x2e, 0x34, 0x40),
                bg_cursor: ThemeColor::new(0xd8, 0xde, 0xe9),
            },
            modes: ThemeModes {
                normal: ThemeColor::new(0x88, 0xc0, 0xd0),
                insert: ThemeColor::new(0xa3, 0xbe, 0x8c),
                visual: ThemeColor::new(0xb4, 0x8e, 0xad),
                command: ThemeColor::new(0xeb, 0xcb, 0x8b),
                replace: ThemeColor::new(0xbf, 0x61, 0x6a),
                keisen: ThemeColor::new(0x8f, 0xbc, 0xbb),
            },
            gutter: ThemeGutter {
                change_modified: ThemeColor::new(0xeb, 0xcb, 0x8b),
                change_saved: ThemeColor::new(0xa3, 0xbe, 0x8c),
            },
            syntax: ThemeSyntax {
                keyword: ThemeColor::new(0x81, 0xa1, 0xc1),
                type_name: ThemeColor::new(0x8f, 0xbc, 0xbb),
                function: ThemeColor::new(0x88, 0xc0, 0xd0),
                string: ThemeColor::new(0xa3, 0xbe, 0x8c),
                number: ThemeColor::new(0xb4, 0x8e, 0xad),
                comment: ThemeColor::new(0x61, 0x6e, 0x88),
                macro_name: ThemeColor::new(0x5e, 0x81, 0xac),
                operator: ThemeColor::new(0x81, 0xa1, 0xc1),
            },
        }
    }

    /// 標準プリセット: Catppuccin Mocha (Dark)
    ///
    /// モダンで穏やかなパステル系ダークテーマを vivivi 向けに移植したパレットを返します。
    pub fn builtin_catppuccin_mocha() -> Self {
        Self {
            meta: ThemeMeta {
                name: "Catppuccin Mocha".to_string(),
                author: "Catppuccin / vivivi port".to_string(),
                variant: "dark".to_string(),
                description: "モダンで穏やかなパステル系ダークテーマ".to_string(),
                description_en: "Soothing modern pastel dark theme".to_string(),
            },
            ui: ThemeUi {
                bg_editor: ThemeColor::new(0x1e, 0x1e, 0x2e),
                bg_panel: ThemeColor::new(0x18, 0x18, 0x25),
                bg_statusline: ThemeColor::new(0x31, 0x32, 0x44),
                bg_selection: ThemeColor::new(0x45, 0x47, 0x5a),
                bg_hover: ThemeColor::new(0x2a, 0x2b, 0x3c),
                bg_active: ThemeColor::new(0x58, 0x5b, 0x70),
                fg_text: ThemeColor::new(0xcd, 0xd6, 0xf4),
                fg_dimmed: ThemeColor::new(0x6c, 0x70, 0x86),
                fg_linenumber: ThemeColor::new(0x58, 0x5b, 0x70),
                fg_cursor: ThemeColor::new(0x1e, 0x1e, 0x2e),
                bg_cursor: ThemeColor::new(0xf5, 0xe0, 0xdc),
            },
            modes: ThemeModes {
                normal: ThemeColor::new(0x89, 0xb4, 0xfa),
                insert: ThemeColor::new(0xa6, 0xe3, 0xa1),
                visual: ThemeColor::new(0xcb, 0xa6, 0xf7),
                command: ThemeColor::new(0xf9, 0xe2, 0xaf),
                replace: ThemeColor::new(0xf3, 0x8b, 0xa8),
                keisen: ThemeColor::new(0x94, 0xe2, 0xd5),
            },
            gutter: ThemeGutter {
                change_modified: ThemeColor::new(0xf9, 0xe2, 0xaf),
                change_saved: ThemeColor::new(0xa6, 0xe3, 0xa1),
            },
            syntax: ThemeSyntax {
                keyword: ThemeColor::new(0xcb, 0xa6, 0xf7),
                type_name: ThemeColor::new(0xf9, 0xe2, 0xaf),
                function: ThemeColor::new(0x89, 0xb4, 0xfa),
                string: ThemeColor::new(0xa6, 0xe3, 0xa1),
                number: ThemeColor::new(0xfa, 0xb3, 0x87),
                comment: ThemeColor::new(0x6c, 0x70, 0x86),
                macro_name: ThemeColor::new(0x94, 0xe2, 0xd5),
                operator: ThemeColor::new(0x89, 0xdc, 0xeb),
            },
        }
    }

    /// テーマの保存ディレクトリ（`%USERPROFILE%\.vivivi\themes\`）を取得します。
    pub fn themes_dir() -> PathBuf {
        if let Ok(userprofile) = std::env::var("USERPROFILE") {
            PathBuf::from(userprofile).join(".vivivi").join("themes")
        } else if let Ok(home) = std::env::var("HOME") {
            PathBuf::from(home).join(".vivivi").join("themes")
        } else {
            PathBuf::from(".vivivi").join("themes")
        }
    }

    /// 明暗バリエーションの表示用ラベル（`"Light"` または `"Dark"`）を返します。
    pub fn variant_label(&self) -> &'static str {
        if self.meta.variant.eq_ignore_ascii_case("light") {
            "Light"
        } else {
            "Dark"
        }
    }

    /// UI 表示用のテーマ説明文を返します（日本語既定）。
    ///
    /// `meta.description` が空の場合は、同名ビルトインテーマの既定説明または作者情報へフォールバックします。
    pub fn display_description(&self) -> String {
        self.display_description_for(true)
    }

    /// 言語フラグに応じた UI 表示用テーマ説明文を返します。
    ///
    /// 英語表示 (`is_ja == false`) では日本語テキストを返さず、英語説明または作者情報へフォールバックします。
    pub fn display_description_for(&self, is_ja: bool) -> String {
        if is_ja {
            let trimmed = self.meta.description.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
            if let Some(builtin) = Self::find_builtin_by_name(&self.meta.name)
                && !builtin.meta.description.is_empty()
            {
                return builtin.meta.description;
            }
            if !self.meta.author.trim().is_empty() {
                format!("カスタムテーマ ({})", self.meta.author.trim())
            } else {
                "カスタムテーマ".to_string()
            }
        } else {
            let trimmed_en = self.meta.description_en.trim();
            if !trimmed_en.is_empty() {
                return trimmed_en.to_string();
            }
            if let Some(builtin) = Self::find_builtin_by_name(&self.meta.name)
                && !builtin.meta.description_en.is_empty()
            {
                return builtin.meta.description_en;
            }
            let trimmed = self.meta.description.trim();
            if !trimmed.is_empty() && trimmed.is_ascii() {
                return trimmed.to_string();
            }
            if !self.meta.author.trim().is_empty() {
                format!("Custom theme ({})", self.meta.author.trim())
            } else {
                "Custom theme".to_string()
            }
        }
    }

    /// 内蔵プリセットテーマのみを対象に名前で検索します（外部 TOML は参照しません）。
    pub fn find_builtin_by_name(name: &str) -> Option<Self> {
        let clean_name = name.trim().to_lowercase().replace(' ', "-");
        match clean_name.as_str() {
            "tokyo-night" | "tokyonight" => Some(Self::builtin_tokyo_night()),
            "openvivi" => Some(Self::builtin_openvivi()),
            "vivi-classic" | "viviclassic" => Some(Self::builtin_vivi_classic()),
            "vivivi-dark" | "vivividark" => Some(Self::builtin_vivivi_dark()),
            "vivivi-light" | "vivivilight" => Some(Self::builtin_vivivi_light()),
            "zed-one-dark" | "zedonedark" | "zed-dark" => Some(Self::builtin_zed_one_dark()),
            "zed-one-light" | "zedonelight" | "zed-light" => Some(Self::builtin_zed_one_light()),
            "desert" => Some(Self::builtin_desert()),
            "gruvbox-dark" | "gruvboxdark" | "gruvbox" => Some(Self::builtin_gruvbox_dark()),
            "molokai" => Some(Self::builtin_molokai()),
            "solarized-light" | "solarizedlight" => Some(Self::builtin_solarized_light()),
            "nord" => Some(Self::builtin_nord()),
            "catppuccin-mocha" | "catppuccinmocha" | "catppuccin" => {
                Some(Self::builtin_catppuccin_mocha())
            }
            _ => None,
        }
    }

    /// テーマ名から該当するテーマを読み込みます。
    ///
    /// 1. `%USERPROFILE%\.vivivi\themes\<name>.toml` から読み込み
    /// 2. 内蔵プリセットテーマ（`tokyo-night`, `openvivi`, `vivi-classic`, `vivivi-dark`, `vivivi-light`,
    ///    `zed-one-dark`, `zed-one-light`, `desert`, `gruvbox-dark`, `molokai`, `solarized-light`,
    ///    `nord`, `catppuccin-mocha`）から検索
    /// 3. 見つからない場合は `None` を返します。
    pub fn find_by_name(name: &str) -> Option<Self> {
        let clean_name = name.trim().to_lowercase().replace(' ', "-");
        let path = Self::themes_dir().join(format!("{}.toml", clean_name));

        if path.exists()
            && let Ok(content) = std::fs::read_to_string(&path)
            && let Ok(mut theme) = Self::from_toml(&content)
        {
            if let Some(builtin) = Self::find_builtin_by_name(&clean_name) {
                if theme.meta.description.trim().is_empty() {
                    theme.meta.description = builtin.meta.description;
                }
                if theme.meta.description_en.trim().is_empty() {
                    theme.meta.description_en = builtin.meta.description_en;
                }
            }
            return Some(theme);
        }

        Self::find_builtin_by_name(&clean_name)
    }

    /// テーマ名からテーマを検索・ロードします。
    /// 見つからない場合は Tokyo Night をフォールバックとして返します。
    pub fn load_by_name(name: &str) -> Self {
        Self::find_by_name(name).unwrap_or_else(Self::builtin_tokyo_night)
    }

    /// 利用可能なテーマ名一覧（内蔵 + ディレクトリ内）を取得します。
    pub fn list_available_themes() -> Vec<String> {
        let mut themes = vec![
            "tokyo-night".to_string(),
            "openvivi".to_string(),
            "vivi-classic".to_string(),
            "vivivi-dark".to_string(),
            "vivivi-light".to_string(),
            "zed-one-dark".to_string(),
            "zed-one-light".to_string(),
            "desert".to_string(),
            "gruvbox-dark".to_string(),
            "molokai".to_string(),
            "solarized-light".to_string(),
            "nord".to_string(),
            "catppuccin-mocha".to_string(),
        ];

        let dir = Self::themes_dir();
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_file()
                    && p.extension().is_some_and(|ext| ext == "toml")
                    && let Some(stem) = p.file_stem().and_then(|s| s.to_str())
                {
                    let name = stem.to_string();
                    if !themes.contains(&name) {
                        themes.push(name);
                    }
                }
            }
        }

        themes
    }

    /// 内蔵プリセットテーマの TOML ファイルを `%USERPROFILE%\.vivivi\themes\` へ自動展開します。
    pub fn bootstrap_builtin_themes() -> Result<(), anyhow::Error> {
        let dir = Self::themes_dir();
        std::fs::create_dir_all(&dir)?;

        let presets = [
            ("tokyo-night.toml", Self::builtin_tokyo_night()),
            ("openvivi.toml", Self::builtin_openvivi()),
            ("vivi-classic.toml", Self::builtin_vivi_classic()),
            ("vivivi-dark.toml", Self::builtin_vivivi_dark()),
            ("vivivi-light.toml", Self::builtin_vivivi_light()),
            ("zed-one-dark.toml", Self::builtin_zed_one_dark()),
            ("zed-one-light.toml", Self::builtin_zed_one_light()),
            ("desert.toml", Self::builtin_desert()),
            ("gruvbox-dark.toml", Self::builtin_gruvbox_dark()),
            ("molokai.toml", Self::builtin_molokai()),
            ("solarized-light.toml", Self::builtin_solarized_light()),
            ("nord.toml", Self::builtin_nord()),
            ("catppuccin-mocha.toml", Self::builtin_catppuccin_mocha()),
        ];

        for (filename, theme) in presets {
            let target = dir.join(filename);
            if !target.exists() {
                let toml_str = theme.to_toml()?;
                std::fs::write(&target, toml_str)?;
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_theme_color_hex_parse_and_serialize() {
        let c = ThemeColor::from_hex("#1a1b26").unwrap();
        assert_eq!(c.r, 0x1a);
        assert_eq!(c.g, 0x1b);
        assert_eq!(c.b, 0x26);
        assert_eq!(c.to_hex(), "#1a1b26");

        let c2 = ThemeColor::from_hex("ff9e64").unwrap();
        assert_eq!(c2.to_hex(), "#ff9e64");
    }

    #[test]
    fn test_builtin_themes_serialize_and_deserialize_roundtrip() {
        let themes = [
            Theme::builtin_tokyo_night(),
            Theme::builtin_openvivi(),
            Theme::builtin_vivi_classic(),
            Theme::builtin_vivivi_dark(),
            Theme::builtin_vivivi_light(),
            Theme::builtin_zed_one_dark(),
            Theme::builtin_zed_one_light(),
            Theme::builtin_desert(),
            Theme::builtin_gruvbox_dark(),
            Theme::builtin_molokai(),
            Theme::builtin_solarized_light(),
            Theme::builtin_nord(),
            Theme::builtin_catppuccin_mocha(),
        ];

        for original in themes {
            assert!(
                !original.meta.description.is_empty(),
                "内蔵テーマ '{}' に説明が設定されていること",
                original.meta.name
            );
            assert!(
                !original.meta.description_en.is_empty(),
                "内蔵テーマ '{}' に英語説明が設定されていること",
                original.meta.name
            );
            let en_desc = original.display_description_for(false);
            assert!(
                en_desc.is_ascii(),
                "内蔵テーマ '{}' の英語説明に非ASCII文字が含まれないこと: {en_desc}",
                original.meta.name
            );
            let toml_str = original.to_toml().expect("シリアライズ成功");
            let parsed = Theme::from_toml(&toml_str).expect("デシリアライズ成功");
            assert_eq!(original, parsed);
        }
    }

    #[test]
    fn test_theme_toml_without_description_deserializes_with_fallback() {
        let legacy_toml = Theme::builtin_desert()
            .to_toml()
            .unwrap()
            .lines()
            .filter(|line| !line.trim_start().starts_with("description"))
            .collect::<Vec<_>>()
            .join("\n");
        let parsed = Theme::from_toml(&legacy_toml).expect("description省略TOMLのパース成功");
        assert!(parsed.meta.description.is_empty());
        assert!(parsed.meta.description_en.is_empty());
        assert_eq!(parsed.variant_label(), "Dark");
        assert_eq!(
            parsed.display_description(),
            Theme::builtin_desert().meta.description
        );
        assert_eq!(
            parsed.display_description_for(false),
            Theme::builtin_desert().meta.description_en
        );
    }
}
