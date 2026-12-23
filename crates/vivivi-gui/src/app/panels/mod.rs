//! メニューバー・マルチタブバー・左サイドバー・下部ステータスバー＆コマンドライン描画モジュール。

mod bottom_bar;
pub(crate) mod icon_renderer;
mod menu_dropdown;
mod sidebar;
mod sidebar_git;
mod sidebar_outline;
mod sidebar_search;
mod top_bar;
pub(crate) mod ui_icons;
pub mod zen;

pub(crate) use sidebar_git::GitPanelState;
pub use zen::{PomodoroPhase, PomodoroTimerState};

use eframe::egui;
use egui::{Color32, Stroke, Vec2};

/// トップメニューの総数 (`File`, `Edit`, `View`, `Window`, `Tools`, `Help`)
pub(crate) const TOP_MENU_COUNT: usize = 6;

/// メニューバーのキーボード操作およびドロップダウン開閉状態。
#[derive(Debug, Default)]
pub(crate) struct MenuBarState {
    /// メニューバーがアクティブ（フォーカス中）かどうか
    pub active: bool,
    /// 現在選択中のトップメニューインデックス (0..TOP_MENU_COUNT)
    pub selected_top: usize,
    /// ドロップダウンメニューが開いているかどうか
    pub dropdown_open: bool,
    /// ドロップダウン内で現在選択中の項目インデックス
    pub selected_item: usize,
    /// 前フレームで Alt キーが押下されていたか（単押し判定用）
    pub alt_was_down: bool,
    /// Alt 押下中に他のキーが同時押しされたか（Alt+Up 等のショートカットと区別）
    pub alt_used_with_other_key: bool,
    /// キーボード（Enter / Space）で選択中のメニュー項目を実行する要求フラグ
    pub trigger_selected_item: bool,
    /// 直前のフレームで描画されたドロップダウン内の選択可能項目数
    pub last_item_count: usize,
    /// `View -> Color Theme` サブメニューが展開中かどうか
    pub color_theme_submenu_open: bool,
}

impl MenuBarState {
    /// メニューバーのフォーカスとドロップダウンをすべて閉じます。
    pub fn close(&mut self) {
        self.active = false;
        self.dropdown_open = false;
        self.selected_item = 0;
        self.trigger_selected_item = false;
        self.color_theme_submenu_open = false;
    }
}

/// ドロップダウン内の項目描画とキーボード選択連動を管理するコンテキスト。
pub(super) struct MenuRenderCtx {
    pub selected_item: usize,
    pub trigger_selected: bool,
    pub current_idx: usize,
    pub hovered_idx: Option<usize>,
    pub hover_bg: Color32,
}

impl MenuRenderCtx {
    /// 新しいメニュー描画コンテキストを生成します。
    pub fn new(selected_item: usize, trigger_selected: bool, hover_bg: Color32) -> Self {
        Self {
            selected_item,
            trigger_selected,
            current_idx: 0,
            hovered_idx: None,
            hover_bg,
        }
    }

    /// 通常のメニュー項目を描画し、クリックまたはキーボード確定された場合に `true` を返します。
    pub fn item(&mut self, ui: &mut egui::Ui, label: &str, shortcut: &str) -> bool {
        let idx = self.current_idx;
        self.current_idx += 1;
        let is_selected = idx == self.selected_item;

        let shortcut_color = ui.visuals().weak_text_color();
        let mut btn = egui::Button::new(label)
            .min_size(Vec2::new(ui.available_width(), 0.0))
            .stroke(Stroke::NONE);
        if !shortcut.is_empty() {
            btn = btn.shortcut_text(egui::RichText::new(shortcut).color(shortcut_color));
        }
        if is_selected {
            btn = btn.fill(self.hover_bg);
        } else {
            btn = btn.fill(Color32::TRANSPARENT);
        }
        let resp = ui.add(btn);
        if resp.hovered() {
            self.hovered_idx = Some(idx);
        }
        resp.clicked() || (self.trigger_selected && is_selected)
    }

    /// チェック状態付きメニュー項目を描画し、クリックまたはキーボード確定された場合に `true` を返します。
    pub fn toggle_item(
        &mut self,
        ui: &mut egui::Ui,
        checked: &mut bool,
        label: &str,
        shortcut: &str,
    ) -> bool {
        let prefix = if *checked { "✓ " } else { "  " };
        let full_label = format!("{prefix}{label}");
        if self.item(ui, &full_label, shortcut) {
            *checked = !*checked;
            true
        } else {
            false
        }
    }
}

/// Zed 風のメニューポップアップ共通スタイル（固定幅・余白・セパレータ境界線）を適用します。
pub(super) fn apply_menu_popup_style(ui: &mut egui::Ui, width: f32) {
    ui.set_width(width);
    ui.spacing_mut().item_spacing = Vec2::new(0.0, 2.0);
    ui.spacing_mut().button_padding = Vec2::new(8.0, 4.0);
    ui.visuals_mut().popup_shadow = egui::epaint::Shadow::NONE;
    let border_color = ui.visuals().widgets.noninteractive.bg_stroke.color;
    ui.visuals_mut().widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, border_color);
}

/// ファイルパス（ファイル名・拡張子）に応じた絵文字アイコンを返します。
pub(super) fn file_icon_for_path(path: &std::path::Path) -> &'static str {
    if let Some(file_name) = path.file_name().and_then(|n| n.to_str()) {
        match file_name.to_ascii_lowercase().as_str() {
            "cargo.toml" | "cargo.lock" => return "📦",
            "dockerfile" => return "🐳",
            "makefile" => return "🔨",
            ".gitignore" | ".gitattributes" | ".gitmodules" => return "🔀",
            "license" | "license.md" | "license.txt" => return "📜",
            "readme" | "readme.md" | "readme.txt" => return "📖",
            _ => {}
        }
    }

    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .as_deref()
    {
        Some("rs") => "🦀",
        Some("py" | "pyw" | "pyi") => "🐍",
        Some("js" | "mjs" | "cjs" | "jsx") => "🟨",
        Some("ts" | "mts" | "cts" | "tsx") => "🔷",
        Some("html" | "htm") => "🌐",
        Some("css" | "scss" | "sass" | "less") => "🎨",
        Some("json" | "jsonc" | "json5") => "📋",
        Some("toml" | "yaml" | "yml" | "ini" | "cfg" | "conf" | "env") => "⚙",
        Some("md" | "markdown" | "mdx") => "📝",
        Some("csv" | "tsv") => "📊",
        Some("sql" | "db" | "sqlite") => "🗄",
        Some("sh" | "bash" | "zsh" | "fish" | "ps1" | "psm1" | "bat" | "cmd") => "💻",
        Some("c" | "h" | "cpp" | "cc" | "cxx" | "hpp" | "hxx") => "⚡",
        Some("java" | "kt" | "kts") => "☕",
        Some("go") => "🐹",
        Some("rb") => "💎",
        Some("xml" | "svg") => "🏷",
        Some("png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "ico") => "🖼",
        Some("pdf") => "📕",
        Some("zip" | "tar" | "gz" | "xz" | "7z" | "rar") => "🗜",
        Some("exe" | "dll" | "so" | "dylib" | "bin") => "🧩",
        _ => "📄",
    }
}

#[cfg(test)]
mod tests {
    use super::file_icon_for_path;
    use std::path::Path;

    #[test]
    fn test_file_icon_for_path_special_names_and_extensions() {
        assert_eq!(file_icon_for_path(Path::new("Cargo.toml")), "📦");
        assert_eq!(file_icon_for_path(Path::new("README.md")), "📖");
        assert_eq!(file_icon_for_path(Path::new("src/main.rs")), "🦀");
        assert_eq!(file_icon_for_path(Path::new("script.PY")), "🐍");
        assert_eq!(file_icon_for_path(Path::new("notes.md")), "📝");
        assert_eq!(file_icon_for_path(Path::new("config.toml")), "⚙");
        assert_eq!(file_icon_for_path(Path::new("data.csv")), "📊");
        assert_eq!(file_icon_for_path(Path::new("unknown.xyz")), "📄");
    }
}
