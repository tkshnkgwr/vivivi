//! 右端ミニマップ（俯瞰描画・Git 差分オーバーレイ・ビューポート同期）および
//! 縦スクロールバー（Overview Ruler・クリック／ドラッグ操作）モジュール。

use eframe::egui;
use egui::{Color32, CornerRadius, Pos2, Rect, Stroke, Vec2};
use vivivi_app::LogicalRect;
use vivivi_modes::{DiagnosticSeverity, GitHunkKind, LineChangeState};

use super::super::ViviviGuiApp;
use super::helpers::char_display_width;

/// 右端の縦スクロールバー（3レーン Overview Ruler 兼務）の幅 (px)。
pub(super) const VERTICAL_SCROLLBAR_WIDTH: f32 = 14.0;

/// ミニマップ描画用パラメータ。
pub(super) struct MinimapRenderArgs<'a> {
    /// ミニマップの描画矩形
    pub minimap_rect: Rect,
    /// エディタ領域の高さ (px)
    pub editor_height: f32,
    /// 分割ウィンドウの論理矩形一覧
    pub window_rects: &'a [(usize, LogicalRect)],
    /// エディタ上下左右パディング (px)
    pub padding: f32,
    /// 行高さ (px)
    pub line_height: f32,
    /// ミニマップ幅 (px)
    pub minimap_width: f32,
    /// GUI カラーパレット
    pub pal: &'a crate::theme::GuiPalette,
}

/// 縦スクロールバー（Overview Ruler）描画用パラメータ。
pub(super) struct ScrollbarRenderArgs<'a> {
    /// スクロールバーの描画矩形
    pub scrollbar_rect: Rect,
    /// エディタ領域の高さ (px)
    pub editor_height: f32,
    /// 分割ウィンドウの論理矩形一覧
    pub window_rects: &'a [(usize, LogicalRect)],
    /// エディタ上下左右パディング (px)
    pub padding: f32,
    /// 行高さ (px)
    pub line_height: f32,
    /// GUI カラーパレット
    pub pal: &'a crate::theme::GuiPalette,
}

/// オーバービュー表示用の 1 差分スパン（0-indexed 行範囲 `[start_line, end_line)` と描画色）。
#[derive(Debug, Clone, Copy)]
struct OverviewDiffSpan {
    start_line: usize,
    end_line: usize,
    color: Color32,
    is_deletion: bool,
}

impl ViviviGuiApp {
    /// 右端ミニマップ領域の描画とクリック／ドラッグ操作を処理します。
    pub(super) fn render_minimap(&mut self, ui: &mut egui::Ui, args: &MinimapRenderArgs<'_>) {
        let minimap_rect = args.minimap_rect;
        let editor_height = args.editor_height;
        let window_rects = args.window_rects;
        let padding = args.padding;
        let line_height = args.line_height;
        let minimap_width = args.minimap_width;
        let pal = args.pal;

        let active_win_h = window_rects
            .iter()
            .find(|(idx, _)| *idx == self.core.active_window)
            .map(|(_, r)| r.height as f32)
            .unwrap_or(editor_height);
        let ruler_h = if self.core.show_ruler || self.core.is_csv_active {
            line_height
        } else {
            0.0
        };
        let active_visible_rows = ((active_win_h - padding * 2.0 - ruler_h) / line_height)
            .floor()
            .max(1.0) as usize;

        let total_lines_mm = self.core.buffer.line_count().max(1);
        let max_scroll = total_lines_mm.saturating_sub(active_visible_rows);
        let mm_h = minimap_rect.height();
        let content_top = minimap_rect.top() + 2.0;
        let usable_mm_h = (mm_h - 4.0).max(3.0);
        let max_mm_rows = (usable_mm_h / 3.0).floor().max(1.0) as usize;

        // 短いファイルでは実描画高さ (行数×3px)、長いファイルではミニマップ全高を基準にする
        let content_h = if total_lines_mm <= max_mm_rows {
            (total_lines_mm as f32 * 3.0).min(usable_mm_h)
        } else {
            usable_mm_h
        };

        // ビューポートハイライト矩形の高さ（アクティブウィンドウの可視行数と総行数の比率）
        let vp_height = if total_lines_mm <= active_visible_rows {
            content_h
        } else {
            ((active_visible_rows as f32 / total_lines_mm as f32) * content_h)
                .clamp(16.0_f32.min(content_h), content_h)
        };
        let scrollable_h = (content_h - vp_height).max(0.0);

        // egui の allocate_rect でクリック＆ドラッグを捕捉（ポインタが左右にはみ出しても追従継続）
        let mm_response = ui
            .allocate_rect(minimap_rect, egui::Sense::click_and_drag())
            .on_hover_cursor(egui::CursorIcon::PointingHand);

        if !self.is_any_modal_open()
            && (mm_response.clicked() || mm_response.dragged())
            && max_scroll > 0
            && scrollable_h > 0.0
            && let Some(pos) = mm_response.interact_pointer_pos()
        {
            // クリック・ドラッグ位置がビューポート矩形の中心になるよう吸着
            let target_vp_top =
                (pos.y - vp_height / 2.0).clamp(content_top, content_top + scrollable_h);
            let ratio = (target_vp_top - content_top) / scrollable_h;
            let new_scroll = (ratio * max_scroll as f32).round() as usize;
            self.core.scroll.0 = new_scroll.min(max_scroll);

            // カーソル位置もアクティブウィンドウ可視範囲の中央へ同期（次フレームの adjust_scroll と整合）
            let center_line = (self.core.scroll.0 + active_visible_rows / 2)
                .min(total_lines_mm.saturating_sub(1));
            self.core.cursor.pos.line = center_line;
            self.core.clamp_cursor();
            if let Some(win) = self.core.windows.get_mut(self.core.active_window) {
                win.cursor = self.core.cursor.clone();
                win.scroll = self.core.scroll;
            }
        }

        let mm_painter = ui.painter().with_clip_rect(minimap_rect);
        mm_painter.rect_filled(minimap_rect, 0.0, pal.bg_panel);
        mm_painter.line_segment(
            [minimap_rect.left_top(), minimap_rect.left_bottom()],
            Stroke::new(1.0_f32, pal.bg_statusline),
        );

        // Git 差分（または非 Git ファイルの未保存変更）をミニマップ上にオーバーレイ描画
        let diff_spans = self.collect_overview_diff_spans(total_lines_mm, pal);
        for span in &diff_spans {
            let (y_top, y_h) = Self::map_diff_span_to_y(
                span.start_line,
                span.end_line,
                span.is_deletion,
                total_lines_mm,
                content_top,
                content_h,
                2.5,
            );
            // 変更行エリアの薄い背景ティント
            let tint_rect = Rect::from_min_size(
                Pos2::new(minimap_rect.left() + 4.0, y_top),
                Vec2::new((minimap_width - 8.0).max(1.0), y_h),
            );
            mm_painter.rect_filled(
                tint_rect,
                0.0,
                Color32::from_rgba_unmultiplied(span.color.r(), span.color.g(), span.color.b(), 36),
            );
            // ミニマップ左端のクッキリした差分バー（Zed 風ガター）
            let bar_rect = Rect::from_min_size(
                Pos2::new(minimap_rect.left() + 1.0, y_top),
                Vec2::new(3.0, y_h),
            );
            mm_painter.rect_filled(bar_rect, 0.5, span.color);
        }

        // ミニマップ右端へ検索ヒット・ブックマーク・LSP 診断のティックを重ね描画
        self.refresh_overview_search_cache(total_lines_mm);
        let right_tick_x = minimap_rect.right() - 4.5;
        for &line_idx in &self.overview_search_lines {
            let (y_top, y_h) = Self::map_diff_span_to_y(
                line_idx,
                line_idx + 1,
                false,
                total_lines_mm,
                content_top,
                content_h,
                2.5,
            );
            mm_painter.rect_filled(
                Rect::from_min_size(Pos2::new(right_tick_x, y_top), Vec2::new(3.5, y_h)),
                0.5,
                pal.accent_yellow,
            );
        }
        let bookmark_lines = self.collect_bookmark_lines(total_lines_mm);
        for line_idx in bookmark_lines {
            let (y_top, y_h) = Self::map_diff_span_to_y(
                line_idx,
                line_idx + 1,
                false,
                total_lines_mm,
                content_top,
                content_h,
                3.0,
            );
            mm_painter.rect_filled(
                Rect::from_min_size(Pos2::new(right_tick_x, y_top), Vec2::new(3.5, y_h)),
                0.5,
                pal.accent_cyan,
            );
        }
        let diag_markers = self.collect_lsp_diagnostic_markers(total_lines_mm, pal);
        for (line_idx, color) in diag_markers {
            let (y_top, y_h) = Self::map_diff_span_to_y(
                line_idx,
                line_idx + 1,
                false,
                total_lines_mm,
                content_top,
                content_h,
                3.0,
            );
            mm_painter.rect_filled(
                Rect::from_min_size(Pos2::new(right_tick_x, y_top), Vec2::new(3.5, y_h)),
                0.5,
                color,
            );
        }

        // ミニライン構造描画（0行目から最終行まで均等サンプリング・タブおよび全角文字幅対応）
        let expected_samples = total_lines_mm.min(max_mm_rows);
        let buffer_rev = self.core.buffer.revision();
        let tab_w = self.core.tab_width.max(1);
        let current_key = (
            self.core.buffer.len(),
            total_lines_mm.wrapping_mul(131).wrapping_add(tab_w),
        );
        if self.minimap_cache_revision != buffer_rev
            || self.minimap_cache_key != current_key
            || self.minimap_cache.len() != expected_samples
        {
            self.minimap_cache.clear();
            for i in 0..expected_samples {
                let l_idx = if total_lines_mm <= max_mm_rows {
                    i
                } else if expected_samples <= 1 {
                    0
                } else {
                    (i as f32 * (total_lines_mm - 1) as f32 / (expected_samples - 1) as f32).round()
                        as usize
                };

                if let Some(line_str) = self.core.buffer.get_line(l_idx) {
                    let mut indent_cols = 0usize;
                    let mut total_cols = 0usize;
                    let mut seen_non_ws = false;
                    for ch in line_str.chars() {
                        let w = char_display_width(ch, total_cols, tab_w);
                        if !seen_non_ws && (ch == ' ' || ch == '\t' || ch == '　') {
                            indent_cols += w;
                        } else {
                            seen_non_ws = true;
                        }
                        total_cols += w;
                    }
                    let content_cols = total_cols.saturating_sub(indent_cols);
                    if content_cols > 0 {
                        let indent = (indent_cols.min(24) as f32) * 1.1;
                        let len = (content_cols.min(48) as f32) * 1.05;
                        self.minimap_cache.push((indent, len));
                    } else {
                        self.minimap_cache.push((0.0, 0.0));
                    }
                } else {
                    self.minimap_cache.push((0.0, 0.0));
                }
            }
            self.minimap_cache_revision = buffer_rev;
            self.minimap_cache_key = current_key;
        }

        let cache_len = self.minimap_cache.len().max(1);
        for (i, &(indent, len)) in self.minimap_cache.iter().enumerate() {
            if len > 0.0 {
                let y = if total_lines_mm <= max_mm_rows {
                    content_top + (i as f32) * 3.0 + 1.0
                } else if cache_len <= 1 {
                    content_top + 1.0
                } else {
                    content_top + (i as f32 / (cache_len - 1) as f32) * (content_h - 2.0) + 1.0
                };
                let x1 = minimap_rect.left() + 6.0 + indent;
                let x2 = (x1 + len).min(minimap_rect.right() - 4.0);
                if x2 > x1 {
                    mm_painter.line_segment(
                        [Pos2::new(x1, y), Pos2::new(x2, y)],
                        Stroke::new(1.5_f32, pal.fg_linenumber),
                    );
                }
            }
        }

        // 複数分割時は非アクティブウィンドウのビューポート位置も控えめに補助表示
        if window_rects.len() > 1 {
            let inactive_c = pal.fg_dimmed;
            for (win_idx, lrect) in window_rects {
                if *win_idx == self.core.active_window {
                    continue;
                }
                if let Some(win) = self.core.windows.get(*win_idx) {
                    let win_vis_rows = ((lrect.height as f32 - padding * 2.0 - ruler_h)
                        / line_height)
                        .floor()
                        .max(1.0) as usize;
                    let win_max_scroll = total_lines_mm.saturating_sub(win_vis_rows);
                    let win_vp_h = if total_lines_mm <= win_vis_rows {
                        content_h
                    } else {
                        ((win_vis_rows as f32 / total_lines_mm as f32) * content_h)
                            .clamp(16.0_f32.min(content_h), content_h)
                    };
                    let win_scrollable_h = (content_h - win_vp_h).max(0.0);
                    let win_scroll = win.scroll.0.min(win_max_scroll);
                    let win_vp_top = if win_max_scroll == 0 || win_scrollable_h <= 0.0 {
                        content_top
                    } else {
                        content_top + (win_scroll as f32 / win_max_scroll as f32) * win_scrollable_h
                    };
                    let inactive_rect = Rect::from_min_size(
                        Pos2::new(minimap_rect.left() + 2.0, win_vp_top),
                        Vec2::new(minimap_width - 4.0, win_vp_h),
                    );
                    mm_painter.rect_filled(
                        inactive_rect,
                        CornerRadius::same(2),
                        Color32::from_rgba_unmultiplied(
                            inactive_c.r(),
                            inactive_c.g(),
                            inactive_c.b(),
                            18,
                        ),
                    );
                }
            }
        }

        // アクティブウィンドウのビューポートハイライト矩形（現在スクロール位置と100%線形同期）
        let current_scroll = self.core.scroll.0.min(max_scroll);
        let vp_top = if max_scroll == 0 || scrollable_h <= 0.0 {
            content_top
        } else {
            content_top + (current_scroll as f32 / max_scroll as f32) * scrollable_h
        };

        let vp_rect = Rect::from_min_size(
            Pos2::new(minimap_rect.left() + 2.0, vp_top),
            Vec2::new(minimap_width - 4.0, vp_height),
        );

        let vp_c = pal.accent_blue;
        mm_painter.rect_filled(
            vp_rect,
            CornerRadius::same(2),
            Color32::from_rgba_unmultiplied(vp_c.r(), vp_c.g(), vp_c.b(), 40),
        );
        mm_painter.rect_stroke(
            vp_rect,
            CornerRadius::same(2),
            Stroke::new(
                1.0_f32,
                Color32::from_rgba_unmultiplied(vp_c.r(), vp_c.g(), vp_c.b(), 100),
            ),
            egui::StrokeKind::Inside,
        );
    }

    /// 右端の縦スクロールバー（Overview Ruler 兼務）を描画し、クリック／ドラッグ操作を処理します。
    ///
    /// トラック上に Git 差分（追加=緑、変更=青、削除=赤）および未保存変更のマーカーを表示するため、
    /// ミニマップを閉じているときでもファイル全体の変化点を一目で把握できます。
    pub(super) fn render_vertical_scrollbar(
        &mut self,
        ui: &mut egui::Ui,
        args: &ScrollbarRenderArgs<'_>,
    ) {
        let sb_rect = args.scrollbar_rect;
        let pal = args.pal;
        let active_win_h = args
            .window_rects
            .iter()
            .find(|(idx, _)| *idx == self.core.active_window)
            .map(|(_, r)| r.height as f32)
            .unwrap_or(args.editor_height);
        let ruler_h = if self.core.show_ruler || self.core.is_csv_active {
            args.line_height
        } else {
            0.0
        };
        let active_visible_rows = ((active_win_h - args.padding * 2.0 - ruler_h) / args.line_height)
            .floor()
            .max(1.0) as usize;

        let total_lines = self.core.buffer.line_count().max(1);
        let max_scroll = total_lines.saturating_sub(active_visible_rows);
        let track_top = sb_rect.top() + 2.0;
        let track_h = (sb_rect.height() - 4.0).max(4.0);

        let thumb_h = if total_lines <= active_visible_rows {
            track_h
        } else {
            ((active_visible_rows as f32 / total_lines as f32) * track_h)
                .clamp(20.0_f32.min(track_h), track_h)
        };
        let scrollable_h = (track_h - thumb_h).max(0.0);

        let sb_response = ui
            .allocate_rect(sb_rect, egui::Sense::click_and_drag())
            .on_hover_cursor(egui::CursorIcon::PointingHand);

        if !self.is_any_modal_open()
            && (sb_response.clicked() || sb_response.dragged())
            && max_scroll > 0
            && scrollable_h > 0.0
            && let Some(pos) = sb_response.interact_pointer_pos()
        {
            let target_thumb_top =
                (pos.y - thumb_h / 2.0).clamp(track_top, track_top + scrollable_h);
            let ratio = (target_thumb_top - track_top) / scrollable_h;
            let new_scroll = (ratio * max_scroll as f32).round() as usize;
            self.core.scroll.0 = new_scroll.min(max_scroll);

            let center_line =
                (self.core.scroll.0 + active_visible_rows / 2).min(total_lines.saturating_sub(1));
            self.core.cursor.pos.line = center_line;
            self.core.clamp_cursor();
            if let Some(win) = self.core.windows.get_mut(self.core.active_window) {
                win.cursor = self.core.cursor.clone();
                win.scroll = self.core.scroll;
            }
        }

        let painter = ui.painter().with_clip_rect(sb_rect);
        painter.rect_filled(sb_rect, 0.0, pal.bg_panel);
        painter.line_segment(
            [sb_rect.left_top(), sb_rect.left_bottom()],
            Stroke::new(1.0_f32, pal.bg_statusline),
        );

        // スクロールつまみ（サム）を描画
        let current_scroll = self.core.scroll.0.min(max_scroll);
        let thumb_top = if max_scroll == 0 || scrollable_h <= 0.0 {
            track_top
        } else {
            track_top + (current_scroll as f32 / max_scroll as f32) * scrollable_h
        };
        let thumb_rect = Rect::from_min_size(
            Pos2::new(sb_rect.left() + 2.0, thumb_top),
            Vec2::new((sb_rect.width() - 4.0).max(2.0), thumb_h),
        );
        let thumb_alpha = if sb_response.dragged() {
            150
        } else if sb_response.hovered() {
            115
        } else {
            70
        };
        let tc = pal.fg_dimmed;
        painter.rect_filled(
            thumb_rect,
            CornerRadius::same(2),
            Color32::from_rgba_unmultiplied(tc.r(), tc.g(), tc.b(), thumb_alpha),
        );

        // 3レーン Overview Ruler 描画:
        //   左レーン (3px)     : Git 差分 / 未保存変更
        //   中央レーン (3.5px) : 検索ヒット (黄) ＆ ブックマーク (シアン)
        //   右レーン (3.5px)   : LSP 診断（警告=黄 / 情報=青 → エラー=赤を最前面）
        let left_lane_x = sb_rect.left() + 1.5;
        let center_lane_x = sb_rect.left() + 5.5;
        let right_lane_x = sb_rect.right() - 4.5;

        // 1. 左レーン: Git 差分（または未保存変更）
        let diff_spans = self.collect_overview_diff_spans(total_lines, pal);
        for span in &diff_spans {
            let (y_top, y_h) = Self::map_diff_span_to_y(
                span.start_line,
                span.end_line,
                span.is_deletion,
                total_lines,
                track_top,
                track_h,
                3.0,
            );
            painter.rect_filled(
                Rect::from_min_size(Pos2::new(left_lane_x, y_top), Vec2::new(3.0, y_h)),
                0.5,
                span.color,
            );
        }

        // 2. 中央レーン: 検索ヒット位置（黄色）＆ ブックマーク（シアン）
        self.refresh_overview_search_cache(total_lines);
        for &line_idx in &self.overview_search_lines {
            let (y_top, y_h) = Self::map_diff_span_to_y(
                line_idx,
                line_idx + 1,
                false,
                total_lines,
                track_top,
                track_h,
                2.5,
            );
            painter.rect_filled(
                Rect::from_min_size(Pos2::new(center_lane_x, y_top), Vec2::new(3.5, y_h)),
                0.5,
                pal.accent_yellow,
            );
        }
        let bookmark_lines = self.collect_bookmark_lines(total_lines);
        for line_idx in bookmark_lines {
            let (y_top, y_h) = Self::map_diff_span_to_y(
                line_idx,
                line_idx + 1,
                false,
                total_lines,
                track_top,
                track_h,
                3.0,
            );
            painter.rect_filled(
                Rect::from_min_size(Pos2::new(center_lane_x, y_top), Vec2::new(3.5, y_h)),
                1.0,
                pal.accent_cyan,
            );
        }

        // 3. 右レーン: LSP エラー（赤）・警告（黄）・情報（青）
        let diag_markers = self.collect_lsp_diagnostic_markers(total_lines, pal);
        for (line_idx, color) in diag_markers {
            let (y_top, y_h) = Self::map_diff_span_to_y(
                line_idx,
                line_idx + 1,
                false,
                total_lines,
                track_top,
                track_h,
                3.0,
            );
            painter.rect_filled(
                Rect::from_min_size(Pos2::new(right_lane_x, y_top), Vec2::new(3.5, y_h)),
                0.5,
                color,
            );
        }
    }

    /// 検索ヒット行キャッシュを必要に応じて更新します（バッファリビジョン＋正規表現単位で O(1) スキップ）。
    fn refresh_overview_search_cache(&mut self, total_lines: usize) {
        let rev = self.core.buffer.revision();
        let visible = self.core.is_search_highlight_visible;
        let regex_opt = self.core.active_search_regex();
        let pattern = regex_opt
            .as_ref()
            .map(|r| r.as_str().to_string())
            .unwrap_or_default();
        let key = (rev, pattern, visible);

        if self.overview_search_key == key {
            return;
        }
        self.overview_search_lines.clear();
        self.overview_search_key = key;

        let Some(re) = regex_opt else {
            return;
        };
        if self.core.is_large_file_mode || total_lines > 50_000 {
            return;
        }

        for line_idx in 0..total_lines {
            if let Some(line) = self.core.buffer.get_line(line_idx)
                && re.is_match(&line)
            {
                self.overview_search_lines.push(line_idx);
            }
        }
    }

    /// 現在のファイルに属する Vi マーク（ブックマーク）の行番号一覧を返します。
    fn collect_bookmark_lines(&self, total_lines: usize) -> Vec<usize> {
        if self.core.vi.marks.is_empty() {
            return Vec::new();
        }
        let current_path_str = self
            .core
            .file_path
            .as_ref()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();

        let mut lines: Vec<usize> = self
            .core
            .vi
            .marks
            .values()
            .filter_map(|(file_str, pos)| {
                let belongs = file_str.is_empty()
                    || (!current_path_str.is_empty() && file_str == &current_path_str);
                if belongs && pos.line < total_lines {
                    Some(pos.line)
                } else {
                    None
                }
            })
            .collect();
        lines.sort_unstable();
        lines.dedup();
        lines
    }

    /// アクティブファイルの LSP 診断マーカー `(line_idx, color)` 一覧を返します。
    ///
    /// 警告・情報よりエラー（赤）を後から描画できるよう、エラーを末尾へ並べ替えて返却します。
    fn collect_lsp_diagnostic_markers(
        &self,
        total_lines: usize,
        pal: &crate::theme::GuiPalette,
    ) -> Vec<(usize, Color32)> {
        let (Some(mgr), Some(path)) = (&self.core.lsp_manager, &self.core.file_path) else {
            return Vec::new();
        };
        let uri = vivivi_app::tui::app::path_to_file_uri(path);
        let Some(diags) = mgr.get_diagnostics(&uri) else {
            return Vec::new();
        };
        if diags.is_empty() {
            return Vec::new();
        }

        let mut non_errors = Vec::new();
        let mut errors = Vec::new();
        for d in diags {
            let line = (d.range.start.line as usize).min(total_lines.saturating_sub(1));
            match d.severity {
                Some(DiagnosticSeverity::Error) => errors.push((line, pal.accent_red)),
                Some(DiagnosticSeverity::Warning) => non_errors.push((line, pal.accent_yellow)),
                Some(DiagnosticSeverity::Information) | Some(DiagnosticSeverity::Hint) => {
                    non_errors.push((line, pal.accent_blue));
                }
                None => non_errors.push((line, pal.accent_yellow)),
            }
        }
        non_errors.extend(errors);
        non_errors
    }

    /// Minimap / スクロールバー共通の差分スパン一覧を収集します。
    ///
    /// Git リポジトリ内で差分ハンクがある場合は `git_hunks` を O(ハンク数) で直接変換し、
    /// それ以外のファイルでは `change_tracker` の未保存／保存済み変更区間へフォールバックします。
    fn collect_overview_diff_spans(
        &self,
        total_lines: usize,
        pal: &crate::theme::GuiPalette,
    ) -> Vec<OverviewDiffSpan> {
        if !self.core.git_hunks.is_empty() {
            return self
                .core
                .git_hunks
                .iter()
                .map(|hunk| {
                    let (color, is_deletion) = match hunk.kind {
                        GitHunkKind::Added => (pal.accent_green, false),
                        GitHunkKind::Modified => (pal.accent_blue, false),
                        GitHunkKind::Deleted => (pal.accent_red, true),
                    };
                    let start = hunk.start_line.min(total_lines.saturating_sub(1));
                    let end = if is_deletion {
                        (start + 1).min(total_lines)
                    } else {
                        hunk.end_line.max(start + 1).min(total_lines)
                    };
                    OverviewDiffSpan {
                        start_line: start,
                        end_line: end,
                        color,
                        is_deletion,
                    }
                })
                .collect();
        }

        // Git 管理外ファイル: 未保存／保存済み変更マーカーを連続区間へ集約（大規模ファイル時は走査を抑制）
        if self.core.is_large_file_mode || total_lines > 20_000 {
            return Vec::new();
        }
        let mut spans: Vec<OverviewDiffSpan> = Vec::new();
        for line_idx in 0..total_lines {
            let Some(raw) = self.core.buffer.get_line(line_idx) else {
                continue;
            };
            let color = match self.core.change_tracker.marker_at(line_idx, &raw) {
                LineChangeState::Added | LineChangeState::Modified => Some(pal.gutter_modified),
                LineChangeState::SavedModified => Some(pal.gutter_saved),
                LineChangeState::Unchanged => None,
            };
            if let Some(c) = color {
                if let Some(last) = spans.last_mut()
                    && last.end_line == line_idx
                    && last.color == c
                {
                    last.end_line = line_idx + 1;
                } else {
                    spans.push(OverviewDiffSpan {
                        start_line: line_idx,
                        end_line: line_idx + 1,
                        color: c,
                        is_deletion: false,
                    });
                }
            }
        }
        spans
    }

    /// 0-indexed 行範囲 `[start_line, end_line)` を Minimap / スクロールバー上の Y 座標と高さ `(top, height)` へ変換します。
    fn map_diff_span_to_y(
        start_line: usize,
        end_line: usize,
        is_deletion: bool,
        total_lines: usize,
        area_top: f32,
        area_height: f32,
        min_marker_h: f32,
    ) -> (f32, f32) {
        let total = total_lines.max(1) as f32;
        let y_start = area_top + (start_line as f32 / total) * area_height;
        let raw_h = if is_deletion {
            min_marker_h
        } else {
            let span_lines = end_line.saturating_sub(start_line).max(1) as f32;
            (span_lines / total) * area_height
        };
        let clamped_h = raw_h.max(min_marker_h).min(area_height);
        let max_top = (area_top + area_height - clamped_h).max(area_top);
        (y_start.clamp(area_top, max_top), clamped_h)
    }
}
