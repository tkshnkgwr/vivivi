//! エディタウィンドウ本体、シンタックスハイライト、選択範囲描画モジュール。

use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::tui::app::App;
use vivivi_vi::ViMode;

/// 個別のエディタウィンドウ枠線および内部バッファを描画します。
///
/// 画面分割時はウィンドウ番号とアクティブ状態（黄色強調枠線）を表示し、
/// 単一ウィンドウ時は枠線なしで全画面描画します。
///
/// # 引数
/// - `frame`: Ratatui の描画フレーム
/// - `app`: アプリケーション状態への参照
/// - `area`: 描画領域の矩形
/// - `win_idx`: ウィンドウインデックス（0-based）
/// - `is_active`: 現在フォーカスがあるウィンドウかどうか
pub fn render_window(frame: &mut Frame, app: &App, area: Rect, win_idx: usize, is_active: bool) {
    if app.windows.len() > 1 {
        let title = if is_active {
            format!(" [Win {} *Active*] ", win_idx + 1)
        } else {
            format!(" [Win {}] ", win_idx + 1)
        };
        let border_style = if is_active {
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::DarkGray)
        };
        let block = Block::default()
            .borders(Borders::ALL)
            .title(title)
            .border_style(border_style);
        let inner_area = block.inner(area);
        frame.render_widget(block, area);
        render_editor(frame, app, inner_area, win_idx, is_active);
    } else {
        render_editor(frame, app, area, win_idx, is_active);
    }
}

/// エディタ本体（変更追跡ガター、行番号、シンタックスハイライト、選択範囲反転、不可視文字）を描画します。
///
/// スクロールオフセットを考慮して画面可視範囲内の行のみをフォーマット・レンダリングします。
/// 各ウィンドウごとに独立したカーソル座標およびスクロール位置を適用します。
///
/// # 引数
/// - `frame`: Ratatui の描画フレーム
/// - `app`: アプリケーション状態への参照
/// - `area`: 描画対象領域の矩形
/// - `win_idx`: ウィンドウインデックス（0-based）
/// - `is_active`: アクティブウィンドウかどうか
pub fn render_editor(frame: &mut Frame, app: &App, area: Rect, win_idx: usize, is_active: bool) {
    // アクティブウィンドウはリアルタイムの app 状態、非アクティブウィンドウは個別保持された状態を取得
    let (cur, scroll) = if is_active {
        (app.cursor_pos(), app.scroll)
    } else if let Some(win) = app.windows.get(win_idx) {
        (win.cursor.pos, win.scroll)
    } else {
        (app.cursor_pos(), app.scroll)
    };

    let total_lines = app.buffer.line_count();
    let show_ruler = (app.show_ruler || app.is_csv_active) && area.height > 1;
    let max_display_lines = (area.height as usize).saturating_sub(usize::from(show_ruler));

    // カーソル位置の対応括弧ペアを探索
    let cursor_offset = app.buffer.cursor_to_position(cur);
    let paren_positions = if app.config.editing.match_paren {
        vivivi_core::get_cursor_matching_paren(&app.buffer, cursor_offset).map(|(p1, p2)| {
            (
                app.buffer.position_to_cursor(p1),
                app.buffer.position_to_cursor(p2),
            )
        })
    } else {
        None
    };

    let mut lines_spans = Vec::new();

    // 上部桁ルーラー行 (----+----1----+----2...) の描画
    if show_ruler {
        let prefix_w = super::editor_prefix_width(app);
        let content_w = (area.width as usize).saturating_sub(prefix_w);
        let ruler_scroll_col = if app.wrap { 0 } else { scroll.1 };
        let active_col = if is_active {
            let vcol = app.visual_col_at(cur.line, cur.col);
            Some(if app.wrap {
                vcol % content_w.max(1)
            } else {
                vcol
            })
        } else {
            None
        };
        let ruler_bg = app.active_theme.ui.bg_statusline.to_ratatui();
        let ruler_fg = app.active_theme.ui.fg_dimmed.to_ratatui();
        let base_style = Style::default().fg(ruler_fg).bg(ruler_bg);

        let mut ruler_spans = Vec::new();
        if prefix_w > 0 {
            let gutter_label = if let Some(c) = active_col {
                if app.show_line_numbers {
                    format!("{:>4} │ ", c + 1)
                } else {
                    " ".repeat(prefix_w)
                }
            } else {
                " ".repeat(prefix_w)
            };
            ruler_spans.push(Span::styled(
                gutter_label,
                Style::default()
                    .fg(Color::Yellow)
                    .bg(ruler_bg)
                    .add_modifier(Modifier::BOLD),
            ));
        }

        let mut chunk = String::new();
        for offset in 0..content_w {
            let col_0based = ruler_scroll_col + offset;
            let col_1based = col_0based + 1;
            let ch = if col_1based.is_multiple_of(10) {
                char::from_digit(((col_1based / 10) % 10) as u32, 10).unwrap_or('0')
            } else if col_1based.is_multiple_of(5) {
                '+'
            } else {
                '-'
            };
            if active_col == Some(col_0based) {
                if !chunk.is_empty() {
                    ruler_spans.push(Span::styled(std::mem::take(&mut chunk), base_style));
                }
                ruler_spans.push(Span::styled(
                    ch.to_string(),
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                ));
            } else {
                chunk.push(ch);
            }
        }
        if !chunk.is_empty() {
            ruler_spans.push(Span::styled(chunk, base_style));
        }
        lines_spans.push(Line::from(ruler_spans));
    }

    // アクティブな検索正規表現 (hlsearch)
    let active_search_re = app.active_search_regex();

    let mut line_idx = scroll.0;
    let body_limit = max_display_lines + usize::from(show_ruler);
    while line_idx < total_lines && lines_spans.len() < body_limit {
        // コード折り畳みによって隠されている行ならスキップ
        if app.vi.fold_manager.is_line_hidden(line_idx + 1) {
            line_idx += 1;
            continue;
        }

        let is_current_line = line_idx == cur.line;

        // 行番号のフォーマット
        let line_num_str = if !app.show_line_numbers {
            String::new()
        } else if app.relative_number {
            if is_current_line {
                format!("{:>4} ", line_idx + 1)
            } else {
                let rel = (line_idx as isize - cur.line as isize).unsigned_abs();
                format!("{:>4} ", rel)
            }
        } else {
            format!("{:>4} ", line_idx + 1)
        };
        let num_style = if is_current_line {
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::DarkGray)
        };

        // 行テキストの取得（CSVモード有効時は整列フォーマット適用）
        let raw_line = app.buffer.get_line(line_idx).unwrap_or_default();

        // ガター変更マーカーのスタイル判定（Git Diff 優先、未検出時は ChangeTracker にフォールバック）
        let git_change = app.git_line_change_at(line_idx);
        let (gutter_sym, gutter_style) = match git_change {
            vivivi_modes::GitLineChange::Added => (
                "▌",
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            ),
            vivivi_modes::GitLineChange::Modified => (
                "▌",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            vivivi_modes::GitLineChange::DeletedAbove
            | vivivi_modes::GitLineChange::DeletedBelow => (
                "▾",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            ),
            vivivi_modes::GitLineChange::Unchanged => {
                let marker = app.change_tracker.marker_at(line_idx, &raw_line);
                match marker {
                    vivivi_modes::LineChangeState::Added
                    | vivivi_modes::LineChangeState::Modified => (
                        "▌",
                        Style::default()
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD),
                    ),
                    vivivi_modes::LineChangeState::SavedModified => (
                        "▌",
                        Style::default()
                            .fg(Color::Green)
                            .add_modifier(Modifier::BOLD),
                    ),
                    vivivi_modes::LineChangeState::Unchanged => {
                        ("│", Style::default().fg(Color::DarkGray))
                    }
                }
            }
        };
        let display_line = if app.is_csv_active {
            app.csv_mode.format_line(&raw_line, is_current_line)
        } else {
            raw_line
        };

        // 閉じられた折り畳みブロックの開始行であるか判定
        let fold_placeholder = app
            .vi
            .fold_manager
            .get_fold_placeholder(line_idx + 1, &display_line);
        let is_fold_start = fold_placeholder.is_some();

        // 不可視文字可視化が有効な場合、専用フォーマットを適用（折り畳みプレースホルダー行は除外）
        let (processed_line, inv_info) = if let Some(ph) = fold_placeholder {
            (ph, None)
        } else if app.list_chars_config.enabled && !app.is_csv_active {
            let inv_chars = vivivi_modes::format_line_invisibles(
                &display_line,
                app.tab_width.max(1),
                &app.list_chars_config,
            );
            let s: String = inv_chars.iter().map(|c| c.ch).collect();
            (s, Some(inv_chars))
        } else {
            (display_line.clone(), None)
        };

        // 構文解析（シンタックスハイライト）トークンの取得
        let tokens = if is_fold_start {
            vec![vivivi_modes::SyntaxToken {
                text: processed_line.clone(),
                token_type: vivivi_modes::TokenType::Type,
            }]
        } else if app.is_csv_active {
            vec![vivivi_modes::SyntaxToken {
                text: display_line.clone(),
                token_type: vivivi_modes::TokenType::Text,
            }]
        } else if let Some(ref ts) = app.treesitter {
            let ast_tokens = ts.highlight_syntax_tokens(line_idx, &display_line);
            if !ast_tokens.is_empty() {
                ast_tokens
            } else {
                vivivi_modes::tokenize_line(&display_line, app.syntax_lang)
            }
        } else {
            vivivi_modes::tokenize_line(&display_line, app.syntax_lang)
        };

        // 各文字のベーススタイルを計算（:set list 展開時は元文字インデックスから展開後範囲へマッピング）
        let tab_w_setting = app.tab_width.max(1);
        let orig_to_disp = if inv_info.is_some() {
            Some(vivivi_modes::map_original_to_invisible_ranges(
                &display_line,
                tab_w_setting,
                &app.list_chars_config,
            ))
        } else {
            None
        };
        let chars: Vec<char> = processed_line.chars().collect();
        let default_text_style = Style::default().fg(app.active_theme.ui.fg_text.to_ratatui());
        let mut styles: Vec<Style> = vec![default_text_style; chars.len()];
        let apply_orig_range_style = |styles: &mut [Style], orig_col: usize, st: Style| {
            if let Some(ref map) = orig_to_disp {
                if let Some(&(ds, de)) = map.get(orig_col) {
                    let end = de.min(styles.len());
                    for s in styles.iter_mut().take(end).skip(ds) {
                        *s = st;
                    }
                }
            } else if orig_col < styles.len() {
                styles[orig_col] = st;
            }
        };

        let mut orig_idx = 0usize;
        for token in tokens {
            let token_style = match token.token_type {
                vivivi_modes::TokenType::Keyword => Style::default()
                    .fg(app.active_theme.syntax.keyword.to_ratatui())
                    .add_modifier(Modifier::BOLD),
                vivivi_modes::TokenType::Type => {
                    Style::default().fg(app.active_theme.syntax.type_name.to_ratatui())
                }
                vivivi_modes::TokenType::StringLiteral => {
                    Style::default().fg(app.active_theme.syntax.string.to_ratatui())
                }
                vivivi_modes::TokenType::Number => {
                    Style::default().fg(app.active_theme.syntax.number.to_ratatui())
                }
                vivivi_modes::TokenType::Comment => Style::default()
                    .fg(app.active_theme.syntax.comment.to_ratatui())
                    .add_modifier(Modifier::ITALIC),
                vivivi_modes::TokenType::Punctuation => {
                    Style::default().fg(app.active_theme.syntax.operator.to_ratatui())
                }
                vivivi_modes::TokenType::Text => default_text_style,
            };
            for _ in token.text.chars() {
                apply_orig_range_style(&mut styles, orig_idx, token_style);
                orig_idx += 1;
            }
        }

        // カレント行の背景色
        if is_current_line {
            let curline_bg = app.active_theme.ui.bg_statusline.to_ratatui();
            for s in &mut styles {
                *s = s.bg(curline_bg);
            }
        }

        // 不可視文字（タブ、EOL、全角スペース）の専用スタイル適用
        // ※カレント行背景色より後に適用することで、全角スペースのハイライト等が打ち消されないようにする
        if let Some(ref inv) = inv_info {
            for (idx, item) in inv.iter().enumerate() {
                if idx < styles.len() {
                    if item.is_zenkaku_space {
                        // 全角スペース: 文字サイズ（全角幅2マス）を維持したまま、ワインレッド背景で視認性を確保
                        styles[idx] = styles[idx]
                            .bg(Color::Rgb(120, 35, 35))
                            .fg(Color::LightRed)
                            .add_modifier(Modifier::BOLD);
                    } else if item.is_invisible {
                        styles[idx] = styles[idx].fg(Color::DarkGray);
                    }
                }
            }
        }

        // 検索キーワードの一致箇所ハイライト (hlsearch)
        if let Some(ref search_re) = active_search_re {
            let hl_style = Style::default()
                .bg(Color::Rgb(220, 150, 30))
                .fg(Color::Black)
                .add_modifier(Modifier::BOLD);

            for m in search_re.find_iter(&display_line) {
                let start_col = display_line[..m.start()].chars().count();
                let end_col = display_line[..m.end()].chars().count();
                for col_idx in start_col..end_col {
                    apply_orig_range_style(&mut styles, col_idx, hl_style);
                }
            }
        }

        // 対応括弧ペアのハイライト（コントラスト背景反転）
        if let Some((pos1, pos2)) = paren_positions {
            let paren_style = Style::default()
                .bg(Color::Rgb(70, 95, 140))
                .fg(Color::White)
                .add_modifier(Modifier::BOLD);

            if pos1.line == line_idx {
                apply_orig_range_style(&mut styles, pos1.col, paren_style);
            }
            if pos2.line == line_idx {
                apply_orig_range_style(&mut styles, pos2.col, paren_style);
            }
        }

        // ビジュアル選択範囲（文字/行/矩形ブロック）のハイライト（アクティブウィンドウのみ）
        if is_active && let Some(anchor) = app.cursor.anchor {
            let mode = app.mode();
            let min_line = anchor.line.min(cur.line);
            let max_line = anchor.line.max(cur.line);

            if line_idx >= min_line && line_idx <= max_line {
                let sel_style = Style::default()
                    .bg(app.active_theme.ui.bg_selection.to_ratatui())
                    .fg(app.active_theme.ui.fg_text.to_ratatui());
                let orig_len = orig_to_disp
                    .as_ref()
                    .map(|m| m.len())
                    .unwrap_or(styles.len());

                match mode {
                    ViMode::VisualBlock => {
                        let min_col = anchor.col.min(cur.col);
                        let max_col = anchor.col.max(cur.col);
                        for col_idx in min_col..=max_col.min(orig_len.saturating_sub(1)) {
                            apply_orig_range_style(&mut styles, col_idx, sel_style);
                        }
                    }
                    ViMode::VisualLine => {
                        styles.fill(sel_style);
                    }
                    ViMode::Visual => {
                        for col_idx in 0..orig_len {
                            let in_selection = if min_line == max_line {
                                let min_col = anchor.col.min(cur.col);
                                let max_col = anchor.col.max(cur.col);
                                col_idx >= min_col && col_idx <= max_col
                            } else if line_idx == min_line {
                                let start_col = if anchor.line <= cur.line {
                                    anchor.col
                                } else {
                                    cur.col
                                };
                                col_idx >= start_col
                            } else if line_idx == max_line {
                                let end_col = if anchor.line >= cur.line {
                                    anchor.col
                                } else {
                                    cur.col
                                };
                                col_idx <= end_col
                            } else {
                                true
                            };
                            if in_selection {
                                apply_orig_range_style(&mut styles, col_idx, sel_style);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }

        // 行スパンの構築（水平スクロールまたは行番号インデント維持折り返し適用）
        let base_bg = if is_current_line {
            Style::default().bg(Color::Rgb(30, 35, 45))
        } else {
            Style::default()
        };

        let mut row_spans = Vec::new();
        if !line_num_str.is_empty() {
            row_spans.push(Span::styled(line_num_str, num_style));
        }
        row_spans.push(Span::styled(gutter_sym, gutter_style));
        row_spans.push(Span::styled(" ", base_bg));

        let prefix_w = super::editor_prefix_width(app);
        let content_w = (area.width as usize).saturating_sub(prefix_w).max(1);
        let scroll_x = if app.wrap { 0 } else { scroll.1 };
        let mut visual_x = 0usize;
        let mut local_col = 0usize;
        let mut cur_chunk = String::new();
        let mut cur_style = Style::default();
        let mut chunk_has_started = false;

        for (i, &ch) in chars.iter().enumerate() {
            let ch_w = if ch == '\t' {
                tab_w_setting - (visual_x % tab_w_setting)
            } else {
                unicode_width::UnicodeWidthChar::width(ch).unwrap_or(1)
            };

            if app.wrap && local_col > 0 && local_col + ch_w > content_w {
                if !cur_chunk.is_empty() {
                    row_spans.push(Span::styled(std::mem::take(&mut cur_chunk), cur_style));
                }
                lines_spans.push(Line::from(std::mem::take(&mut row_spans)));
                if lines_spans.len() >= body_limit {
                    break;
                }
                row_spans.push(Span::styled(" ".repeat(prefix_w), base_bg));
                local_col = 0;
                chunk_has_started = false;
            }

            let char_end_x = visual_x + ch_w;

            if !app.wrap && char_end_x <= scroll_x {
                // スクロール開始位置より前はスキップ
                visual_x = char_end_x;
                continue;
            }

            let st = styles[i];
            if !chunk_has_started {
                cur_style = st;
                chunk_has_started = true;
            }

            let render_w = if !app.wrap && visual_x < scroll_x {
                char_end_x - scroll_x
            } else {
                ch_w
            };

            if st != cur_style && !cur_chunk.is_empty() {
                row_spans.push(Span::styled(cur_chunk.clone(), cur_style));
                cur_chunk.clear();
                cur_style = st;
            }

            if ch == '\t' {
                cur_chunk.push_str(&" ".repeat(render_w));
            } else if !app.wrap && visual_x < scroll_x {
                // スクロール境界を跨ぐ全角文字の左半分（欠けた部分）を半角スペースで補填
                cur_chunk.push_str(&" ".repeat(render_w));
            } else {
                cur_chunk.push(ch);
            }

            visual_x = char_end_x;
            local_col += ch_w;
        }

        if lines_spans.len() < body_limit {
            if !cur_chunk.is_empty() {
                row_spans.push(Span::styled(cur_chunk, cur_style));
            }
            if !row_spans.is_empty() {
                lines_spans.push(Line::from(row_spans));
            }
        }
        line_idx += 1;
    }

    // 末尾行以降の ~ チルダ表示（Vim伝統スタイル）
    while lines_spans.len() < area.height as usize {
        lines_spans.push(Line::from(Span::styled(
            "~",
            Style::default().fg(Color::Blue),
        )));
    }

    let paragraph = Paragraph::new(lines_spans);
    frame.render_widget(paragraph, area);
}
