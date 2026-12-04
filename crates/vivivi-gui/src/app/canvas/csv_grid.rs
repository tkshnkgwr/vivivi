//! ViVi 4 風インライン CSV/TSV グリッド描画（罫線・ゼブラ背景・数値右寄せ・上部ルーラー）モジュール。

use eframe::egui;
use egui::{Align2, Color32, FontId, Pos2, Rect, Stroke, Vec2};
use unicode_width::UnicodeWidthChar;
use vivivi_modes::csv::{CsvColumnLayout, CsvMode};

use crate::theme::GuiPalette;

/// CSV グリッド表示用のカラーセット（テーマ明暗に応じて自動導出）。
#[derive(Debug, Clone, Copy)]
pub(super) struct CsvGridColors {
    /// 奇数行（1, 3, 5... 行目）のゼブラ背景色
    pub zebra_odd: Color32,
    /// 偶数行（2, 4, 6... 行目）のゼブラ背景色
    pub zebra_even: Color32,
    /// セル縦横グリッド罫線色
    pub grid_line: Color32,
    /// 上部ルーラー背景色
    pub ruler_bg: Color32,
    /// 上部ルーラー文字・目盛り色
    pub ruler_fg: Color32,
    /// 上部ルーラー下端境界線色
    pub ruler_border: Color32,
}

impl CsvGridColors {
    /// 現在の [`GuiPalette`] からライト／ダーク両対応の CSV グリッド配色を生成します。
    pub(super) fn from_palette(pal: &GuiPalette) -> Self {
        if !pal.is_dark {
            // ViVi 4 ライト配色（薄黄ゼブラ＋爽やかな水色グリッド線）
            Self {
                zebra_odd: Color32::from_rgb(255, 255, 218),
                zebra_even: pal.bg_editor,
                grid_line: Color32::from_rgb(96, 176, 232),
                ruler_bg: Color32::from_rgb(224, 224, 224),
                ruler_fg: Color32::from_rgb(38, 38, 38),
                ruler_border: Color32::from_rgb(130, 130, 130),
            }
        } else {
            // ダークテーマ調和配色（控えめな暖色ゼブラ＋落ち着いたシアン罫線）
            Self {
                zebra_odd: GuiPalette::blend(pal.bg_editor, pal.accent_yellow, 0.06),
                zebra_even: pal.bg_editor,
                grid_line: GuiPalette::blend(pal.bg_editor, pal.accent_cyan, 0.38),
                ruler_bg: pal.bg_panel,
                ruler_fg: pal.fg_dimmed,
                ruler_border: pal.border,
            }
        }
    }
}

/// 生 CSV 行をデリミタで分割し、各セルの文字インデックス範囲 `(start, end)` を返します。
pub(super) fn csv_cell_char_ranges(line: &str, delim: char) -> Vec<(usize, usize)> {
    let chars: Vec<char> = line.chars().collect();
    let mut ranges = Vec::new();
    let mut in_quotes = false;
    let mut start = 0usize;
    let mut i = 0usize;
    while i < chars.len() {
        let ch = chars[i];
        if ch == '"' {
            if in_quotes && chars.get(i + 1) == Some(&'"') {
                i += 2;
                continue;
            }
            in_quotes = !in_quotes;
        } else if ch == delim && !in_quotes {
            ranges.push((start, i));
            start = i + 1;
        }
        i += 1;
    }
    ranges.push((start, chars.len()));
    ranges
}

/// CSV グリッド上の視覚列位置から、生 CSV 行の文字インデックスを解決します。
pub(super) fn resolve_csv_grid_char_col(
    csv_mode: &CsvMode,
    raw_line: &str,
    target_vis_col: usize,
) -> usize {
    let cells = csv_mode.grid_cells_for_line(raw_line);
    if cells.is_empty() {
        return 0;
    }
    let delim = csv_mode.options.delimiter.as_char();
    let ranges = csv_cell_char_ranges(raw_line, delim);
    let raw_chars: Vec<char> = raw_line.chars().collect();

    let cell_idx = cells
        .iter()
        .position(|c| target_vis_col < c.start_col + c.total_width)
        .unwrap_or(cells.len() - 1);
    let cell = &cells[cell_idx];
    let (raw_start, raw_end) = ranges
        .get(cell_idx)
        .copied()
        .unwrap_or((0, raw_chars.len()));
    let quote_offset = usize::from(
        csv_mode.options.hide_quotes_in_view
            && raw_end > raw_start + 1
            && raw_chars.get(raw_start) == Some(&'"')
            && raw_chars.get(raw_end.saturating_sub(1)) == Some(&'"'),
    );

    let draw_start_col = if cell.is_numeric {
        cell.start_col + 1 + cell.content_width.saturating_sub(cell.text_width)
    } else {
        cell.start_col + 1
    };

    if target_vis_col <= draw_start_col {
        return (raw_start + quote_offset).min(raw_end);
    }

    let mut cur_col = draw_start_col;
    let mut char_offset = 0usize;
    for ch in cell.text.chars() {
        let cw = UnicodeWidthChar::width(ch).unwrap_or(1).max(1);
        if cur_col + cw > target_vis_col {
            break;
        }
        cur_col += cw;
        char_offset += 1;
    }
    (raw_start + quote_offset + char_offset).min(raw_end)
}

/// エディタウィンドウ上部の桁ルーラー描画用パラメータ。
pub(super) struct CsvRulerArgs<'a> {
    /// ウィンドウ全体の描画矩形
    pub win_rect: Rect,
    /// ガター右端の X 座標
    pub gutter_right_x: f32,
    /// 本文テキスト開始の X 座標
    pub text_start_x: f32,
    /// ルーラー領域の高さ
    pub ruler_height: f32,
    /// 1半角文字あたりの幅 (px)
    pub char_width: f32,
    /// 横スクロール列オフセット
    pub scroll_col: usize,
    /// アクティブウィンドウの現在カーソル桁位置 (0-based)
    pub active_cursor_col: Option<usize>,
    /// 行番号表示が有効かどうか
    pub show_line_numbers: bool,
    /// 描画フォント
    pub font_id: &'a FontId,
    /// GUI カラーパレット
    pub pal: &'a GuiPalette,
    /// CSV グリッド配色セット
    pub colors: &'a CsvGridColors,
}

/// エディタウィンドウ上部の桁ルーラー（`----+----1----+----2...`）を描画します。
///
/// `active_cursor_col` が指定された場合、現在のカーソル表示桁（0-based）をルーラー上で
/// アクセントハイライトし、ガター欄にも 1-based の現在桁番号を表示します。
pub(super) fn draw_csv_ruler(painter: &egui::Painter, args: &CsvRulerArgs<'_>) {
    let win_rect = args.win_rect;
    let gutter_right_x = args.gutter_right_x;
    let text_start_x = args.text_start_x;
    let ruler_height = args.ruler_height;
    let char_width = args.char_width;
    let scroll_col = args.scroll_col;
    let active_cursor_col = args.active_cursor_col;
    let show_line_numbers = args.show_line_numbers;
    let font_id = args.font_id;
    let pal = args.pal;
    let colors = args.colors;

    let ruler_rect = Rect::from_min_size(win_rect.min, Vec2::new(win_rect.width(), ruler_height));
    painter.rect_filled(ruler_rect, 0.0, colors.ruler_bg);

    // ガター欄に現在の 1-based 桁番号を表示（行番号表示時のみ幅が確保されているため描画）
    if show_line_numbers && let Some(cur_col) = active_cursor_col {
        let col_label = format!("{:>4}", cur_col + 1);
        painter.text(
            Pos2::new(win_rect.min.x + 6.0, ruler_rect.min.y),
            Align2::LEFT_TOP,
            col_label,
            font_id.clone(),
            pal.accent_yellow,
        );
    }

    // ガターと本文領域の境界縦線
    painter.line_segment(
        [
            Pos2::new(gutter_right_x, ruler_rect.min.y),
            Pos2::new(gutter_right_x, ruler_rect.max.y),
        ],
        Stroke::new(1.0_f32, colors.ruler_border),
    );

    let visible_cols = ((win_rect.right() - text_start_x) / char_width)
        .ceil()
        .max(0.0) as usize
        + 1;
    let mut ruler_text = String::with_capacity(visible_cols);
    for offset in 0..visible_cols {
        let col_1based = scroll_col + offset + 1;
        let ch = if col_1based.is_multiple_of(10) {
            char::from_digit(((col_1based / 10) % 10) as u32, 10).unwrap_or('0')
        } else if col_1based.is_multiple_of(5) {
            '+'
        } else {
            '-'
        };
        ruler_text.push(ch);
    }

    painter.text(
        Pos2::new(text_start_x, ruler_rect.min.y),
        Align2::LEFT_TOP,
        &ruler_text,
        font_id.clone(),
        colors.ruler_fg,
    );

    // 現在カーソル桁の位置をルーラー上でハイライト
    if let Some(cur_col) = active_cursor_col
        && cur_col >= scroll_col
        && cur_col < scroll_col + visible_cols
    {
        let offset = cur_col - scroll_col;
        let hl_x = text_start_x + (offset as f32) * char_width;
        let hl_rect = Rect::from_min_size(
            Pos2::new(hl_x, ruler_rect.min.y),
            Vec2::new(char_width, ruler_height),
        );
        painter.rect_filled(hl_rect, 0.0, pal.accent_yellow);
        if let Some(ch) = ruler_text.as_bytes().get(offset).map(|&b| b as char) {
            painter.text(
                Pos2::new(hl_x, ruler_rect.min.y),
                Align2::LEFT_TOP,
                ch.encode_utf8(&mut [0u8; 4]),
                font_id.clone(),
                pal.bg_editor,
            );
        }
    }

    // ルーラー下端の境界線
    painter.line_segment(
        [
            Pos2::new(ruler_rect.min.x, ruler_rect.max.y),
            Pos2::new(ruler_rect.max.x, ruler_rect.max.y),
        ],
        Stroke::new(1.0_f32, colors.ruler_border),
    );
}

/// CSV グリッドの 1 行描画用パラメータ。
pub(super) struct CsvGridRowArgs<'a> {
    /// CSV モード状態と整形ロジック
    pub csv_mode: &'a CsvMode,
    /// 全列共通のレイアウト情報
    pub column_layouts: &'a [CsvColumnLayout],
    /// 生の行文字列
    pub raw_line: &'a str,
    /// 行インデックス (0-based)
    pub line_idx: usize,
    /// 行上端の Y 座標
    pub row_y: f32,
    /// ガター右端の X 座標
    pub gutter_right_x: f32,
    /// 本文開始の X 座標
    pub text_start_x: f32,
    /// ウィンドウ右端の X 座標
    pub win_right_x: f32,
    /// 1半角文字あたりの幅 (px)
    pub char_width: f32,
    /// 行高さ (px)
    pub line_height: f32,
    /// 横スクロール列オフセット
    pub scroll_col: usize,
    /// Visual 選択列範囲（開始・終了含む）
    pub col_selection: Option<(usize, usize)>,
    /// 描画フォント
    pub font_id: &'a FontId,
    /// GUI カラーパレット
    pub pal: &'a GuiPalette,
    /// CSV グリッド配色セット
    pub colors: &'a CsvGridColors,
}

/// CSV グリッド表示の1行分（ゼブラ背景・数値右寄せ／文字列左寄せセル・縦横グリッド線）を描画します。
pub(super) fn draw_csv_grid_row<F>(
    painter: &egui::Painter,
    args: &CsvGridRowArgs<'_>,
    mut mark_search_matches: F,
) where
    F: FnMut(&str, &mut [bool]),
{
    let csv_mode = args.csv_mode;
    let column_layouts = args.column_layouts;
    let raw_line = args.raw_line;
    let line_idx = args.line_idx;
    let row_y = args.row_y;
    let gutter_right_x = args.gutter_right_x;
    let text_start_x = args.text_start_x;
    let win_right_x = args.win_right_x;
    let char_width = args.char_width;
    let line_height = args.line_height;
    let scroll_col = args.scroll_col;
    let col_selection = args.col_selection;
    let font_id = args.font_id;
    let pal = args.pal;
    let colors = args.colors;

    let row_rect = Rect::from_min_size(
        Pos2::new(gutter_right_x, row_y),
        Vec2::new((win_right_x - gutter_right_x).max(0.0), line_height),
    );

    let is_full_line_selected = col_selection == Some((0, usize::MAX));
    // 1. ゼブラストライプ背景（奇数行・偶数行の交互塗り分け）
    let row_bg = if is_full_line_selected {
        pal.bg_selection
    } else if line_idx.is_multiple_of(2) {
        colors.zebra_odd
    } else {
        colors.zebra_even
    };
    painter.rect_filled(row_rect, 0.0, row_bg);

    // 2. 各セルのテキスト描画（数値は右寄せ、文字列は左寄せ）
    let cells = csv_mode.grid_cells_for_line(raw_line);
    let delim = csv_mode.options.delimiter.as_char();
    let cell_ranges = csv_cell_char_ranges(raw_line, delim);
    let raw_chars: Vec<char> = raw_line.chars().collect();
    let max_vis_cols = ((win_right_x - text_start_x) / char_width).ceil().max(0.0) as usize + 2;

    for (cell_idx, cell) in cells.iter().enumerate() {
        let cell_end_col = cell.start_col + cell.total_width;
        if cell_end_col <= scroll_col {
            continue;
        }
        if cell.start_col >= scroll_col + max_vis_cols {
            break;
        }

        // 左1桁の余白を確保し、数値セルはコンテンツ領域内で右寄せ
        let draw_start_col = if cell.is_numeric {
            cell.start_col + 1 + cell.content_width.saturating_sub(cell.text_width)
        } else {
            cell.start_col + 1
        };

        let (raw_start, raw_end) = cell_ranges
            .get(cell_idx)
            .copied()
            .unwrap_or((0, raw_chars.len()));
        let quote_offset = usize::from(
            csv_mode.options.hide_quotes_in_view
                && raw_end > raw_start + 1
                && raw_chars.get(raw_start) == Some(&'"')
                && raw_chars.get(raw_end.saturating_sub(1)) == Some(&'"'),
        );

        // セル内検索一致ハイライトの事前判定
        let cell_chars: Vec<char> = cell.text.chars().collect();
        let mut matched_flags = vec![false; cell_chars.len()];
        mark_search_matches(cell.text, &mut matched_flags);

        let mut cur_col = draw_start_col;
        let mut batch: Option<(String, f32)> = None;
        let flush_batch = |b: &mut Option<(String, f32)>| {
            if let Some((text, bx)) = b.take() {
                painter.text(
                    Pos2::new(bx, row_y),
                    Align2::LEFT_TOP,
                    text,
                    font_id.clone(),
                    pal.fg_text,
                );
            }
        };

        for (ci, &ch) in cell_chars.iter().enumerate() {
            let cw = UnicodeWidthChar::width(ch).unwrap_or(1).max(1);
            if cur_col >= scroll_col && cur_col < scroll_col + max_vis_cols {
                let x = text_start_x + ((cur_col - scroll_col) as f32) * char_width;
                let orig_col = raw_start + quote_offset + ci;
                let is_char_selected = !is_full_line_selected
                    && col_selection
                        .is_some_and(|(min_c, max_c)| orig_col >= min_c && orig_col <= max_c);
                if is_char_selected {
                    let sel_rect = Rect::from_min_size(
                        Pos2::new(x, row_y),
                        Vec2::new((cw as f32) * char_width, line_height),
                    );
                    painter.rect_filled(sel_rect, 0.0, pal.bg_selection);
                } else if *matched_flags.get(ci).unwrap_or(&false) {
                    let c = pal.accent_yellow;
                    let hl_rect = Rect::from_min_size(
                        Pos2::new(x, row_y),
                        Vec2::new((cw as f32) * char_width, line_height),
                    );
                    painter.rect_filled(
                        hl_rect,
                        0.0,
                        Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 90),
                    );
                }

                if cw == 1 {
                    if let Some((ref mut text, _)) = batch {
                        text.push(ch);
                    } else {
                        batch = Some((String::from(ch), x));
                    }
                } else {
                    flush_batch(&mut batch);
                    if ch != ' ' {
                        painter.text(
                            Pos2::new(x, row_y),
                            Align2::LEFT_TOP,
                            ch.encode_utf8(&mut [0u8; 4]),
                            font_id.clone(),
                            pal.fg_text,
                        );
                    }
                }
            } else {
                flush_batch(&mut batch);
            }
            cur_col += cw;
        }
        flush_batch(&mut batch);
    }

    // 3. 縦グリッド線の描画（全列共通の境界位置に1px線を引く）
    let grid_stroke = Stroke::new(1.0_f32, colors.grid_line);
    for layout in column_layouts {
        let border_col = layout.start_col + layout.total_width;
        if border_col >= scroll_col && border_col <= scroll_col + max_vis_cols {
            let x = text_start_x + ((border_col - scroll_col) as f32) * char_width;
            painter.line_segment(
                [Pos2::new(x, row_y), Pos2::new(x, row_y + line_height)],
                grid_stroke,
            );
        }
    }

    // 4. 行下端の横グリッド線を描画
    painter.line_segment(
        [
            Pos2::new(gutter_right_x, row_y + line_height),
            Pos2::new(win_right_x, row_y + line_height),
        ],
        grid_stroke,
    );
}
