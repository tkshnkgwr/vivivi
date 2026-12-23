//! エディタペインの1行分ビジュアルバッファ構築およびセルグリッド・IME Preedit 描画モジュール。

use eframe::egui;
use egui::{Align2, Color32, FontId, Pos2, Rect, Stroke, Vec2};
use unicode_width::UnicodeWidthChar;
use vivivi_core::CursorPosition;
use vivivi_modes::TokenType;
use vivivi_vi::ViMode;

use super::super::ViviviGuiApp;
use super::editor_pane::{PaneGeometry, PaneRenderParams};
use super::helpers::{
    advance_wrap_cursor, char_display_width, compute_line_syntax_key, draw_keisen_glyph,
};

/// 行描画ループ内で毎フレーム再利用するヒープ削減用スクラッチバッファ群。
#[derive(Default)]
pub(super) struct LineScratchBuffers {
    /// 表示用文字配列
    pub(super) chars: Vec<char>,
    /// 文字ごとの前景色
    pub(super) char_colors: Vec<Color32>,
    /// 検索一致ハイライトフラグ
    pub(super) search_matched: Vec<bool>,
    /// ビジュアル選択ハイライトフラグ
    pub(super) visual_selected: Vec<bool>,
    /// 全角空白マーカーフラグ
    pub(super) zenkaku_spaces: Vec<bool>,
    /// 元文字インデックスから不可視展開後の表示範囲へのマップ
    pub(super) orig_to_disp: Option<Vec<(usize, usize)>>,
}

/// 検索一致の文字インデックス範囲を書き出すコールバック型エイリアス。
pub(super) type SearchMatcherFn<'a> = &'a dyn Fn(&str, &mut Vec<(usize, usize)>);

/// 描画中のウィンドウ単位の状態コンテキスト。
pub(super) struct PaneRenderState<'a> {
    /// アクティブウィンドウかどうか
    pub(super) is_active_window: bool,
    /// 対象ウィンドウのカーソル位置
    pub(super) cur: CursorPosition,
    /// 対象ウィンドウのスクロール位置 `(line, col)`
    pub(super) scroll: (usize, usize),
    /// タブ幅
    pub(super) tab_width: usize,
    /// 検索一致範囲を算出するコールバック
    pub(super) mark_search: SearchMatcherFn<'a>,
    /// 本文等幅フォント
    pub(super) font_id: &'a FontId,
    /// GUI カラーパレット
    pub(super) pal: &'a crate::theme::GuiPalette,
}

/// 1行分のセルグリッドおよび IME Preedit 描画に必要なパラメータ。
pub(super) struct LineCellRenderContext<'a> {
    /// 描画先ペインター
    pub(super) painter: &'a egui::Painter,
    /// ペイン幾何情報
    pub(super) geom: &'a PaneGeometry,
    /// ペイン共有描画パラメータ
    pub(super) params: &'a PaneRenderParams<'a>,
    /// バッファ行インデックス
    pub(super) line_idx: usize,
    /// 描画開始ビジュアル行
    pub(super) vis_row: usize,
    /// 水平スクロール開始列
    pub(super) scroll_col: usize,
    /// タブ幅
    pub(super) tab_width: usize,
    /// アクティブウィンドウかどうか
    pub(super) is_active_window: bool,
    /// 現在カーソル行かどうか
    pub(super) is_current_line: bool,
    /// 不可視展開後のカーソル列インデックス
    pub(super) mapped_cur_col: usize,
}

impl ViviviGuiApp {
    /// 1行分の表示文字列・シンタックス色・検索一致・Visual 選択状態・全角空白情報を構築し、
    /// マップ後のカーソル列インデックスを返します。
    pub(super) fn prepare_line_visual_buffers(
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

    /// カーソル位置へ IME Preedit の未確定文字列と下線をインライン描画します。
    fn draw_inline_ime_preedit(
        &self,
        ctx: &LineCellRenderContext<'_>,
        sub_row: &mut usize,
        local_col: &mut usize,
        abs_col: &mut usize,
    ) {
        if self.ime_preedit.is_empty() {
            return;
        }
        let painter = ctx.painter;
        let geom = ctx.geom;
        let pal = ctx.params.pal;
        let font_id = ctx.params.font_id;

        let mut ul_sub_row = *sub_row;
        let mut ul_start_col = *local_col;
        for pch in self.ime_preedit.chars() {
            let pw = UnicodeWidthChar::width(pch).unwrap_or(1).max(1);
            let prev_local_col = *local_col;
            if advance_wrap_cursor(sub_row, local_col, pw, geom.wrap_cols) {
                if ctx.vis_row + ul_sub_row < geom.visible_lines && prev_local_col > ctx.scroll_col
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
                ul_sub_row = *sub_row;
                ul_start_col = 0;
            }
            let sub_y = geom.text_start_y + ((ctx.vis_row + *sub_row) as f32) * geom.line_height;
            if ctx.vis_row + *sub_row < geom.visible_lines && *local_col >= ctx.scroll_col {
                let px =
                    geom.text_start_x + ((*local_col - ctx.scroll_col) as f32) * geom.char_width;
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
            *local_col += pw;
            *abs_col += pw;
        }
        if ctx.vis_row + ul_sub_row < geom.visible_lines && *local_col > ctx.scroll_col {
            let ul_s = ul_start_col.max(ctx.scroll_col);
            let ul_x1 = geom.text_start_x + ((ul_s - ctx.scroll_col) as f32) * geom.char_width;
            let ul_x2 =
                geom.text_start_x + ((*local_col - ctx.scroll_col) as f32) * geom.char_width;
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

    /// 1行分のテキストセル・背景ハイライト（Visual/検索/対応括弧/全角空白）および IME Preedit を描画し、
    /// `(最終 sub_row, カーソル表示座標 (sub_row, local_col))` を返します。
    pub(super) fn render_line_cells_and_ime(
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
                self.draw_inline_ime_preedit(ctx, &mut sub_row, &mut local_col, &mut abs_col);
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
}
