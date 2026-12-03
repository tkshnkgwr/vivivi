//! テキスト整列、一括挿入、マクロ、文字変換、略語展開コマンド処理モジュール (`:align`, `:abbrev`, `:zenkaku` など)。

use crate::tui::app::App;
use crate::tui::event::play_macro;

/// Ex コマンド先頭の範囲指定プレフィックス解析結果
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExRangeSpec {
    /// 範囲プレフィックスなし（ビジュアル選択があれば選択範囲、なければ全体）
    Implicit,
    /// `%`（バッファ全体）
    WholeBuffer,
    /// `'<,'>`（ビジュアル選択範囲、未選択時は現在行）
    VisualSelection,
    /// 明示的な行範囲（0-based, inclusive）
    Lines(usize, usize),
}

/// 先頭から1つの行アドレス（`1以上の数値` / `.` / `$`）を解析し、`(0-based 行番号, 残り文字列)` を返します。
fn parse_line_addr_prefix<'a>(app: &App, input: &'a str) -> Option<(usize, &'a str)> {
    let s = input.trim_start();
    if let Some(rest) = s.strip_prefix('.') {
        return Some((app.cursor.pos.line, rest));
    }
    if let Some(rest) = s.strip_prefix('$') {
        let last = app.buffer.line_count().saturating_sub(1);
        return Some((last, rest));
    }
    let digit_end = s.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digit_end > 0
        && let Ok(num) = s[..digit_end].parse::<usize>()
    {
        return Some((num.saturating_sub(1), &s[digit_end..]));
    }
    None
}

/// Ex コマンド文字列の先頭から範囲指定プレフィックス（`%`, `'<,'>`, `N,M`, `.,$`, `N`）を分離します。
fn parse_ex_range_prefix<'a>(app: &App, trimmed: &'a str) -> (ExRangeSpec, &'a str) {
    if let Some(rest) = trimmed.strip_prefix('%') {
        let cmd = rest.trim_start();
        if cmd.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) {
            return (ExRangeSpec::WholeBuffer, cmd);
        }
    }
    if let Some(rest) = trimmed.strip_prefix("'<,'>") {
        let cmd = rest.trim_start();
        if cmd.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) {
            return (ExRangeSpec::VisualSelection, cmd);
        }
    }
    if let Some((start_line, rest1)) = parse_line_addr_prefix(app, trimmed) {
        let rest1_trimmed = rest1.trim_start();
        if let Some(after_comma) = rest1_trimmed.strip_prefix(',') {
            if let Some((end_line, rest2)) = parse_line_addr_prefix(app, after_comma) {
                let cmd = rest2.trim_start();
                if cmd.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) {
                    return (ExRangeSpec::Lines(start_line, end_line), cmd);
                }
            }
        } else if rest1_trimmed
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic())
        {
            return (ExRangeSpec::Lines(start_line, start_line), rest1_trimmed);
        }
    }
    (ExRangeSpec::Implicit, trimmed)
}

/// `ExRangeSpec` を各コマンド実装へ渡す `Option<(usize, usize)>` へ解決します。
fn resolve_explicit_range(app: &App, range: ExRangeSpec) -> Option<(usize, usize)> {
    match range {
        ExRangeSpec::Implicit => None,
        ExRangeSpec::WholeBuffer => Some((0, app.buffer.line_count().saturating_sub(1))),
        ExRangeSpec::VisualSelection => {
            if app.cursor.anchor.is_some() {
                None
            } else {
                Some((app.cursor.pos.line, app.cursor.pos.line))
            }
        }
        ExRangeSpec::Lines(s, e) => Some((s, e)),
    }
}

/// テキスト編集・変換・マクロ関連の ex コマンドを処理します。
///
/// コマンドを処理した場合は `true`、合致しなかった場合は `false` を返します。
pub(crate) fn handle_text_command(app: &mut App, trimmed: &str, raw_trim_start: &str) -> bool {
    let (range_spec, cmd) = parse_ex_range_prefix(app, trimmed);
    let (_, raw_cmd) = parse_ex_range_prefix(app, raw_trim_start);
    let explicit_range = resolve_explicit_range(app, range_spec);
    let is_implicit = range_spec == ExRangeSpec::Implicit;

    match cmd {
        // --- テキストアライン (:align <target>, :align left/center/right) ---
        "align left" | "left" if is_implicit => {
            app.align_keisen_box(vivivi_modes::BoxAlignment::Left);
            true
        }
        "align center" | "center" if is_implicit => {
            app.align_keisen_box(vivivi_modes::BoxAlignment::Center);
            true
        }
        "align right" | "right" if is_implicit => {
            app.align_keisen_box(vivivi_modes::BoxAlignment::Right);
            true
        }
        _ if cmd.starts_with("align ") => {
            let target = cmd[6..].trim();
            match target {
                "left" if is_implicit => app.align_keisen_box(vivivi_modes::BoxAlignment::Left),
                "center" if is_implicit => app.align_keisen_box(vivivi_modes::BoxAlignment::Center),
                "right" if is_implicit => app.align_keisen_box(vivivi_modes::BoxAlignment::Right),
                _ => app.align_in_line_range(target, explicit_range),
            }
            true
        }

        // --- リナンバ (:renumber [start] [step], :renum [start] [step]) ---
        _ if cmd == "renumber"
            || cmd == "renum"
            || cmd.starts_with("renumber ")
            || cmd.starts_with("renum ") =>
        {
            let parts: Vec<&str> = cmd.split_whitespace().collect();
            let start = parts
                .get(1)
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(1);
            let step = parts
                .get(2)
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(1);
            app.renumber_in_line_range(start, step, explicit_range);
            true
        }

        // --- 行頭行末一括挿入 (:insbeg, :insend, :begend, :insbegend) ---
        _ if raw_cmd.starts_with("insbeg ") => {
            let beg = &raw_cmd[7..];
            app.insert_beg_end_in_line_range(beg, "", true, true, explicit_range);
            true
        }
        _ if raw_cmd.starts_with("insend ") => {
            let end = &raw_cmd[7..];
            app.insert_beg_end_in_line_range("", end, false, true, explicit_range);
            true
        }
        _ if cmd.starts_with("begend ") || cmd.starts_with("insbegend ") => {
            let rest = cmd
                .strip_prefix("begend ")
                .or_else(|| cmd.strip_prefix("insbegend "))
                .unwrap_or(cmd)
                .trim();
            if let Some((b, e)) = rest.split_once(' ') {
                app.insert_beg_end_in_line_range(b.trim(), e.trim(), true, true, explicit_range);
            } else {
                app.insert_beg_end_in_line_range(rest, rest, true, true, explicit_range);
            }
            true
        }

        // --- 静的略語展開 (:abbrev [key val], :ab [key val]) ---
        _ if is_implicit && (trimmed.starts_with("abbrev ") || trimmed.starts_with("ab ")) => {
            let rest = trimmed
                .strip_prefix("abbrev ")
                .or_else(|| trimmed.strip_prefix("ab "))
                .unwrap_or(trimmed)
                .trim();
            if let Some((k, v)) = rest.split_once(' ') {
                app.abbrev.register(k.trim(), v.trim());
                app.status_message = Some(format!("略語登録: '{}' -> '{}'", k.trim(), v.trim()));
            } else {
                app.status_message = Some(format!("略語登録数: {} 件", app.abbrev.len()));
            }
            true
        }
        "abbrev" | "ab" if is_implicit => {
            app.status_message = Some(format!(
                "略語登録数: {} 件 (挿入モードで Ctrl-; / Alt-; / F4 で展開)",
                app.abbrev.len()
            ));
            true
        }

        // --- ダイナミックマクロ (:dmacro) ---
        "dmacro" if is_implicit => {
            app.trigger_dynamic_macro();
            true
        }

        // --- 字句編集予測 (:lexedit) ---
        "lexedit" if is_implicit => {
            app.trigger_lex_edit();
            true
        }

        // --- Zen-Coding展開 (:zen [expr], :zencoding [expr]) ---
        _ if is_implicit && (trimmed.starts_with("zen ") || trimmed.starts_with("zencoding ")) => {
            let query = trimmed
                .strip_prefix("zen ")
                .or_else(|| trimmed.strip_prefix("zencoding "))
                .unwrap_or(trimmed)
                .trim();
            if let Some(expanded) = vivivi_modes::expand_zen_coding(query) {
                let cur = app.cursor_pos();
                let pos = app.buffer.cursor_to_position(cur);
                app.buffer.open_undo_block();
                app.buffer.insert_text(pos, &expanded);
                app.buffer.close_undo_block();
                app.status_message = Some(format!("Zen-Coding展開: '{query}'"));
            } else {
                app.status_message = Some(format!("Zen-Coding構文エラー: '{query}'"));
            }
            true
        }
        "zen" | "zencoding" if is_implicit => {
            app.trigger_zen_coding();
            true
        }

        // --- キーボードマクロ (:macro record / stop / play) ---
        "macro record" if is_implicit => {
            if !app.is_recording_macro {
                app.toggle_macro_recording();
            }
            true
        }
        "macro stop" if is_implicit => {
            if app.is_recording_macro {
                app.toggle_macro_recording();
            }
            true
        }
        "macro play" if is_implicit => {
            play_macro(app);
            true
        }

        // --- ローマ字日本語検索 (:migemo <query>, :m <query>) ---
        _ if is_implicit && (trimmed.starts_with("migemo ") || trimmed.starts_with("m ")) => {
            let query = if let Some(q) = trimmed.strip_prefix("migemo ") {
                q.trim()
            } else if let Some(q) = trimmed.strip_prefix("m ") {
                q.trim()
            } else {
                ""
            };
            if !query.is_empty() {
                app.execute_migemo_search(query);
            } else {
                app.is_migemo_search = true;
                app.migemo_query.clear();
                app.status_message = Some(
                    "g/ (ローマ字入力で日本語検索 - Enterで確定, Escでキャンセル)".to_string(),
                );
            }
            true
        }
        "migemo" if is_implicit => {
            app.is_migemo_search = true;
            app.migemo_query.clear();
            app.status_message =
                Some("g/ (ローマ字入力で日本語検索 - Enterで確定, Escでキャンセル)".to_string());
            true
        }

        // --- 文字変換 (:zenkaku, :hankaku, :hiragana, :katakana, etc.) ---
        "zenkaku" => {
            app.convert_text_in_range(
                vivivi_modes::ConversionType::ToZenkakuAlphanumeric,
                explicit_range,
            );
            true
        }
        "hankaku" => {
            app.convert_text_in_range(
                vivivi_modes::ConversionType::ToHankakuAlphanumeric,
                explicit_range,
            );
            true
        }
        "hiragana" => {
            app.convert_text_in_range(vivivi_modes::ConversionType::ToHiragana, explicit_range);
            true
        }
        "katakana" => {
            app.convert_text_in_range(vivivi_modes::ConversionType::ToKatakana, explicit_range);
            true
        }
        "hankata" => {
            app.convert_text_in_range(
                vivivi_modes::ConversionType::ToHankakuKatakana,
                explicit_range,
            );
            true
        }
        "zenkata" => {
            app.convert_text_in_range(
                vivivi_modes::ConversionType::ToZenkakuKatakana,
                explicit_range,
            );
            true
        }
        "toupper" => {
            app.convert_text_in_range(vivivi_modes::ConversionType::ToUppercase, explicit_range);
            true
        }
        "tolower" => {
            app.convert_text_in_range(vivivi_modes::ConversionType::ToLowercase, explicit_range);
            true
        }

        // --- BOX選択数値集計 (:calc, :sum, :total) ---
        "calc" | "sum" | "total" if is_implicit => {
            app.calculate_current_box_selection();
            true
        }

        // --- クリップボード履歴 (:cbhist, :history) ---
        "cbhist" | "history" | "clipboard" if is_implicit => {
            app.show_clipboard_hist = true;
            app.selected_cb_idx = 0;
            app.status_message =
                Some("クリップボード履歴 (j/k:選択, Enter:貼付, Esc:閉じる)".to_string());
            true
        }

        // --- 行ソート (:sort, :%sort, :'<,'>sort, :1,5sort [!/i/r/u/n]) ---
        _ if try_execute_sort_command(app, trimmed) => true,

        _ => false,
    }
}

/// `:sort` 系コマンド（範囲指定および `!`/`i`/`r`/`u`/`n` フラグ付き）を解析・実行します。
fn try_execute_sort_command(app: &mut App, trimmed: &str) -> bool {
    let parse_line_ref = |token: &str, app: &App| -> Option<usize> {
        let t = token.trim();
        if t == "." {
            Some(app.cursor.pos.line)
        } else if t == "$" {
            let mut last = app.buffer.line_count().saturating_sub(1);
            if last > 0 && app.buffer.get_line(last).as_deref() == Some("") {
                last -= 1;
            }
            Some(last)
        } else {
            t.parse::<usize>().ok().map(|n| n.saturating_sub(1))
        }
    };

    let (range_opt, after_sort) = if let Some(rest) = trimmed.strip_prefix("%sort") {
        (None, rest)
    } else if let Some(rest) = trimmed.strip_prefix("'<,'>sort") {
        let range = match app.cursor.anchor {
            Some(anchor) => (
                anchor.line.min(app.cursor.pos.line),
                anchor.line.max(app.cursor.pos.line),
            ),
            None => (app.cursor.pos.line, app.cursor.pos.line),
        };
        (Some(range), rest)
    } else if let Some(rest) = trimmed.strip_prefix("sort") {
        (None, rest)
    } else if let Some((range_part, after)) = trimmed.split_once("sort")
        && !range_part.is_empty()
        && let Some((s_str, e_str)) = range_part.split_once(',')
        && let (Some(s), Some(e)) = (parse_line_ref(s_str, app), parse_line_ref(e_str, app))
    {
        (Some((s, e)), after)
    } else {
        return false;
    };

    let is_sort_cmd = after_sort.is_empty()
        || after_sort.starts_with('!')
        || after_sort.chars().next().is_some_and(char::is_whitespace);
    if !is_sort_cmd {
        return false;
    }

    match vivivi_modes::parse_sort_flags(after_sort) {
        Ok(options) => {
            let sorted_len = app.sort_buffer_lines(range_opt, options);
            if trimmed.starts_with("'<,'>") {
                app.cursor.anchor = None;
            }
            app.status_message = Some(format!("{sorted_len} 行をソートしました"));
        }
        Err(err) => {
            app.status_message = Some(format!("sort 構文エラー: {err}"));
        }
    }
    true
}
