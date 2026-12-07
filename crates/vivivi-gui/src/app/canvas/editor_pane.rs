//! 分割エディタウィンドウペインのクリック判定・行/テキストグリッド描画モジュール。

use eframe::egui;
use egui::{Align2, Color32, FontId, Pos2, Rect, Stroke, Vec2};
use unicode_width::UnicodeWidthChar;
use vivivi_core::CursorPosition;
use vivivi_modes::{LineChangeState, TokenType};
use vivivi_vi::ViMode;

use super::super::ViviviGuiApp;
use super::csv_grid::{
    CsvGridColors, CsvGridRowArgs, CsvRulerArgs, draw_csv_grid_row, draw_csv_ruler,
    resolve_csv_grid_char_col,
};
use super::cursor::CursorRenderArgs;
use super::helpers::{
    advance_wrap_cursor, char_display_width, compute_line_syntax_key, compute_wrapped_local_col,
    count_line_visual_rows, count_line_visual_rows_with_preedit, draw_keisen_glyph,
    resolve_wrapped_char_col,
};

/// エディタキャンバスへ渡すマウスポインター入力状態。
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct EditorPointerInput {
    /// マウス左ボタン押下開始位置
    pub pressed_pos: Option<Pos2>,
    /// マウス左ボタン押下中（ドラッグ中）の現在位置
    pub drag_pos: Option<Pos2>,
    /// Shift キーが押下されているか
    pub shift_held: bool,
    /// マウス左ボタンが押下中か
    pub primary_down: bool,
    /// ダブルクリックが検出されたか
    pub double_clicked: bool,
    /// トリプルクリックが検出されたか
    pub triple_clicked: bool,
}

/// 分割ウィンドウペイン描画に必要な共有パラメータ。
pub(super) struct PaneRenderParams<'a> {
    /// 分割ウィンドウの総数
    pub window_count: usize,
    /// 現在のポインター入力状態
    pub pointer_input: EditorPointerInput,
    /// 本文等幅フォント
    pub font_id: &'a FontId,
    /// 1半角文字あたりの幅 (px)
    pub char_width: f32,
    /// 1行の高さ (px)
    pub line_height: f32,
    /// ペイン内上下左右パディング (px)
    pub padding: f32,
    /// バッファ総行数
    pub total_lines: usize,
    /// カーソル位置に対応する括弧ペア位置
    pub paren_positions: Option<(CursorPosition, CursorPosition)>,
    /// GUI カラーパレット
    pub pal: &'a crate::theme::GuiPalette,
}

/// 1つのエディタペイン内のレイアウト座標・表示幅キャッシュ。
#[derive(Clone, Copy)]
struct PaneGeometry {
    win_rect: Rect,
    gutter_rect: Rect,
    ruler_height: f32,
    show_ruler: bool,
    csv_active: bool,
    text_start_x: f32,
    text_start_y: f32,
    char_width: f32,
    line_height: f32,
    padding: f32,
    wrap_cols: Option<usize>,
    visible_lines: usize,
}

/// 行描画ループ内で毎フレーム再利用するヒープ削減用スクラッチバッファ群。
#[derive(Default)]
struct LineScratchBuffers {
    chars: Vec<char>,
    char_colors: Vec<Color32>,
    search_matched: Vec<bool>,
    visual_selected: Vec<bool>,
    zenkaku_spaces: Vec<bool>,
    orig_to_disp: Option<Vec<(usize, usize)>>,
}

/// 検索一致の文字インデックス範囲を書き出すコールバック型エイリアス。
type SearchMatcherFn<'a> = &'a dyn Fn(&str, &mut Vec<(usize, usize)>);

/// 描画中のウィンドウ単位の状態コンテキスト。
struct PaneRenderState<'a> {
    is_active_window: bool,
    cur: CursorPosition,
    scroll: (usize, usize),
    tab_width: usize,
    mark_search: SearchMatcherFn<'a>,
    font_id: &'a FontId,
    pal: &'a crate::theme::GuiPalette,
}

/// 1行分のセルグリッドおよび IME Preedit 描画に必要なパラメータ。
struct LineCellRenderContext<'a> {
    painter: &'a egui::Painter,
    geom: &'a PaneGeometry,
    params: &'a PaneRenderParams<'a>,
    line_idx: usize,
    vis_row: usize,
    scroll_col: usize,
    tab_width: usize,
    is_active_window: bool,
    is_current_line: bool,
    mapped_cur_col: usize,
}

/// 不可視文字展開後の表示文字インデックスを元の論理行の文字インデックスへ逆マップします。
fn map_display_col_to_original(orig_to_disp: &[(usize, usize)], disp_idx: usize) -> usize {
    for (orig_idx, &(ds, de)) in orig_to_disp.iter().enumerate() {
        if disp_idx < de || (disp_idx == ds && ds == de) {
            return orig_idx;
        }
    }
    orig_to_disp.len()
}

/// 指定行・列位置の単語範囲 `(start_col, end_col)`（両端含む）を返します。
fn resolve_word_range(line_str: &str, col: usize) -> (usize, usize) {
    let chars: Vec<char> = line_str.chars().collect();
    if chars.is_empty() {
        return (0, 0);
    }
    let idx = col.min(chars.len() - 1);
    #[derive(PartialEq, Eq)]
    enum CharClass {
        Space,
        Word,
        Punct,
    }
    let classify = |ch: char| {
        if ch.is_whitespace() {
            CharClass::Space
        } else if ch.is_alphanumeric() || ch == '_' {
            CharClass::Word
        } else {
            CharClass::Punct
        }
    };
    let target_class = classify(chars[idx]);
    let mut start = idx;
    while start > 0 && classify(chars[start - 1]) == target_class {
        start -= 1;
    }
    let mut end = idx;
    while end + 1 < chars.len() && classify(chars[end + 1]) == target_class {
        end += 1;
    }
    (start, end)
}

impl ViviviGuiApp {
    /// ペイン全体の座標・ガター矩形・折り返し列数・可視行数を算出します。
    fn compute_pane_geometry(&self, win_rect: Rect, params: &PaneRenderParams<'_>) -> PaneGeometry {
        let gutter_cols = if self.core.show_line_numbers {
            6.5
        } else {
            2.0
        };
        let gutter_px = gutter_cols * params.char_width;
        let csv_active = self.core.is_csv_active;
        let show_ruler = self.core.show_ruler || csv_active;
        let ruler_height = if show_ruler { params.line_height } else { 0.0 };
        let text_start_x = win_rect.min.x + params.padding + gutter_px;
        let text_start_y = if show_ruler {
            win_rect.min.y + ruler_height
        } else {
            win_rect.min.y + params.padding
        };
        let wrap_cols = if self.core.wrap && !csv_active {
            let text_area_w =
                (win_rect.right() - text_start_x - params.padding).max(params.char_width * 2.0);
            Some((text_area_w / params.char_width).floor().max(2.0) as usize)
        } else {
            None
        };
        let gutter_top_y = win_rect.min.y + ruler_height;
        let gutter_rect = Rect::from_min_size(
            Pos2::new(win_rect.min.x, gutter_top_y),
            Vec2::new(
                params.padding + gutter_px - 4.0,
                (win_rect.height() - ruler_height).max(0.0),
            ),
        );
        // 本文領域の上端はルーラー表示時 `win_rect.min.y + ruler_height`、非表示時 `win_rect.min.y + params.padding`、
        // 下端は共通で `win_rect.bottom() - params.padding` として可視行数を算出します。
        let text_area_h = (win_rect.bottom() - text_start_y - params.padding).max(0.0);
        let visible_lines = (text_area_h / params.line_height).floor().max(1.0) as usize;

        PaneGeometry {
            win_rect,
            gutter_rect,
            ruler_height,
            show_ruler,
            csv_active,
            text_start_x,
            text_start_y,
            char_width: params.char_width,
            line_height: params.line_height,
            padding: params.padding,
            wrap_cols,
            visible_lines,
        }
    }

    /// 折り返し (`wrap`) 有効時のポインター座標を論理カーソル位置 `(line, col)` に解決します。
    fn resolve_wrapped_pointer_pos(
        &self,
        clicked_vis_row: usize,
        clicked_vis_col: usize,
        tab_w: usize,
        max_cols: usize,
    ) -> (usize, usize) {
        let mut cur_line = self.core.scroll.0;
        let mut rem_rows = clicked_vis_row;
        let max_line_idx = self.core.buffer.line_count().saturating_sub(1);
        let mut target_sub_row = 0usize;
        let use_invisibles = self.core.list_chars_config.enabled && !self.core.is_csv_active;
        while cur_line < max_line_idx {
            if self.core.vi.fold_manager.is_line_hidden(cur_line + 1) {
                cur_line += 1;
                continue;
            }
            let raw_line = self.core.buffer.get_line(cur_line).unwrap_or_default();
            let line_chars: Vec<char> = if let Some(ph) = self
                .core
                .vi
                .fold_manager
                .get_fold_placeholder(cur_line + 1, &raw_line)
            {
                ph.chars().collect()
            } else if use_invisibles {
                vivivi_modes::format_line_invisibles(&raw_line, tab_w, &self.core.list_chars_config)
                    .into_iter()
                    .map(|c| c.ch)
                    .collect()
            } else {
                raw_line.chars().collect()
            };
            let row_span = count_line_visual_rows(&line_chars, tab_w, Some(max_cols));
            if rem_rows < row_span {
                target_sub_row = rem_rows;
                break;
            }
            rem_rows -= row_span;
            cur_line += 1;
        }
        if cur_line >= max_line_idx {
            cur_line = max_line_idx;
            target_sub_row = rem_rows;
        }
        let resolved = self
            .core
            .buffer
            .get_line(cur_line)
            .map(|s| {
                let is_fold_start = self
                    .core
                    .vi
                    .fold_manager
                    .get_fold_placeholder(cur_line + 1, &s)
                    .is_some();
                if use_invisibles && !is_fold_start {
                    let disp_str: String = vivivi_modes::format_line_invisibles(
                        &s,
                        tab_w,
                        &self.core.list_chars_config,
                    )
                    .into_iter()
                    .map(|c| c.ch)
                    .collect();
                    let disp_idx = resolve_wrapped_char_col(
                        &disp_str,
                        tab_w,
                        max_cols,
                        target_sub_row,
                        clicked_vis_col,
                    );
                    let orig_to_disp = vivivi_modes::map_original_to_invisible_ranges(
                        &s,
                        tab_w,
                        &self.core.list_chars_config,
                    );
                    map_display_col_to_original(&orig_to_disp, disp_idx)
                } else {
                    resolve_wrapped_char_col(&s, tab_w, max_cols, target_sub_row, clicked_vis_col)
                }
            })
            .unwrap_or(0);
        (cur_line, resolved)
    }

    /// 非折り返し (`nowrap`) 時のポインター座標を論理カーソル位置 `(line, col)` に解決します。
    fn resolve_nowrap_pointer_pos(
        &self,
        clicked_vis_row: usize,
        clicked_vis_col: usize,
        tab_w: usize,
    ) -> (usize, usize) {
        let max_line_idx = self.core.buffer.line_count().saturating_sub(1);
        let mut target_line = self.core.scroll.0.min(max_line_idx);
        let mut rem_rows = clicked_vis_row;
        // 折り畳みで非表示の行を飛ばしながら可視行カウントを進める
        while target_line < max_line_idx {
            if self.core.vi.fold_manager.is_line_hidden(target_line + 1) {
                target_line += 1;
                continue;
            }
            if rem_rows == 0 {
                break;
            }
            rem_rows -= 1;
            target_line += 1;
        }
        target_line = target_line.min(max_line_idx);

        let target_vis_col = self.core.scroll.1 + clicked_vis_col;
        let resolved_col = if let Some(line_str) = self.core.buffer.get_line(target_line) {
            let is_fold_start = self
                .core
                .vi
                .fold_manager
                .get_fold_placeholder(target_line + 1, &line_str)
                .is_some();
            if self.core.is_csv_active
                && target_line != self.core.cursor_pos().line
                && !is_fold_start
            {
                resolve_csv_grid_char_col(&self.core.csv_mode, &line_str, target_vis_col)
            } else if self.core.list_chars_config.enabled
                && !self.core.is_csv_active
                && !is_fold_start
            {
                let inv_chars = vivivi_modes::format_line_invisibles(
                    &line_str,
                    tab_w,
                    &self.core.list_chars_config,
                );
                let mut cur_vcol = 0;
                let mut disp_idx = 0;
                for (c_idx, item) in inv_chars.iter().enumerate() {
                    let w = char_display_width(item.ch, cur_vcol, tab_w);
                    if cur_vcol + w > target_vis_col {
                        disp_idx = c_idx;
                        break;
                    }
                    cur_vcol += w;
                    disp_idx = c_idx + 1;
                }
                let orig_to_disp = vivivi_modes::map_original_to_invisible_ranges(
                    &line_str,
                    tab_w,
                    &self.core.list_chars_config,
                );
                map_display_col_to_original(&orig_to_disp, disp_idx)
            } else {
                let mut cur_vcol = 0;
                let mut found_idx = 0;
                for (c_idx, ch) in line_str.chars().enumerate() {
                    let w = char_display_width(ch, cur_vcol, tab_w);
                    if cur_vcol + w > target_vis_col {
                        found_idx = c_idx;
                        break;
                    }
                    cur_vcol += w;
                    found_idx = c_idx + 1;
                }
                found_idx
            }
        } else {
            0
        };
        (target_line, resolved_col)
    }

    /// スクリーン座標からバッファ上のカーソル位置 `(line, col)` を解決します。
    fn resolve_pointer_position(&self, pos: Pos2, geom: &PaneGeometry) -> CursorPosition {
        let clicked_vis_row = ((pos.y - geom.text_start_y) / geom.line_height)
            .floor()
            .max(0.0) as usize;
        let clicked_vis_col = ((pos.x - geom.text_start_x) / geom.char_width)
            .floor()
            .max(0.0) as usize;
        let tab_w = self.core.tab_width.max(1);

        let (target_line, resolved_col) = if let Some(max_cols) = geom.wrap_cols {
            self.resolve_wrapped_pointer_pos(clicked_vis_row, clicked_vis_col, tab_w, max_cols)
        } else {
            self.resolve_nowrap_pointer_pos(clicked_vis_row, clicked_vis_col, tab_w)
        };

        CursorPosition::new(target_line, resolved_col)
    }

    /// ウィンドウ上のマウス押下・ドラッグ・Shift+クリックを処理し、フォーカス移動と範囲選択を更新します。
    fn handle_window_pointer(
        &mut self,
        win_idx: usize,
        pointer: EditorPointerInput,
        geom: &PaneGeometry,
    ) {
        let win_rect = geom.win_rect;

        if pointer.triple_clicked
            && let Some(pos) = pointer.drag_pos.or(pointer.pressed_pos)
            && win_rect.contains(pos)
        {
            self.core.switch_to_window(win_idx);
            if pos.x < geom.text_start_x || pos.y < geom.text_start_y {
                self.mouse_drag_window = None;
                return;
            }
            let target = self.resolve_pointer_position(pos, geom);
            let last_col = self
                .core
                .buffer
                .get_line(target.line)
                .map(|s| s.chars().count().saturating_sub(1))
                .unwrap_or(0);
            self.core.cursor.anchor = Some(CursorPosition::new(target.line, 0));
            self.core.cursor.pos = CursorPosition::new(target.line, last_col);
            self.core.clamp_cursor();
            self.core.vi.set_mode(ViMode::VisualLine);
            self.mouse_drag_window = None;
            return;
        }

        if pointer.double_clicked
            && let Some(pos) = pointer.drag_pos.or(pointer.pressed_pos)
            && win_rect.contains(pos)
        {
            self.core.switch_to_window(win_idx);
            if pos.x < geom.text_start_x || pos.y < geom.text_start_y {
                self.mouse_drag_window = None;
                return;
            }
            let target = self.resolve_pointer_position(pos, geom);
            let line_str = self.core.buffer.get_line(target.line).unwrap_or_default();
            let (w_start, w_end) = resolve_word_range(&line_str, target.col);
            self.core.cursor.anchor = Some(CursorPosition::new(target.line, w_start));
            self.core.cursor.pos = CursorPosition::new(target.line, w_end);
            self.core.clamp_cursor();
            self.core.vi.set_mode(ViMode::Visual);
            self.mouse_drag_window = None;
            return;
        }

        if let Some(press_pos) = pointer.pressed_pos
            && win_rect.contains(press_pos)
        {
            self.core.switch_to_window(win_idx);
            if press_pos.x < geom.text_start_x || press_pos.y < geom.text_start_y {
                self.mouse_drag_window = None;
                return;
            }
            let target = self.resolve_pointer_position(press_pos, geom);
            if pointer.shift_held {
                if self.core.cursor.anchor.is_none() {
                    self.core.cursor.anchor = Some(self.core.cursor.pos);
                }
                self.core.cursor.pos = target;
                self.core.clamp_cursor();
                self.core.vi.set_mode(ViMode::Visual);
            } else {
                self.core.cursor.anchor = None;
                if self.core.mode().is_visual() {
                    self.core.vi.set_mode(ViMode::Normal);
                }
                self.core.cursor.pos = target;
                self.core.clamp_cursor();
            }
            self.mouse_drag_window = Some(win_idx);
            return;
        }

        if pointer.pressed_pos.is_none()
            && pointer.primary_down
            && self.mouse_drag_window == Some(win_idx)
            && let Some(raw_pos) = pointer.drag_pos
        {
            // ドラッグがウィンドウ上下端を超えた場合は自動スクロール
            if raw_pos.y < win_rect.min.y {
                self.core.scroll.0 = self.core.scroll.0.saturating_sub(1);
            } else if raw_pos.y > win_rect.max.y {
                let max_line = self.core.buffer.line_count().saturating_sub(1);
                if self.core.scroll.0 < max_line {
                    self.core.scroll.0 += 1;
                }
            }
            let clamped = Pos2::new(
                raw_pos.x.clamp(win_rect.min.x, win_rect.max.x),
                raw_pos.y.clamp(win_rect.min.y, win_rect.max.y),
            );
            let target = self.resolve_pointer_position(clamped, geom);
            if target != self.core.cursor.pos {
                if self.core.cursor.anchor.is_none() {
                    self.core.cursor.anchor = Some(self.core.cursor.pos);
                }
                self.core.cursor.pos = target;
                self.core.clamp_cursor();
                self.core.vi.set_mode(ViMode::Visual);
            }
        }
    }

    /// ペイン背景・ガター背景および上部ルーラーを描画します。
    fn draw_pane_background_and_ruler(
        &self,
        painter: &egui::Painter,
        geom: &PaneGeometry,
        state: &PaneRenderState<'_>,
        csv_colors: &CsvGridColors,
    ) {
        let pal = state.pal;
        painter.rect_filled(geom.win_rect, 0.0, pal.bg_editor);
        painter.rect_filled(geom.gutter_rect, 0.0, pal.bg_gutter);
        painter.line_segment(
            [
                geom.gutter_rect.right_top(),
                geom.gutter_rect.right_bottom(),
            ],
            Stroke::new(1.0_f32, pal.bg_statusline),
        );

        if geom.show_ruler {
            let ruler_scroll_col = if geom.wrap_cols.is_some() {
                0
            } else {
                state.scroll.1
            };
            let active_ruler_col = if state.is_active_window {
                Some(if let Some(max_c) = geom.wrap_cols {
                    let line_str = self
                        .core
                        .buffer
                        .get_line(state.cur.line)
                        .unwrap_or_default();
                    compute_wrapped_local_col(&line_str, state.cur.col, state.tab_width, max_c)
                } else {
                    self.core.visual_col_at(state.cur.line, state.cur.col)
                })
            } else {
                None
            };
            draw_csv_ruler(
                painter,
                &CsvRulerArgs {
                    win_rect: geom.win_rect,
                    gutter_right_x: geom.gutter_rect.right(),
                    text_start_x: geom.text_start_x,
                    ruler_height: geom.ruler_height,
                    char_width: geom.char_width,
                    scroll_col: ruler_scroll_col,
                    active_cursor_col: active_ruler_col,
                    show_line_numbers: self.core.show_line_numbers,
                    font_id: state.font_id,
                    pal,
                    colors: csv_colors,
                },
            );
        }
    }

    /// ガター欄に行番号と変更追跡マーカー（追加・修正・保存済み変更）を描画します。
    fn draw_gutter_line_and_marker(
        &self,
        painter: &egui::Painter,
        geom: &PaneGeometry,
        state: &PaneRenderState<'_>,
        line_idx: usize,
        row_y: f32,
        raw_line: &str,
    ) {
        let pal = state.pal;
        let is_current_line = line_idx == state.cur.line;

        if self.core.show_line_numbers {
            let line_num_val = if self.core.relative_number && !is_current_line {
                (line_idx as isize - state.cur.line as isize).unsigned_abs()
            } else {
                line_idx + 1
            };
            let line_num_str = format!("{:>4}", line_num_val);
            let num_color = if is_current_line && state.is_active_window {
                pal.accent_yellow
            } else {
                pal.fg_linenumber
            };
            painter.text(
                Pos2::new(geom.win_rect.min.x + geom.padding, row_y),
                Align2::LEFT_TOP,
                line_num_str,
                state.font_id.clone(),
                num_color,
            );
        }

        let marker = self.core.change_tracker.marker_at(line_idx, raw_line);
        let marker_color = match marker {
            LineChangeState::Added | LineChangeState::Modified => Some(pal.gutter_modified),
            LineChangeState::SavedModified => Some(pal.gutter_saved),
            LineChangeState::Unchanged => None,
        };
        if let Some(mc) = marker_color {
            let marker_rect = Rect::from_min_size(
                Pos2::new(geom.gutter_rect.right() - 3.0, row_y + 2.0),
                Vec2::new(2.5, geom.line_height - 4.0),
            );
            painter.rect_filled(marker_rect, 1.0, mc);
        }
    }

    /// CSV グリッド行向けの Visual 選択列範囲を算出します。
    fn compute_csv_row_selection(
        &self,
        line_idx: usize,
        is_active_window: bool,
        cur: CursorPosition,
    ) -> Option<(usize, usize)> {
        if !is_active_window {
            return None;
        }
        let anchor = self.core.cursor.anchor?;
        let min_l = anchor.line.min(cur.line);
        let max_l = anchor.line.max(cur.line);
        if line_idx < min_l || line_idx > max_l {
            return None;
        }
        match self.core.mode() {
            ViMode::VisualLine => Some((0, usize::MAX)),
            ViMode::VisualBlock => Some((anchor.col.min(cur.col), anchor.col.max(cur.col))),
            ViMode::Visual => {
                if min_l == max_l {
                    Some((anchor.col.min(cur.col), anchor.col.max(cur.col)))
                } else if line_idx == min_l {
                    let sc = if anchor.line <= cur.line {
                        anchor.col
                    } else {
                        cur.col
                    };
                    Some((sc, usize::MAX))
                } else if line_idx == max_l {
                    let ec = if anchor.line >= cur.line {
                        anchor.col
                    } else {
                        cur.col
                    };
                    Some((0, ec))
                } else {
                    Some((0, usize::MAX))
                }
            }
            _ => None,
        }
    }

    /// 1行分の表示文字列・シンタックス色・検索一致・Visual 選択状態・全角空白情報を構築し、
    /// マップ後のカーソル列インデックスを返します。
    fn prepare_line_visual_buffers(
        &mut self,
        line_idx: usize,
        raw_line: &str,
        fold_placeholder: Option<String>,
        state: &PaneRenderState<'_>,
        bufs: &mut LineScratchBuffers,
    ) -> usize {
        let cur = state.cur;
        let is_current_line = line_idx == cur.line;
        let tab_width = state.tab_width;
        let pal = state.pal;
        let csv_active = self.core.is_csv_active;
        let is_fold_start = fold_placeholder.is_some();

        let display_line = if csv_active {
            self.core.csv_mode.format_line(raw_line, is_current_line)
        } else {
            raw_line.to_string()
        };

        let (processed_line, inv_info) = if let Some(ph) = fold_placeholder {
            (ph, None)
        } else if self.core.list_chars_config.enabled && !self.core.is_csv_active {
            let inv_chars = vivivi_modes::format_line_invisibles(
                &display_line,
                tab_width,
                &self.core.list_chars_config,
            );
            let s: String = inv_chars.iter().map(|c| c.ch).collect();
            (s, Some(inv_chars))
        } else {
            (display_line.clone(), None)
        };

        bufs.chars.clear();
        bufs.chars.extend(processed_line.chars());
        let char_len = bufs.chars.len();

        // シンタックスハイライトトークンの取得（折り畳み > CSV > Tree-sitter > 正規表現キャッシュ）
        let tokens = if is_fold_start {
            vec![vivivi_modes::SyntaxToken {
                text: processed_line,
                token_type: TokenType::Type,
            }]
        } else if self.core.is_csv_active {
            vec![vivivi_modes::SyntaxToken {
                text: display_line.clone(),
                token_type: TokenType::Text,
            }]
        } else if let Some(ref ts) = self.core.treesitter {
            let ast_tokens = ts.highlight_syntax_tokens(line_idx, &display_line);
            if !ast_tokens.is_empty() {
                ast_tokens
            } else {
                vivivi_modes::tokenize_line(&display_line, self.core.syntax_lang)
            }
        } else {
            let key = compute_line_syntax_key(&display_line, self.core.syntax_lang);
            if let Some(cached) = self.syntax_cache.get(&key) {
                cached.clone()
            } else {
                let t = vivivi_modes::tokenize_line(&display_line, self.core.syntax_lang);
                if self.syntax_cache.len() > 1024 {
                    self.syntax_cache.clear();
                }
                self.syntax_cache.insert(key, t.clone());
                t
            }
        };

        bufs.orig_to_disp = if inv_info.is_some() {
            Some(vivivi_modes::map_original_to_invisible_ranges(
                &display_line,
                tab_width,
                &self.core.list_chars_config,
            ))
        } else {
            None
        };

        bufs.char_colors.clear();
        bufs.char_colors.resize(char_len, pal.fg_text);
        let mut orig_i = 0usize;
        for token in tokens {
            let c = self.syntax_token_color(token.token_type);
            for _ in token.text.chars() {
                if let Some(ref map) = bufs.orig_to_disp {
                    if let Some(&(ds, de)) = map.get(orig_i) {
                        for cc in bufs.char_colors.iter_mut().take(de.min(char_len)).skip(ds) {
                            *cc = c;
                        }
                    }
                } else if orig_i < bufs.char_colors.len() {
                    bufs.char_colors[orig_i] = c;
                }
                orig_i += 1;
            }
        }

        bufs.zenkaku_spaces.clear();
        bufs.zenkaku_spaces.resize(char_len, false);
        if let Some(ref inv) = inv_info {
            for (idx, item) in inv.iter().enumerate() {
                if idx < bufs.char_colors.len() && item.is_invisible {
                    bufs.char_colors[idx] = pal.fg_dimmed;
                }
                if idx < bufs.zenkaku_spaces.len() && item.is_zenkaku_space {
                    bufs.zenkaku_spaces[idx] = true;
                }
            }
        }

        // 検索一致箇所のハイライト判定
        bufs.search_matched.clear();
        bufs.search_matched.resize(char_len, false);
        let mut match_ranges = Vec::new();
        (state.mark_search)(&display_line, &mut match_ranges);
        for (start_c, end_c) in match_ranges {
            for orig_c in start_c..end_c {
                if let Some(ref map) = bufs.orig_to_disp {
                    if let Some(&(ds, de)) = map.get(orig_c) {
                        for flag in bufs
                            .search_matched
                            .iter_mut()
                            .take(de.min(char_len))
                            .skip(ds)
                        {
                            *flag = true;
                        }
                    }
                } else if orig_c < bufs.search_matched.len() {
                    bufs.search_matched[orig_c] = true;
                }
            }
        }

        // ビジュアル選択範囲のハイライト判定
        bufs.visual_selected.clear();
        bufs.visual_selected.resize(char_len.max(1), false);
        if state.is_active_window
            && let Some(anchor) = self.core.cursor.anchor
        {
            let min_l = anchor.line.min(cur.line);
            let max_l = anchor.line.max(cur.line);
            if line_idx >= min_l && line_idx <= max_l {
                let orig_len = bufs
                    .orig_to_disp
                    .as_ref()
                    .map(|m| m.len())
                    .unwrap_or(bufs.visual_selected.len());
                let mark_sel = |buf: &mut [bool], orig_c: usize| {
                    if let Some(ref map) = bufs.orig_to_disp {
                        if let Some(&(ds, de)) = map.get(orig_c) {
                            let end = de.min(buf.len());
                            for flag in buf.iter_mut().take(end).skip(ds) {
                                *flag = true;
                            }
                        }
                    } else if orig_c < buf.len() {
                        buf[orig_c] = true;
                    }
                };
                match self.core.mode() {
                    ViMode::VisualLine => bufs.visual_selected.fill(true),
                    ViMode::VisualBlock => {
                        let min_c = anchor.col.min(cur.col);
                        let max_c = anchor.col.max(cur.col);
                        for ci in min_c..=max_c.min(orig_len.saturating_sub(1)) {
                            mark_sel(&mut bufs.visual_selected, ci);
                        }
                    }
                    ViMode::Visual => {
                        for ci in 0..orig_len {
                            let in_sel = if min_l == max_l {
                                let min_c = anchor.col.min(cur.col);
                                let max_c = anchor.col.max(cur.col);
                                ci >= min_c && ci <= max_c
                            } else if line_idx == min_l {
                                let sc = if anchor.line <= cur.line {
                                    anchor.col
                                } else {
                                    cur.col
                                };
                                ci >= sc
                            } else if line_idx == max_l {
                                let ec = if anchor.line >= cur.line {
                                    anchor.col
                                } else {
                                    cur.col
                                };
                                ci <= ec
                            } else {
                                true
                            };
                            if in_sel {
                                mark_sel(&mut bufs.visual_selected, ci);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }

        if let Some(ref map) = bufs.orig_to_disp {
            map.get(cur.col).map(|r| r.0).unwrap_or(char_len)
        } else {
            cur.col.min(char_len)
        }
    }

    /// 1行分のテキストセル・背景ハイライト（Visual/検索/対応括弧/全角空白）および IME Preedit を描画し、
    /// `(最終 sub_row, カーソル表示座標 (sub_row, local_col))` を返します。
    fn render_line_cells_and_ime(
        &self,
        ctx: &LineCellRenderContext<'_>,
        bufs: &LineScratchBuffers,
    ) -> (usize, Option<(usize, usize)>) {
        let painter = ctx.painter;
        let geom = ctx.geom;
        let pal = ctx.params.pal;
        let font_id = ctx.params.font_id;
        let chars = &bufs.chars;

        let mut abs_col: usize = 0;
        let mut sub_row: usize = 0;
        let mut local_col: usize = 0;
        let mut cursor_vis_pos: Option<(usize, usize)> = None;

        for idx in 0..=chars.len() {
            // カーソル位置への IME Preedit インライン挿入
            if ctx.is_active_window && ctx.is_current_line && idx == ctx.mapped_cur_col {
                if !self.ime_preedit.is_empty() {
                    let mut ul_sub_row = sub_row;
                    let mut ul_start_col = local_col;
                    for pch in self.ime_preedit.chars() {
                        let pw = UnicodeWidthChar::width(pch).unwrap_or(1).max(1);
                        let prev_local_col = local_col;
                        if advance_wrap_cursor(&mut sub_row, &mut local_col, pw, geom.wrap_cols) {
                            if ctx.vis_row + ul_sub_row < geom.visible_lines
                                && prev_local_col > ctx.scroll_col
                            {
                                let ul_y = geom.text_start_y
                                    + ((ctx.vis_row + ul_sub_row) as f32) * geom.line_height
                                    + geom.line_height
                                    - 2.0;
                                let x1 = geom.text_start_x
                                    + ((ul_start_col.max(ctx.scroll_col) - ctx.scroll_col) as f32)
                                        * geom.char_width;
                                let x2 = geom.text_start_x
                                    + ((prev_local_col - ctx.scroll_col) as f32) * geom.char_width;
                                if x2 > x1 {
                                    painter.line_segment(
                                        [Pos2::new(x1, ul_y), Pos2::new(x2, ul_y)],
                                        Stroke::new(2.0_f32, pal.accent_cyan),
                                    );
                                }
                            }
                            ul_sub_row = sub_row;
                            ul_start_col = 0;
                        }
                        let sub_y =
                            geom.text_start_y + ((ctx.vis_row + sub_row) as f32) * geom.line_height;
                        if ctx.vis_row + sub_row < geom.visible_lines && local_col >= ctx.scroll_col
                        {
                            let px = geom.text_start_x
                                + ((local_col - ctx.scroll_col) as f32) * geom.char_width;
                            let cell_rect = Rect::from_min_size(
                                Pos2::new(px, sub_y),
                                Vec2::new((pw as f32) * geom.char_width, geom.line_height),
                            );
                            painter.rect_filled(cell_rect, 0.0, pal.bg_selection);
                            painter.text(
                                Pos2::new(px, sub_y),
                                Align2::LEFT_TOP,
                                pch.to_string(),
                                font_id.clone(),
                                pal.accent_cyan,
                            );
                        }
                        local_col += pw;
                        abs_col += pw;
                    }
                    if ctx.vis_row + ul_sub_row < geom.visible_lines && local_col > ctx.scroll_col {
                        let ul_s = ul_start_col.max(ctx.scroll_col);
                        let ul_x1 =
                            geom.text_start_x + ((ul_s - ctx.scroll_col) as f32) * geom.char_width;
                        let ul_x2 = geom.text_start_x
                            + ((local_col - ctx.scroll_col) as f32) * geom.char_width;
                        let ul_y = geom.text_start_y
                            + ((ctx.vis_row + ul_sub_row) as f32) * geom.line_height
                            + geom.line_height
                            - 2.0;
                        painter.line_segment(
                            [Pos2::new(ul_x1, ul_y), Pos2::new(ul_x2, ul_y)],
                            Stroke::new(2.0_f32, pal.accent_cyan),
                        );
                    }
                }
                cursor_vis_pos = Some((sub_row, local_col));
            }

            if idx == chars.len() {
                break;
            }

            let ch = chars[idx];
            let ch_cols = char_display_width(ch, abs_col, ctx.tab_width);
            advance_wrap_cursor(&mut sub_row, &mut local_col, ch_cols, geom.wrap_cols);

            let sub_y = geom.text_start_y + ((ctx.vis_row + sub_row) as f32) * geom.line_height;
            if ctx.vis_row + sub_row < geom.visible_lines && local_col >= ctx.scroll_col {
                let char_x =
                    geom.text_start_x + ((local_col - ctx.scroll_col) as f32) * geom.char_width;
                let cell_rect = Rect::from_min_size(
                    Pos2::new(char_x, sub_y),
                    Vec2::new((ch_cols as f32) * geom.char_width, geom.line_height),
                );

                let is_zenkaku_space = *bufs.zenkaku_spaces.get(idx).unwrap_or(&false);
                let is_paren_match = ctx.is_active_window
                    && ctx.params.paren_positions.is_some_and(|(p1, p2)| {
                        let match_pos = |p: CursorPosition| -> bool {
                            if p.line != ctx.line_idx {
                                return false;
                            }
                            if let Some(ref map) = bufs.orig_to_disp {
                                map.get(p.col)
                                    .is_some_and(|&(ds, de)| idx >= ds && idx < de)
                            } else {
                                p.col == idx
                            }
                        };
                        match_pos(p1) || match_pos(p2)
                    });

                if *bufs.visual_selected.get(idx).unwrap_or(&false) {
                    painter.rect_filled(cell_rect, 0.0, pal.bg_selection);
                } else if *bufs.search_matched.get(idx).unwrap_or(&false) {
                    let c = pal.accent_yellow;
                    painter.rect_filled(
                        cell_rect,
                        0.0,
                        Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 90),
                    );
                } else if is_paren_match {
                    painter.rect_filled(cell_rect, 2.0, pal.bg_active);
                } else if is_zenkaku_space {
                    let c = pal.accent_red;
                    painter.rect_filled(
                        cell_rect.shrink(1.0),
                        2.0,
                        Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 60),
                    );
                }

                // 文字種の描画（罫線はベクター描画、通常文字は厳密な等幅グリッド座標へ1文字ずつ描画）
                if ch != '\t' && ch != ' ' {
                    let fg = bufs.char_colors.get(idx).copied().unwrap_or(pal.fg_text);
                    if vivivi_modes::keisen::char_to_keisen_state(ch).is_some()
                        || matches!(ch, '╭' | '╮' | '╯' | '╰')
                    {
                        draw_keisen_glyph(painter, cell_rect, ch, fg);
                    } else {
                        painter.text(
                            Pos2::new(char_x, sub_y),
                            Align2::LEFT_TOP,
                            ch.encode_utf8(&mut [0u8; 4]),
                            font_id.clone(),
                            fg,
                        );
                    }
                }
            }

            local_col += ch_cols;
            abs_col += ch_cols;
        }

        (sub_row, cursor_vis_pos)
    }

    /// 1つのエディタウィンドウ領域（ガター・行番号・本文・ハイライト・IME・カーソル・枠線）を描画します。
    pub(super) fn render_window_pane(
        &mut self,
        ui: &mut egui::Ui,
        win_idx: usize,
        win_rect: Rect,
        params: &PaneRenderParams<'_>,
    ) -> Option<Rect> {
        let geom = self.compute_pane_geometry(win_rect, params);
        self.handle_window_pointer(win_idx, params.pointer_input, &geom);

        let is_active_window = win_idx == self.core.active_window;
        if is_active_window {
            self.last_active_text_origin = Pos2::new(geom.text_start_x, geom.text_start_y);
            self.last_char_width = geom.char_width;
        }
        let (cur, scroll) = if is_active_window {
            (self.core.cursor_pos(), self.core.scroll)
        } else if let Some(win) = self.core.windows.get(win_idx) {
            (win.cursor.pos, win.scroll)
        } else {
            (self.core.cursor_pos(), self.core.scroll)
        };

        let pal = params.pal;
        let painter = ui.painter().with_clip_rect(win_rect);
        let csv_colors = CsvGridColors::from_palette(pal);
        let tab_width = self.core.tab_width.max(1);
        let active_search_re = self.core.active_search_regex();
        let mark_search = |text: &str, out: &mut Vec<(usize, usize)>| {
            out.clear();
            if let Some(ref re) = active_search_re {
                for m in re.find_iter(text) {
                    out.push((
                        text[..m.start()].chars().count(),
                        text[..m.end()].chars().count(),
                    ));
                }
            }
        };
        let pane_state = PaneRenderState {
            is_active_window,
            cur,
            scroll,
            tab_width,
            mark_search: &mark_search,
            font_id: params.font_id,
            pal,
        };
        self.draw_pane_background_and_ruler(&painter, &geom, &pane_state, &csv_colors);

        let csv_column_layouts = if geom.csv_active {
            self.core.csv_mode.column_layouts()
        } else {
            Vec::new()
        };
        let mut bufs = LineScratchBuffers::default();

        let mut active_cursor_screen_rect: Option<Rect> = None;
        let mut line_idx = scroll.0;
        let mut vis_row = 0;

        while vis_row < geom.visible_lines {
            let row_y = geom.text_start_y + (vis_row as f32) * geom.line_height;

            if line_idx >= params.total_lines {
                painter.text(
                    Pos2::new(win_rect.min.x + geom.padding, row_y),
                    Align2::LEFT_TOP,
                    "~",
                    params.font_id.clone(),
                    pal.fg_dimmed,
                );
                vis_row += 1;
                line_idx += 1;
                continue;
            }

            if self.core.vi.fold_manager.is_line_hidden(line_idx + 1) {
                line_idx += 1;
                continue;
            }

            let is_current_line = line_idx == cur.line;
            let raw_line = self.core.buffer.get_line(line_idx).unwrap_or_default();
            self.draw_gutter_line_and_marker(
                &painter,
                &geom,
                &pane_state,
                line_idx,
                row_y,
                &raw_line,
            );

            let fold_placeholder = self
                .core
                .vi
                .fold_manager
                .get_fold_placeholder(line_idx + 1, &raw_line);
            let is_fold_start = fold_placeholder.is_some();

            // CSV モード時の非アクティブ行は ViVi 4 風グリッド表として描画
            if geom.csv_active && !is_current_line && !is_fold_start {
                let col_selection = self.compute_csv_row_selection(line_idx, is_active_window, cur);
                draw_csv_grid_row(
                    &painter,
                    &CsvGridRowArgs {
                        csv_mode: &self.core.csv_mode,
                        column_layouts: &csv_column_layouts,
                        raw_line: &raw_line,
                        line_idx,
                        row_y,
                        gutter_right_x: geom.gutter_rect.right(),
                        text_start_x: geom.text_start_x,
                        win_right_x: win_rect.right(),
                        char_width: geom.char_width,
                        line_height: geom.line_height,
                        scroll_col: scroll.1,
                        col_selection,
                        font_id: params.font_id,
                        pal,
                        colors: &csv_colors,
                    },
                    |text, flags| {
                        if let Some(ref re) = active_search_re {
                            for m in re.find_iter(text) {
                                let s = text[..m.start()].chars().count();
                                let e = text[..m.end()].chars().count();
                                for flag in flags.iter_mut().take(e).skip(s) {
                                    *flag = true;
                                }
                            }
                        }
                    },
                );
                vis_row += 1;
                line_idx += 1;
                continue;
            }

            let mapped_cur_col = self.prepare_line_visual_buffers(
                line_idx,
                &raw_line,
                fold_placeholder,
                &pane_state,
                &mut bufs,
            );

            let line_sub_rows =
                if is_current_line && is_active_window && !self.ime_preedit.is_empty() {
                    count_line_visual_rows_with_preedit(
                        &bufs.chars,
                        tab_width,
                        geom.wrap_cols,
                        mapped_cur_col,
                        &self.ime_preedit,
                    )
                } else {
                    count_line_visual_rows(&bufs.chars, tab_width, geom.wrap_cols)
                };
            if is_current_line && is_active_window {
                let bg_rows = line_sub_rows.min(geom.visible_lines.saturating_sub(vis_row));
                if bg_rows > 0 {
                    let cur_line_rect = Rect::from_min_size(
                        Pos2::new(geom.gutter_rect.right(), row_y),
                        Vec2::new(
                            win_rect.right() - geom.gutter_rect.right(),
                            (bg_rows as f32) * geom.line_height,
                        ),
                    );
                    painter.rect_filled(cur_line_rect, 0.0, pal.bg_cur_line);
                }
            }

            let scroll_col = if geom.wrap_cols.is_some() {
                0
            } else {
                scroll.1
            };
            let (sub_row, cursor_vis_pos) = self.render_line_cells_and_ime(
                &LineCellRenderContext {
                    painter: &painter,
                    geom: &geom,
                    params,
                    line_idx,
                    vis_row,
                    scroll_col,
                    tab_width,
                    is_active_window,
                    is_current_line,
                    mapped_cur_col,
                },
                &bufs,
            );

            if bufs.chars.is_empty() && *bufs.visual_selected.first().unwrap_or(&false) {
                let cell_rect = Rect::from_min_size(
                    Pos2::new(geom.text_start_x, row_y),
                    Vec2::new(geom.char_width, geom.line_height),
                );
                painter.rect_filled(cell_rect, 0.0, pal.bg_selection);
            }

            if is_active_window && is_current_line {
                let (c_sub_row, c_local_col) = cursor_vis_pos.unwrap_or((0, 0));
                let cursor_row_y =
                    geom.text_start_y + ((vis_row + c_sub_row) as f32) * geom.line_height;

                if vis_row + c_sub_row < geom.visible_lines && c_local_col >= scroll_col {
                    let cursor_x =
                        geom.text_start_x + ((c_local_col - scroll_col) as f32) * geom.char_width;
                    active_cursor_screen_rect = Some(self.render_editor_cursor(
                        &painter,
                        &CursorRenderArgs {
                            pal,
                            font_id: params.font_id,
                            chars: &bufs.chars,
                            cur: CursorPosition::new(cur.line, mapped_cur_col),
                            tab_width,
                            cursor_x,
                            cursor_row_y,
                            char_width: geom.char_width,
                            line_height: geom.line_height,
                        },
                    ));
                }
            }

            if geom.csv_active && is_current_line {
                painter.line_segment(
                    [
                        Pos2::new(geom.gutter_rect.right(), row_y + geom.line_height),
                        Pos2::new(win_rect.right(), row_y + geom.line_height),
                    ],
                    Stroke::new(1.0_f32, csv_colors.grid_line),
                );
            }

            vis_row += (sub_row + 1).max(line_sub_rows);
            line_idx += 1;
        }

        // ウィンドウ枠線（複数分割時またはアクティブ強調）
        let stroke_color = if is_active_window && params.window_count > 1 {
            pal.accent_blue
        } else {
            pal.bg_statusline
        };
        painter.rect_stroke(
            win_rect,
            0.0,
            Stroke::new(1.0_f32, stroke_color),
            egui::StrokeKind::Inside,
        );

        active_cursor_screen_rect
    }
}
