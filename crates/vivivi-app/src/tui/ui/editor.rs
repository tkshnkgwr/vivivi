//! エディタウィンドウ本体、シンタックスハイライト、選択範囲描画モジュール。

use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};
use vivivi_core::CursorPosition;
use vivivi_modes::InvisibleChar;
use vivivi_vi::ViMode;

use crate::tui::app::App;

/// 1 論理行のスタイル計算に必要な共有コンテキスト。
struct LineStyleContext<'a> {
    app: &'a App,
    line_idx: usize,
    is_active: bool,
    is_current_line: bool,
    cur: CursorPosition,
    display_line: &'a str,
    processed_line: &'a str,
    is_fold_start: bool,
    inv_info: Option<&'a [InvisibleChar]>,
    active_search_re: Option<&'a regex::Regex>,
    paren_positions: Option<(CursorPosition, CursorPosition)>,
}

/// 1 論理行の水平スクロール／折り返し描画に必要なパラメータ。
struct RowWrapParams<'a> {
    chars: &'a [char],
    styles: &'a [Style],
    line_num_str: String,
    num_style: Style,
    gutter_sym: &'static str,
    gutter_style: Style,
    base_bg: Style,
    prefix_w: usize,
    content_w: usize,
    tab_w_setting: usize,
    wrap: bool,
    scroll_x: usize,
    body_limit: usize,
}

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

/// 上部桁ルーラー行 (`----+----1----+----2...`) を構築します。
fn build_ruler_line(
    app: &App,
    area_width: u16,
    cur: CursorPosition,
    scroll_col: usize,
    is_active: bool,
) -> Line<'static> {
    let prefix_w = super::editor_prefix_width(app);
    let content_w = (area_width as usize).saturating_sub(prefix_w);
    let ruler_scroll_col = if app.wrap { 0 } else { scroll_col };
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
    Line::from(ruler_spans)
}

/// ガター変更マーカーの記号とスタイル（Git Diff 優先、未検出時は ChangeTracker）を返します。
fn gutter_change_indicator(app: &App, line_idx: usize, raw_line: &str) -> (&'static str, Style) {
    let git_change = app.git_line_change_at(line_idx);
    match git_change {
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
        vivivi_modes::GitLineChange::DeletedAbove | vivivi_modes::GitLineChange::DeletedBelow => (
            "▾",
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        ),
        vivivi_modes::GitLineChange::Unchanged => {
            let marker = app.change_tracker.marker_at(line_idx, raw_line);
            match marker {
                vivivi_modes::LineChangeState::Added | vivivi_modes::LineChangeState::Modified => (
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
    }
}

/// 元論理行の列インデックスに対応する表示セル範囲へスタイルを適用します。
fn apply_orig_range_style(
    styles: &mut [Style],
    orig_to_disp: Option<&[(usize, usize)]>,
    orig_col: usize,
    st: Style,
) {
    if let Some(map) = orig_to_disp {
        if let Some(&(ds, de)) = map.get(orig_col) {
            let end = de.min(styles.len());
            for s in styles.iter_mut().take(end).skip(ds) {
                *s = st;
            }
        }
    } else if orig_col < styles.len() {
        styles[orig_col] = st;
    }
}

/// ビジュアル選択範囲（文字/行/矩形ブロック）のスタイルを文字配列へ上書き適用します。
fn apply_visual_selection_styles(
    ctx: &LineStyleContext<'_>,
    styles: &mut [Style],
    orig_to_disp: Option<&[(usize, usize)]>,
) {
    if !ctx.is_active {
        return;
    }
    let Some(anchor) = ctx.app.cursor.anchor else {
        return;
    };
    let mode = ctx.app.mode();
    let min_line = anchor.line.min(ctx.cur.line);
    let max_line = anchor.line.max(ctx.cur.line);

    if ctx.line_idx < min_line || ctx.line_idx > max_line {
        return;
    }

    let sel_style = Style::default()
        .bg(ctx.app.active_theme.ui.bg_selection.to_ratatui())
        .fg(ctx.app.active_theme.ui.fg_text.to_ratatui());
    let orig_len = orig_to_disp.map(|m| m.len()).unwrap_or(styles.len());

    match mode {
        ViMode::VisualBlock => {
            let min_col = anchor.col.min(ctx.cur.col);
            let max_col = anchor.col.max(ctx.cur.col);
            for col_idx in min_col..=max_col.min(orig_len.saturating_sub(1)) {
                apply_orig_range_style(styles, orig_to_disp, col_idx, sel_style);
            }
        }
        ViMode::VisualLine => {
            styles.fill(sel_style);
        }
        ViMode::Visual => {
            for col_idx in 0..orig_len {
                let in_selection = if min_line == max_line {
                    let min_col = anchor.col.min(ctx.cur.col);
                    let max_col = anchor.col.max(ctx.cur.col);
                    col_idx >= min_col && col_idx <= max_col
                } else if ctx.line_idx == min_line {
                    let start_col = if anchor.line <= ctx.cur.line {
                        anchor.col
                    } else {
                        ctx.cur.col
                    };
                    col_idx >= start_col
                } else if ctx.line_idx == max_line {
                    let end_col = if anchor.line >= ctx.cur.line {
                        anchor.col
                    } else {
                        ctx.cur.col
                    };
                    col_idx <= end_col
                } else {
                    true
                };
                if in_selection {
                    apply_orig_range_style(styles, orig_to_disp, col_idx, sel_style);
                }
            }
        }
        _ => {}
    }
}

/// 1 論理行分の表示文字ごとの最終スタイル配列（構文・カレント行・不可視文字・検索・括弧・選択）を算出します。
fn compute_line_styles(ctx: &LineStyleContext<'_>, chars_len: usize) -> Vec<Style> {
    let app = ctx.app;
    let tokens = if ctx.is_fold_start {
        vec![vivivi_modes::SyntaxToken {
            text: ctx.processed_line.to_string(),
            token_type: vivivi_modes::TokenType::Type,
        }]
    } else if app.is_csv_active {
        vec![vivivi_modes::SyntaxToken {
            text: ctx.display_line.to_string(),
            token_type: vivivi_modes::TokenType::Text,
        }]
    } else if let Some(ref ts) = app.treesitter {
        let ast_tokens = ts.highlight_syntax_tokens(ctx.line_idx, ctx.display_line);
        if !ast_tokens.is_empty() {
            ast_tokens
        } else {
            vivivi_modes::tokenize_line(ctx.display_line, app.syntax_lang)
        }
    } else {
        vivivi_modes::tokenize_line(ctx.display_line, app.syntax_lang)
    };

    let tab_w_setting = app.tab_width.max(1);
    let orig_to_disp = ctx.inv_info.map(|_| {
        vivivi_modes::map_original_to_invisible_ranges(
            ctx.display_line,
            tab_w_setting,
            &app.list_chars_config,
        )
    });
    let orig_map_ref = orig_to_disp.as_deref();

    let default_text_style = Style::default().fg(app.active_theme.ui.fg_text.to_ratatui());
    let mut styles: Vec<Style> = vec![default_text_style; chars_len];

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
            apply_orig_range_style(&mut styles, orig_map_ref, orig_idx, token_style);
            orig_idx += 1;
        }
    }

    // カレント行の背景色
    if ctx.is_current_line {
        let curline_bg = app.active_theme.ui.bg_statusline.to_ratatui();
        for s in &mut styles {
            *s = s.bg(curline_bg);
        }
    }

    // 不可視文字（タブ、EOL、全角スペース）の専用スタイル適用
    // ※カレント行背景色より後に適用することで、全角スペースのハイライト等が打ち消されないようにする
    if let Some(inv) = ctx.inv_info {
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
    if let Some(search_re) = ctx.active_search_re {
        let hl_style = Style::default()
            .bg(Color::Rgb(220, 150, 30))
            .fg(Color::Black)
            .add_modifier(Modifier::BOLD);

        for m in search_re.find_iter(ctx.display_line) {
            let start_col = ctx.display_line[..m.start()].chars().count();
            let end_col = ctx.display_line[..m.end()].chars().count();
            for col_idx in start_col..end_col {
                apply_orig_range_style(&mut styles, orig_map_ref, col_idx, hl_style);
            }
        }
    }

    // 対応括弧ペアのハイライト（コントラスト背景反転）
    if let Some((pos1, pos2)) = ctx.paren_positions {
        let paren_style = Style::default()
            .bg(Color::Rgb(70, 95, 140))
            .fg(Color::White)
            .add_modifier(Modifier::BOLD);

        if pos1.line == ctx.line_idx {
            apply_orig_range_style(&mut styles, orig_map_ref, pos1.col, paren_style);
        }
        if pos2.line == ctx.line_idx {
            apply_orig_range_style(&mut styles, orig_map_ref, pos2.col, paren_style);
        }
    }

    apply_visual_selection_styles(ctx, &mut styles, orig_map_ref);
    styles
}

/// 1 論理行へ水平スクロールまたは行番号インデント維持折り返しを適用し、`lines_spans` へ追加します。
fn push_wrapped_row_lines(params: RowWrapParams<'_>, lines_spans: &mut Vec<Line<'static>>) {
    let mut row_spans = Vec::new();
    if !params.line_num_str.is_empty() {
        row_spans.push(Span::styled(params.line_num_str, params.num_style));
    }
    row_spans.push(Span::styled(params.gutter_sym, params.gutter_style));
    row_spans.push(Span::styled(" ", params.base_bg));

    let mut visual_x = 0usize;
    let mut local_col = 0usize;
    let mut cur_chunk = String::new();
    let mut cur_style = Style::default();
    let mut chunk_has_started = false;

    for (i, &ch) in params.chars.iter().enumerate() {
        let ch_w = if ch == '\t' {
            params.tab_w_setting - (visual_x % params.tab_w_setting)
        } else {
            unicode_width::UnicodeWidthChar::width(ch).unwrap_or(1)
        };

        if params.wrap && local_col > 0 && local_col + ch_w > params.content_w {
            if !cur_chunk.is_empty() {
                row_spans.push(Span::styled(std::mem::take(&mut cur_chunk), cur_style));
            }
            lines_spans.push(Line::from(std::mem::take(&mut row_spans)));
            if lines_spans.len() >= params.body_limit {
                break;
            }
            row_spans.push(Span::styled(" ".repeat(params.prefix_w), params.base_bg));
            local_col = 0;
            chunk_has_started = false;
        }

        let char_end_x = visual_x + ch_w;

        if !params.wrap && char_end_x <= params.scroll_x {
            // スクロール開始位置より前はスキップ
            visual_x = char_end_x;
            continue;
        }

        let st = params.styles[i];
        if !chunk_has_started {
            cur_style = st;
            chunk_has_started = true;
        }

        let render_w = if !params.wrap && visual_x < params.scroll_x {
            char_end_x - params.scroll_x
        } else {
            ch_w
        };

        if st != cur_style && !cur_chunk.is_empty() {
            row_spans.push(Span::styled(cur_chunk.clone(), cur_style));
            cur_chunk.clear();
            cur_style = st;
        }

        if ch == '\t' || (!params.wrap && visual_x < params.scroll_x) {
            // タブまたはスクロール境界を跨ぐ全角文字の左半分を半角スペースで補填
            cur_chunk.push_str(&" ".repeat(render_w));
        } else {
            cur_chunk.push(ch);
        }

        visual_x = char_end_x;
        local_col += ch_w;
    }

    if lines_spans.len() < params.body_limit {
        if !cur_chunk.is_empty() {
            row_spans.push(Span::styled(cur_chunk, cur_style));
        }
        if !row_spans.is_empty() {
            lines_spans.push(Line::from(row_spans));
        }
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
    if show_ruler {
        lines_spans.push(build_ruler_line(app, area.width, cur, scroll.1, is_active));
    }

    // アクティブな検索正規表現 (hlsearch)
    let active_search_re = app.active_search_regex();
    let prefix_w = super::editor_prefix_width(app);
    let content_w = (area.width as usize).saturating_sub(prefix_w).max(1);
    let tab_w_setting = app.tab_width.max(1);
    let scroll_x = if app.wrap { 0 } else { scroll.1 };

    let mut line_idx = scroll.0;
    let body_limit = max_display_lines + usize::from(show_ruler);
    while line_idx < total_lines && lines_spans.len() < body_limit {
        // コード折り畳みによって隠されている行ならスキップ
        if app.vi.fold_manager.is_line_hidden(line_idx + 1) {
            line_idx += 1;
            continue;
        }

        let is_current_line = line_idx == cur.line;

        let line_num_str = if !app.show_line_numbers {
            String::new()
        } else if app.relative_number && !is_current_line {
            let rel = (line_idx as isize - cur.line as isize).unsigned_abs();
            format!("{:>4} ", rel)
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

        let raw_line = app.buffer.get_line(line_idx).unwrap_or_default();
        let (gutter_sym, gutter_style) = gutter_change_indicator(app, line_idx, &raw_line);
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

        let (processed_line, inv_info) = if let Some(ph) = fold_placeholder {
            (ph, None)
        } else if app.list_chars_config.enabled && !app.is_csv_active {
            let inv_chars = vivivi_modes::format_line_invisibles(
                &display_line,
                tab_w_setting,
                &app.list_chars_config,
            );
            let s: String = inv_chars.iter().map(|c| c.ch).collect();
            (s, Some(inv_chars))
        } else {
            (display_line.clone(), None)
        };

        let chars: Vec<char> = processed_line.chars().collect();
        let styles = compute_line_styles(
            &LineStyleContext {
                app,
                line_idx,
                is_active,
                is_current_line,
                cur,
                display_line: &display_line,
                processed_line: &processed_line,
                is_fold_start,
                inv_info: inv_info.as_deref(),
                active_search_re: active_search_re.as_ref(),
                paren_positions,
            },
            chars.len(),
        );

        let base_bg = if is_current_line {
            Style::default().bg(Color::Rgb(30, 35, 45))
        } else {
            Style::default()
        };

        push_wrapped_row_lines(
            RowWrapParams {
                chars: &chars,
                styles: &styles,
                line_num_str,
                num_style,
                gutter_sym,
                gutter_style,
                base_bg,
                prefix_w,
                content_w,
                tab_w_setting,
                wrap: app.wrap,
                scroll_x,
                body_limit,
            },
            &mut lines_spans,
        );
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
