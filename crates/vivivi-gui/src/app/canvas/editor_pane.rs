//! 分割エディタウィンドウペインのクリック判定・行/テキストグリッド描画モジュール。

use eframe::egui;
use egui::{Align2, FontId, Pos2, Rect, Stroke, Vec2};
use vivivi_core::CursorPosition;
use vivivi_modes::LineChangeState;
use vivivi_vi::ViMode;

use super::super::ViviviGuiApp;
use super::csv_grid::{
    CsvGridColors, CsvGridRowArgs, CsvRulerArgs, draw_csv_grid_row, draw_csv_ruler,
};
use super::cursor::CursorRenderArgs;
use super::editor_pane_line::{LineCellRenderContext, LineScratchBuffers, PaneRenderState};
use super::helpers::{
    compute_wrapped_local_col, count_line_visual_rows, count_line_visual_rows_with_preedit,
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
pub(super) struct PaneGeometry {
    pub(super) win_rect: Rect,
    pub(super) gutter_rect: Rect,
    pub(super) ruler_height: f32,
    pub(super) show_ruler: bool,
    pub(super) csv_active: bool,
    pub(super) text_start_x: f32,
    pub(super) text_start_y: f32,
    pub(super) char_width: f32,
    pub(super) line_height: f32,
    pub(super) padding: f32,
    pub(super) wrap_cols: Option<usize>,
    pub(super) visible_lines: usize,
}

impl ViviviGuiApp {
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

        let git_change = self.core.git_line_change_at(line_idx);
        match git_change {
            vivivi_modes::GitLineChange::Added => {
                let marker_rect = Rect::from_min_size(
                    Pos2::new(geom.gutter_rect.right() - 3.0, row_y + 2.0),
                    Vec2::new(2.5, geom.line_height - 4.0),
                );
                painter.rect_filled(marker_rect, 1.0, pal.accent_green);
            }
            vivivi_modes::GitLineChange::Modified => {
                let marker_rect = Rect::from_min_size(
                    Pos2::new(geom.gutter_rect.right() - 3.0, row_y + 2.0),
                    Vec2::new(2.5, geom.line_height - 4.0),
                );
                painter.rect_filled(marker_rect, 1.0, pal.accent_blue);
            }
            vivivi_modes::GitLineChange::DeletedAbove => {
                let marker_rect = Rect::from_min_size(
                    Pos2::new(geom.gutter_rect.right() - 5.0, row_y + 1.0),
                    Vec2::new(5.0, 2.5),
                );
                painter.rect_filled(marker_rect, 1.0, pal.accent_red);
            }
            vivivi_modes::GitLineChange::DeletedBelow => {
                let marker_rect = Rect::from_min_size(
                    Pos2::new(
                        geom.gutter_rect.right() - 5.0,
                        row_y + geom.line_height - 3.5,
                    ),
                    Vec2::new(5.0, 2.5),
                );
                painter.rect_filled(marker_rect, 1.0, pal.accent_red);
            }
            vivivi_modes::GitLineChange::Unchanged => {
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
