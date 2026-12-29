//! TUI 設定ポップアップダイアログ (Preferences Dialog) 描画モジュール。
//!
//! Ratatui による中央フローティングウィンドウを用い、
//! 6大カテゴリの設定項目をキーボード（Viキー）で操作・プレビュー・永続化可能にします。

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph},
};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use super::clear_modal_area;
use crate::tui::app::App;

/// 全角文字幅（East Asian Width）を考慮し、指定表示桁数（カラム数）まで空白でパディングします。
fn pad_display_width(s: &str, target_width: usize) -> String {
    let current_width = s.width();
    if current_width >= target_width {
        format!("{s} ")
    } else {
        let padding = " ".repeat(target_width - current_width);
        format!("{s}{padding}")
    }
}

/// 画面サイズに応じて見切れの発生しない最適な中央ポップアップ領域を計算します。
fn calculate_popup_area(area: Rect) -> Rect {
    // 画面幅の約 86% を活用（最小 76 カラム、最大 112 カラム）
    let width = ((area.width as u32 * 86) / 100)
        .clamp(76, 112)
        .min(area.width.saturating_sub(2) as u32) as u16;

    // 画面高さの約 82% を活用（最小 18 行、最大 28 行）
    let height = ((area.height as u32 * 82) / 100)
        .clamp(18, 28)
        .min(area.height.saturating_sub(2) as u32) as u16;

    let x = (area.width.saturating_sub(width)) / 2;
    let y = (area.height.saturating_sub(height)) / 2;

    Rect {
        x: area.x + x,
        y: area.y + y,
        width,
        height,
    }
}

/// TUI 設定ダイアログを描画します。
pub fn render_settings_modal(frame: &mut Frame, app: &App, area: Rect) {
    let popup_area = calculate_popup_area(area);
    let is_ja = app.is_ja();

    // 背景を安全にクリア（全角文字の境界重なり防止）
    clear_modal_area(frame, popup_area);

    let theme_name = &app.config.appearance.theme;
    let title = if is_ja {
        format!(" 設定 - [{theme_name}] ")
    } else {
        format!(" Preferences - [{theme_name}] ")
    };

    let main_block = Block::default()
        .borders(Borders::ALL)
        .border_style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .title(Span::styled(
            title,
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        ));

    let inner = main_block.inner(popup_area);
    frame.render_widget(main_block, popup_area);

    // 内部をメイン領域（上部）と操作ヘルプバー（最下部）に分割
    let chunks = Layout::vertical([
        Constraint::Min(1),    // 設定ペイン領域
        Constraint::Length(1), // 操作ガイド
    ])
    .split(inner);

    // 上部を左右 2 カラム（カテゴリ一覧: 28, 詳細項目: 残り幅）に分割
    let left_width = 28.min(chunks[0].width.saturating_sub(30));
    let col_chunks = Layout::horizontal([
        Constraint::Length(left_width), // 左: カテゴリツリー
        Constraint::Min(1),             // 右: 詳細設定項目
    ])
    .split(chunks[0]);

    // 1. 左ペイン: カテゴリ一覧の描画
    render_categories_pane(frame, app, col_chunks[0]);

    // 2. 右ペイン: 選択中カテゴリの詳細設定項目描画
    render_items_pane(frame, app, col_chunks[1]);

    // 3. 最下部: 操作ヘルプバー
    render_footer_help(frame, is_ja, chunks[1]);
}

/// 左ペイン: 6大カテゴリ一覧（数字・アイコン・名前を垂直整列）
fn render_categories_pane(frame: &mut Frame, app: &App, area: Rect) {
    let is_ja = app.is_ja();
    let categories = if is_ja {
        [
            ("1.", "⚙", "一般"),
            ("2.", "☼", "外観"),
            ("3.", "👁", "不可視文字"),
            ("4.", "✏", "編集"),
            ("5.", "⚒", "ツール"),
            ("6.", "⌨", "キーマップ"),
        ]
    } else {
        [
            ("1.", "⚙", "General"),
            ("2.", "☼", "Appearance"),
            ("3.", "👁", "Invisibles"),
            ("4.", "✏", "Editing"),
            ("5.", "⚒", "Tools"),
            ("6.", "⌨", "Keymap"),
        ]
    };

    let is_focused = !app.tui_settings_in_items;

    let items: Vec<ListItem> = categories
        .iter()
        .enumerate()
        .map(|(idx, (num, icon, name))| {
            let is_selected = idx == app.tui_settings_category;
            let prefix = if is_selected { "▶ " } else { "  " };
            let padded_icon = pad_display_width(icon, 2);
            let text = format!("{prefix}{num} {padded_icon} {name}");

            let style = if is_selected && is_focused {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else if is_selected {
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Gray)
            };

            ListItem::new(Span::styled(text, style))
        })
        .collect();

    let border_color = if is_focused {
        Color::Cyan
    } else {
        Color::DarkGray
    };
    let block = Block::default()
        .borders(Borders::RIGHT)
        .border_style(Style::default().fg(border_color));

    let list = List::new(items).block(block);
    frame.render_widget(list, area);
}

/// 右ペイン: 各カテゴリの詳細項目（ラベル・現在値・説明を垂直整列）
fn render_items_pane(frame: &mut Frame, app: &App, area: Rect) {
    let is_focused = app.tui_settings_in_items;
    let selected_item = app.tui_settings_item;

    let items_data = get_category_items(app, app.tui_settings_category);

    let right_width = area.width as usize;
    let label_target_width = 30;
    let val_target_width = if right_width >= 72 { 22 } else { 18 };

    let list_items: Vec<ListItem> = items_data
        .iter()
        .enumerate()
        .map(|(idx, (label, val, desc))| {
            let is_selected = idx == selected_item;
            let prefix = if is_selected { "● " } else { "  " };

            let row_style = if is_selected && is_focused {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else if is_selected {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };

            let padded_label = pad_display_width(label, label_target_width);
            let padded_val = pad_display_width(val, val_target_width);

            let consumed = 2 + label_target_width + val_target_width + 1;
            let desc_avail = right_width.saturating_sub(consumed);
            let formatted_desc = if desc_avail > 0 {
                let mut truncated = String::new();
                let mut cur_w = 0;
                for ch in desc.chars() {
                    let w = UnicodeWidthChar::width(ch).unwrap_or(1);
                    if cur_w + w > desc_avail {
                        break;
                    }
                    truncated.push(ch);
                    cur_w += w;
                }
                format!(" {truncated}")
            } else {
                String::new()
            };

            let line = Line::from(vec![
                Span::styled(prefix, row_style),
                Span::styled(padded_label, row_style),
                Span::styled(
                    padded_val,
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(formatted_desc, Style::default().fg(Color::DarkGray)),
            ]);

            ListItem::new(line)
        })
        .collect();

    let list = List::new(list_items);
    frame.render_widget(list, area);
}

/// カテゴリインデックスに応じた項目リストを取得します: `(ラベル, 現在値, 説明)`
pub fn get_category_items(app: &App, category_idx: usize) -> Vec<(String, String, String)> {
    let cfg = &app.config;
    let is_ja = app.is_ja();
    let tr = |ja: &'static str, en: &'static str| crate::i18n::tr(is_ja, ja, en).to_string();
    match category_idx {
        0 => vec![
            (
                tr("文字エンコーディング", "Default Encoding"),
                format!("[ {} ]", cfg.general.default_encoding),
                "utf-8 / sjis / euc-jp".to_string(),
            ),
            (
                tr("デフォルト改行形式", "Default Line Ending"),
                format!("[ {} ]", cfg.general.default_fileformat),
                "unix (LF) / dos (CRLF)".to_string(),
            ),
            (
                tr("クリップボード同期", "Clipboard Sync"),
                format!("[ {} ]", cfg.general.clipboard),
                "none / unnamed / unnamedplus".to_string(),
            ),
            (
                tr("クラッシュリカバリ", "Crash Recovery"),
                format!("[{}]", if cfg.general.crash_recovery { "x" } else { " " }),
                tr("異常終了時自動スワップ保存", "Auto-save swap files"),
            ),
            (
                tr("自動更新確認", "Check for Updates"),
                format!("[{}]", if cfg.general.check_update { "x" } else { " " }),
                tr("起動時の新版チェック", "Check on startup"),
            ),
            (
                tr("表示言語", "Display Language"),
                tr("[ 日本語 ]", "[ English ]"),
                tr("ja / en (Space切替)", "ja / en (Space to toggle)"),
            ),
        ],
        1 => vec![
            (
                tr("カラーテーマ", "Color Theme"),
                format!("[ {} ]", cfg.appearance.theme),
                if is_ja {
                    format!(
                        "{}: {} (Space切替)",
                        app.active_theme.variant_label(),
                        app.active_theme.display_description_for(true)
                    )
                } else {
                    format!(
                        "{}: {} (Space)",
                        app.active_theme.variant_label(),
                        app.active_theme.display_description_for(false)
                    )
                },
            ),
            (
                tr("行番号表示", "Line Numbers"),
                format!("[{}]", if app.show_line_numbers { "x" } else { " " }),
                ":set nu / :set nonu".to_string(),
            ),
            (
                tr("相対行番号", "Relative Numbers"),
                format!("[{}]", if app.relative_number { "x" } else { " " }),
                ":set rnu / :set nornu".to_string(),
            ),
            (
                tr("行折り返し", "Word Wrap"),
                format!("[{}]", if app.wrap { "x" } else { " " }),
                ":set wrap / :set nowrap".to_string(),
            ),
            (
                tr("変更行ガター強調", "Change Markers"),
                format!("[{}]", if app.change_tracker.enabled { "x" } else { " " }),
                tr("黄:未保存, 緑:保存済み", "Yellow:unsaved, Green:saved"),
            ),
            (
                tr("ミニマップ表示 (GUI)", "Show Minimap (GUI)"),
                format!(
                    "[{}]",
                    if cfg.appearance.gui.show_minimap {
                        "x"
                    } else {
                        " "
                    }
                ),
                ":set minimap".to_string(),
            ),
        ],
        2 => vec![
            (
                tr("不可視文字表示", "Show Invisibles"),
                format!(
                    "[{}]",
                    if app.list_chars_config.enabled {
                        "x"
                    } else {
                        " "
                    }
                ),
                ":set list / :set nolist".to_string(),
            ),
            (
                tr("全角スペース強調", "Full-width Space"),
                format!("[ {} ]", cfg.invisibles.zenkaku_space),
                tr("全角2マス幅強調表示", "2-cell highlight"),
            ),
            (
                tr("半角スペース記号", "Space Glyph"),
                format!("[ {} ]", cfg.invisibles.space),
                ":set listchars=space:·".to_string(),
            ),
            (
                tr("タブ文字表示記号", "Tab Glyph"),
                format!("[ {} ]", cfg.invisibles.tab),
                ":set listchars=tab:▸---".to_string(),
            ),
            (
                tr("改行記号", "EOL Glyph"),
                format!("[ {} ]", cfg.invisibles.eol),
                ":set listchars=eol:$".to_string(),
            ),
        ],
        3 => vec![
            (
                tr("タブ幅", "Tab Width"),
                if is_ja {
                    format!("[ {} マス ]", app.tab_width)
                } else {
                    format!("[ {} cols ]", app.tab_width)
                },
                tr(":set ts=N (Spaceで+2)", ":set ts=N (Space +2)"),
            ),
            (
                tr("スペース展開", "Expand Tab"),
                format!("[{}]", if cfg.editing.expand_tab { "x" } else { " " }),
                tr("Tab入力を空白へ展開", "Insert spaces on Tab"),
            ),
            (
                tr("罫線保護編集", "Keisen Protect"),
                format!("[{}]", if cfg.editing.keisen_protect { "x" } else { " " }),
                tr("枠線内文字伸縮保護", "Keep box borders aligned"),
            ),
            (
                tr("対応括弧の強調表示 (%)", "Match Brackets (%)"),
                format!("[{}]", if cfg.editing.match_paren { "x" } else { " " }),
                tr("対応ペアハイライト", "Highlight bracket pairs"),
            ),
            (
                tr("動的補完大文字同一視", "Dabbrev Ignore Case"),
                format!(
                    "[{}]",
                    if cfg.editing.dabbrev_ignorecase {
                        "x"
                    } else {
                        " "
                    }
                ),
                tr("dabbrev 大文字小文字無視", "Case-insensitive dabbrev"),
            ),
            (
                tr("検索大文字同一視", "Search Ignore Case"),
                format!("[{}]", if cfg.editing.ignorecase { "x" } else { " " }),
                ":set ignorecase".to_string(),
            ),
            (
                tr("スマートケース", "Smart Case"),
                format!("[{}]", if cfg.editing.smartcase { "x" } else { " " }),
                ":set smartcase".to_string(),
            ),
            (
                tr("保存時末尾空白削除", "Trim on Save"),
                format!("[{}]", if cfg.editing.trim_on_save { "x" } else { " " }),
                ":set trim / :set notrim".to_string(),
            ),
        ],
        4 => vec![
            (
                tr("文字削除落下演出", "Delete Particles"),
                format!(
                    "[{}]",
                    if cfg.appearance.gui.enable_gravity_drop {
                        "x"
                    } else {
                        " "
                    }
                ),
                tr("OpenViVi 物理落下ギミック", "Gravity drop animation"),
            ),
            (
                tr("省電力制御", "Reactive Idle Sleep"),
                format!(
                    "[{}]",
                    if cfg.appearance.gui.reactive_idle_sleep {
                        "x"
                    } else {
                        " "
                    }
                ),
                tr("アイドル時 CPU 0% 制御", "0% CPU when idle"),
            ),
            (
                tr("Migemo ローマ字検索", "Migemo Romaji Search"),
                tr("[ 有効 (g/) ]", "[ Enabled (g/) ]"),
                tr("内蔵辞書による高速検索", "Built-in romaji dictionary"),
            ),
            (
                tr("ダイナミックマクロ", "Dynamic Macro"),
                tr("[ 有効 (Alt-M) ]", "[ Enabled (Alt-M) ]"),
                tr("直前の反復打鍵を自動再現", "Auto-repeat recent edits"),
            ),
            (
                tr("字句編集予測 (LexEdit)", "LexEdit Prediction"),
                tr("[ 有効 (Ctrl-J) ]", "[ Enabled (Ctrl-J) ]"),
                tr("バッファ文脈からの自動予測", "Context token prediction"),
            ),
        ],
        _ => vec![
            (
                tr("Normal: 移動", "Normal: Move"),
                "h, j, k, l".to_string(),
                tr("左, 下, 上, 右 移動", "Left, Down, Up, Right"),
            ),
            (
                tr("Normal: モード切替", "Normal: Modes"),
                "i, a, o, v, V, Ctrl-v".to_string(),
                tr("挿入, 追記, 行追加, 選択", "Insert, Append, Line, Visual"),
            ),
            (
                tr("Normal: アンドゥ/リドゥ", "Normal: Undo/Redo"),
                "u / Ctrl-r".to_string(),
                tr("元に戻す / やり直す", "Undo / Redo"),
            ),
            (
                tr("Normal: 設定ダイアログ", "Normal: Preferences"),
                ":preferences / :settings".to_string(),
                tr("本設定パネルを開く", "Open this dialog"),
            ),
            (
                tr("Normal: ファイラー", "Normal: Filer"),
                ":filer".to_string(),
                tr("2ペイン・ファイラー起動", "Launch 2-pane filer"),
            ),
            (
                tr("Insert: 予測・補完", "Insert: Assist"),
                "Ctrl-j, Ctrl-;, Ctrl-l".to_string(),
                "LexEdit, Abbrev, Dabbrev".to_string(),
            ),
        ],
    }
}

/// 最下部: 操作ヘルプバー
fn render_footer_help(frame: &mut Frame, is_ja: bool, area: Rect) {
    let help_text = crate::i18n::tr(
        is_ja,
        " [j/k]:移動  [h/l/Tab]:ペイン切替  [Space]:トグル/変更  [s]:保存して閉じる  [Esc/q]:閉じる ",
        " [j/k]:Move  [h/l/Tab]:Pane  [Space]:Toggle  [s]:Save & Close  [Esc/q]:Close ",
    );
    let help_line = Line::from(vec![Span::styled(
        help_text,
        Style::default().fg(Color::Black).bg(Color::Cyan),
    )]);
    let paragraph = Paragraph::new(help_line);
    frame.render_widget(paragraph, area);
}
