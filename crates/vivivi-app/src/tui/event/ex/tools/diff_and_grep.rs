//! 外部コマンドフィルター・空白削除・ToDo抽出・Diff・Grep 検索コマンド処理モジュール。

use crate::tui::app::App;

/// 外部コマンドパイプ、末尾空白削除、ToDo、差分比較、および Grep 検索コマンドを処理します。
pub(super) fn handle(app: &mut App, trimmed: &str) -> bool {
    // :r !<cmd> / :r!<cmd> / :read !<cmd> / :read!<cmd>
    if let Some(cmd) = trimmed
        .strip_prefix("r !")
        .or_else(|| trimmed.strip_prefix("r!"))
        .or_else(|| trimmed.strip_prefix("read !"))
        .or_else(|| trimmed.strip_prefix("read!"))
    {
        let cmd = cmd.trim();
        match app.read_command_into_buffer(cmd, None) {
            Ok(count) => {
                app.status_message = Some(format!(":r !{cmd} ➔ {count} 行を挿入しました"));
            }
            Err(e) => {
                app.status_message = Some(format!("コマンド読込エラー: {e}"));
            }
        }
        return true;
    }

    // :%!sort などのバッファ全体外部コマンドフィルター置換
    if let Some(cmd) = trimmed.strip_prefix("%!") {
        let cmd = cmd.trim();
        let line_count = app.buffer.line_count();
        match app.filter_range_with_command(cmd, 0, line_count.saturating_sub(1)) {
            Ok(count) => {
                app.status_message = Some(format!(":%!{cmd} ➔ {count} 行に置換しました"));
            }
            Err(e) => {
                app.status_message = Some(format!("フィルターエラー: {e}"));
            }
        }
        return true;
    }

    // :'<,'>!sort などの選択範囲外部コマンドフィルター置換
    if let Some(cmd) = trimmed.strip_prefix("'<,'>!") {
        let cmd = cmd.trim();
        let (start, end) = match app.cursor.anchor {
            Some(anchor) => (
                anchor.line.min(app.cursor.pos.line),
                anchor.line.max(app.cursor.pos.line),
            ),
            None => (app.cursor.pos.line, app.cursor.pos.line),
        };
        match app.filter_range_with_command(cmd, start, end) {
            Ok(count) => {
                app.status_message = Some(format!(":'<,'>!{cmd} ➔ {count} 行に置換しました"));
            }
            Err(e) => {
                app.status_message = Some(format!("フィルターエラー: {e}"));
            }
        }
        return true;
    }

    // --- 末尾空白一括削除 (:trim, :%trim, :'<,'>trim, :10,20trim [zenkaku|half]) ---
    // ※ :trim? や :trim_on_save 等の設定コマンドを乗っ取らないよう厳密に境界判定する
    let is_trim_cmd = |s: &str| -> bool {
        if let Some(rest) = s
            .strip_prefix("%trim")
            .or_else(|| s.strip_prefix("'<,'>trim"))
            .or_else(|| s.strip_prefix("trim"))
        {
            return rest.is_empty() || rest.starts_with(' ');
        }
        if let Some((range_part, rest)) = s.split_once("trim") {
            let valid_range = range_part.contains(',')
                && range_part
                    .chars()
                    .all(|c| c.is_ascii_digit() || c == ',' || c == ' ');
            return valid_range && (rest.is_empty() || rest.starts_with(' '));
        }
        false
    };
    if is_trim_cmd(trimmed) {
        let (range_opt, rest) = if let Some(r) = trimmed.strip_prefix("%trim") {
            (None, r.trim())
        } else if let Some(r) = trimmed.strip_prefix("'<,'>trim") {
            let (start, end) = match app.cursor.anchor {
                Some(anchor) => (
                    anchor.line.min(app.cursor.pos.line),
                    anchor.line.max(app.cursor.pos.line),
                ),
                None => (app.cursor.pos.line, app.cursor.pos.line),
            };
            (Some((start, end)), r.trim())
        } else if let Some(r) = trimmed.strip_prefix("trim") {
            (None, r.trim())
        } else if let Some((range_part, r)) = trimmed.split_once("trim") {
            if let Some((s_str, e_str)) = range_part.split_once(',') {
                let s = s_str.trim().parse::<usize>().unwrap_or(1).saturating_sub(1);
                let e = e_str
                    .trim()
                    .parse::<usize>()
                    .unwrap_or(s + 1)
                    .saturating_sub(1);
                (Some((s, e)), r.trim())
            } else {
                (None, r.trim())
            }
        } else {
            (None, "")
        };

        let kind = match rest {
            "half" => vivivi_modes::trim::TrimKind::Half,
            "zenkaku" => vivivi_modes::trim::TrimKind::Zenkaku,
            _ => vivivi_modes::trim::TrimKind::All,
        };

        let total_lines = app.buffer.line_count();
        let modified = app.trim_trailing_whitespace(range_opt, kind);
        if modified > 0 {
            app.status_message = Some(format!(
                "Trim: {} 行の末尾空白を削除しました (全 {} 行)",
                modified, total_lines
            ));
        } else {
            app.status_message = Some("Trim: 末尾空白はありませんでした".to_string());
        }
        return true;
    }

    // --- 外部コマンド実行・選択テキストパイプ連携 (:!, :w !) ---
    if let Some(cmd) = trimmed.strip_prefix("w !") {
        let cmd = cmd.trim();
        let input_text = if let Some(sel) = app.get_selected_text() {
            sel
        } else {
            app.buffer.to_string()
        };
        match app.pipe_command_with_input(cmd, &input_text) {
            Ok(output) => {
                let first_line = output.lines().next().unwrap_or("[出力なし]");
                app.status_message = Some(format!(":w !{cmd} ➔ {first_line}"));
            }
            Err(e) => {
                app.status_message = Some(format!("コマンド実行エラー: {e}"));
            }
        }
        return true;
    }

    if trimmed == "!" {
        match app.execute_selected_text() {
            Ok(output) => {
                let first_line = output.lines().next().unwrap_or("[完了]");
                app.status_message = Some(format!("選択テキスト実行結果: {first_line}"));
            }
            Err(e) => {
                app.status_message = Some(format!("実行エラー: {e}"));
            }
        }
        return true;
    }

    if let Some(cmd) = trimmed.strip_prefix('!') {
        let cmd = cmd.trim();
        if !cmd.is_empty() {
            let res = if app.get_selected_text().is_some() {
                app.pipe_selected_text(cmd)
            } else {
                app.execute_shell_command(cmd)
            };
            match res {
                Ok(output) => {
                    let first_line = output.lines().next().unwrap_or("[完了]");
                    app.status_message = Some(format!("!{cmd} ➔ {first_line}"));
                    app.request_file_tree_refresh();
                }
                Err(e) => {
                    app.status_message = Some(format!("コマンド実行エラー: {e}"));
                }
            }
            return true;
        }
    }

    match trimmed {
        // --- ToDo抽出・一覧プレビュー (:todo, :undone) ---
        "todo" | "undone" => {
            let content = app.buffer.to_string();
            let file_name = app.file_path.as_ref().and_then(|p| p.to_str());
            let todos = vivivi_modes::scan_buffer_todos(&content, file_name);
            if todos.is_empty() {
                app.status_message =
                    Some("バッファ内に ToDo タグは見つかりませんでした".to_string());
            } else {
                let mut lines = vec![
                    format!("# バッファ内 ToDo 一覧 (全 {} 件)", todos.len()),
                    "".to_string(),
                ];
                for t in &todos {
                    lines.push(format!("* 行 {:>4} [{:?}]: {}", t.lineno, t.tag, t.message));
                }
                app.preview_lines = lines;
                app.preview_is_print = false;
                app.show_preview = true;
                app.preview_scroll = 0;
                app.status_message = Some(format!(
                    "ToDo: {} 件を抽出しました (Escで閉じる)",
                    todos.len()
                ));
            }
            true
        }

        // --- 差分比較プレビュー (:diff [path]) ---
        "diff" => {
            if let Some(ref path) = app.file_path {
                if let Ok(orig) = std::fs::read_to_string(path) {
                    let cur = app.buffer.to_string();
                    let diff_text = vivivi_modes::create_unified_diff(
                        &orig,
                        &cur,
                        &format!("a/{}", path.display()),
                        &format!("b/{}", path.display()),
                    );
                    app.preview_lines = diff_text.lines().map(|s| s.to_string()).collect();
                    app.preview_is_print = false;
                    app.show_preview = true;
                    app.preview_scroll = 0;
                    app.status_message = Some("保存前との差分を表示中 (Escで閉じる)".to_string());
                } else {
                    app.status_message = Some("ディスク上の元ファイルが読み込めません".to_string());
                }
            } else {
                app.status_message = Some("ファイル名のないバッファはdiffできません".to_string());
            }
            true
        }
        _ if trimmed.starts_with("diff ") => {
            let target_str = trimmed.strip_prefix("diff ").unwrap_or("").trim();
            let target_path = std::path::Path::new(target_str);
            if let Ok(other_content) = std::fs::read_to_string(target_path) {
                let cur = app.buffer.to_string();
                let cur_name = app
                    .file_path
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "current".to_string());
                let diff_text = vivivi_modes::create_unified_diff(
                    &other_content,
                    &cur,
                    &format!("a/{}", target_path.display()),
                    &format!("b/{cur_name}"),
                );
                app.preview_lines = diff_text.lines().map(|s| s.to_string()).collect();
                app.preview_is_print = false;
                app.show_preview = true;
                app.preview_scroll = 0;
                app.status_message = Some(format!(
                    "'{}' との差分を表示中 (Escで閉じる)",
                    target_path.display()
                ));
            } else {
                app.status_message = Some(format!("指定ファイルが読み込めません: {target_str}"));
            }
            true
        }

        // --- 差分ログ世代一覧 (:difflog) ---
        "difflog" => {
            if let Some(ref path) = app.file_path {
                let log_res = vivivi_modes::DiffLog::load_from_file(path);
                if let Ok(difflog) = log_res {
                    let mut lines = vec![
                        format!("# 差分ログ世代履歴 (全 {} 世代)", difflog.entries.len()),
                        "".to_string(),
                    ];
                    for e in &difflog.entries {
                        lines.push(format!(
                            "* [世代 #{}] {} - {}",
                            e.generation, e.timestamp, e.comment
                        ));
                    }
                    app.preview_lines = lines;
                    app.preview_is_print = false;
                    app.show_preview = true;
                    app.preview_scroll = 0;
                    app.status_message = Some(format!(
                        "差分ログ: {} 世代 (Escで閉じる)",
                        difflog.entries.len()
                    ));
                } else {
                    app.status_message = Some("差分ログ (.difflog) が存在しません".to_string());
                }
            } else {
                app.status_message =
                    Some("ファイル名のないバッファはdifflogがありません".to_string());
            }
            true
        }

        // --- プロジェクト内Grep検索 (:grep <pattern> [path], :cnext, :cn, :cprev, :cp) ---
        _ if trimmed.starts_with("grep ") => {
            let args = trimmed.strip_prefix("grep ").unwrap_or("").trim();
            let parts: Vec<&str> = args.split_whitespace().collect();
            if parts.is_empty() {
                app.status_message = Some("使用法: :grep <pattern> [path]".to_string());
            } else {
                let pat = parts[0];
                let search_dir = parts.get(1).copied().unwrap_or(".");
                match vivivi_modes::execute_grep(search_dir, pat, false, &[]) {
                    Ok(session) => {
                        let count = session.matches.len();
                        if count == 0 {
                            app.status_message = Some(format!(
                                "Grep: 一致は見つかりませんでした (pattern: '{pat}')"
                            ));
                        } else {
                            if let Some(first) = session.current_match()
                                && let Some(ref cur_path) = app.file_path
                                && first.file_path == *cur_path
                            {
                                app.cursor.pos.line = first.lineno.saturating_sub(1);
                                app.cursor.pos.col = first.col.saturating_sub(1);
                                app.clamp_cursor();
                            }
                            let mut lines = vec![
                                format!("# Grep 検索結果: '{pat}' (全 {count} 件)"),
                                "".to_string(),
                            ];
                            for (idx, m) in session.matches.iter().enumerate() {
                                lines.push(format!(
                                    "{:>3}: {}:{} | {}",
                                    idx + 1,
                                    m.file_path.display(),
                                    m.lineno,
                                    m.line_text.trim()
                                ));
                            }
                            app.preview_lines = lines;
                            app.preview_is_print = false;
                            app.show_preview = true;
                            app.preview_scroll = 0;
                            app.status_message = Some(format!(
                                "Grep完了: {count} 件の一致 (pattern: '{pat}', :cnext/:cprev で巡回)"
                            ));
                        }
                        app.vi.grep_session = Some(session);
                    }
                    Err(e) => {
                        app.status_message = Some(format!("Grepエラー: {e}"));
                    }
                }
            }
            true
        }
        "cnext" | "cn" => {
            let info = if let Some(session) = &mut app.vi.grep_session {
                session
                    .next()
                    .cloned()
                    .map(|m| (m, session.current_idx + 1, session.matches.len()))
            } else {
                None
            };
            if let Some((m, cur_idx, total)) = info {
                let need_open = app
                    .file_path
                    .as_ref()
                    .map(|p| *p != m.file_path)
                    .unwrap_or(true);
                if need_open {
                    if app.buffer.is_modified() {
                        app.status_message = Some(
                            "E37: 前回の変更が保存されていません (:w で保存するか :tabnew で開いてください)"
                                .to_string(),
                        );
                        return true;
                    }
                    let _ = app.open_file(m.file_path.clone());
                }
                app.show_preview = false;
                app.cursor.pos.line = m.lineno.saturating_sub(1);
                app.cursor.pos.col = m.col.saturating_sub(1);
                app.clamp_cursor();
                app.scroll.0 = app.cursor.pos.line.saturating_sub(5);
                if let Some(win) = app.windows.get_mut(app.active_window) {
                    win.cursor = app.cursor.clone();
                    win.scroll = app.scroll;
                }
                app.status_message = Some(format!(
                    "[{cur_idx}/{total}] {}:{} | {}",
                    m.file_path.display(),
                    m.lineno,
                    m.line_text.trim()
                ));
            } else {
                app.status_message =
                    Some("有効な Grep 結果がありません (:grep で検索してください)".to_string());
            }
            true
        }
        "cprev" | "cp" => {
            let info = if let Some(session) = &mut app.vi.grep_session {
                session
                    .prev()
                    .cloned()
                    .map(|m| (m, session.current_idx + 1, session.matches.len()))
            } else {
                None
            };
            if let Some((m, cur_idx, total)) = info {
                let need_open = app
                    .file_path
                    .as_ref()
                    .map(|p| *p != m.file_path)
                    .unwrap_or(true);
                if need_open {
                    if app.buffer.is_modified() {
                        app.status_message = Some(
                            "E37: 前回の変更が保存されていません (:w で保存するか :tabnew で開いてください)"
                                .to_string(),
                        );
                        return true;
                    }
                    let _ = app.open_file(m.file_path.clone());
                }
                app.show_preview = false;
                app.cursor.pos.line = m.lineno.saturating_sub(1);
                app.cursor.pos.col = m.col.saturating_sub(1);
                app.clamp_cursor();
                app.scroll.0 = app.cursor.pos.line.saturating_sub(5);
                if let Some(win) = app.windows.get_mut(app.active_window) {
                    win.cursor = app.cursor.clone();
                    win.scroll = app.scroll;
                }
                app.status_message = Some(format!(
                    "[{cur_idx}/{total}] {}:{} | {}",
                    m.file_path.display(),
                    m.lineno,
                    m.line_text.trim()
                ));
            } else {
                app.status_message =
                    Some("有効な Grep 結果がありません (:grep で検索してください)".to_string());
            }
            true
        }

        _ => false,
    }
}
