//! 分割エディタペインのレイアウト座標計算・ポインタ座標解決・クリック/ドラッグ選択モジュール。

use eframe::egui;
use egui::{Pos2, Rect, Vec2};
use vivivi_core::CursorPosition;
use vivivi_vi::ViMode;

use super::super::ViviviGuiApp;
use super::csv_grid::resolve_csv_grid_char_col;
use super::editor_pane::{EditorPointerInput, PaneGeometry, PaneRenderParams};
use super::helpers::{char_display_width, count_line_visual_rows, resolve_wrapped_char_col};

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
    pub(super) fn compute_pane_geometry(
        &self,
        win_rect: Rect,
        params: &PaneRenderParams<'_>,
    ) -> PaneGeometry {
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
    pub(super) fn handle_window_pointer(
        &mut self,
        win_idx: usize,
        pointer: EditorPointerInput,
        geom: &PaneGeometry,
    ) {
        let win_rect = geom.win_rect;

        // ガター上の Git Diff マーカークリックで該当行の Hunk Diff ポップアップを表示
        if let Some(pos) = pointer.pressed_pos
            && geom.gutter_rect.contains(pos)
            && !self.core.git_hunks.is_empty()
        {
            let clicked_pos = self.resolve_pointer_position(pos, geom);
            if self.core.git_line_change_at(clicked_pos.line)
                != vivivi_modes::GitLineChange::Unchanged
            {
                self.core.open_git_hunk_popup_at(clicked_pos.line);
                return;
            }
        }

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
            if self.core.archive_context.is_some() {
                self.core.cursor.anchor = None;
                self.core.cursor.pos = target;
                self.core.clamp_cursor();
                if self.core.open_archive_entry_at_cursor() {
                    self.mouse_drag_window = None;
                    return;
                }
            }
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
            self.core.outline_focus = false;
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
}
