//! ViEngine コマンド実行・ディスパッチ処理。
//!
//! 各種 Vi コマンドのディスパッチ、数値/真偽値トグル、タグジャンプ、
//! 上行からの文字複製等の実行ロジックを統括します。

use crate::command::{FoldAction, Operator, ViCommand, WordSearchKind};
use crate::mode::ViMode;
use vivivi_core::{TextBuffer, TextCursor};

use super::{RepeatableChange, ViEngine, ViExecutionResult};

impl ViEngine {
    /// パースされた [`ViCommand`] をバッファとカーソルに適用して実行します。
    ///
    /// 移動、編集、Undo/Redo、exコマンドなどを実行し、画面更新要否や終了要求を含む [`ViExecutionResult`] を返します。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_core::{TextBuffer, TextCursor};
    /// use vivivi_vi::{Motion, ViCommand, ViEngine};
    ///
    /// let mut engine = ViEngine::new();
    /// let mut buffer = TextBuffer::from_text("abcdef");
    /// let mut cursor = TextCursor::new(0, 0);
    ///
    /// let res = engine.execute(&ViCommand::Move(Motion::Right(3)), &mut buffer, &mut cursor);
    /// assert_eq!(cursor.pos.col, 3);
    /// assert!(res.need_redraw);
    /// ```
    pub fn execute(
        &mut self,
        cmd: &ViCommand,
        buffer: &mut TextBuffer,
        cursor: &mut TextCursor,
    ) -> ViExecutionResult {
        let mut result = ViExecutionResult::default();

        match cmd {
            ViCommand::EnterMode(mode) => {
                self.exec_enter_mode(*mode, buffer, cursor);
                result.need_redraw = true;
            }
            ViCommand::Move(motion) => {
                self.execute_motion(motion, buffer, cursor);
                result.need_redraw = true;
            }
            ViCommand::InsertBefore
            | ViCommand::InsertAfter
            | ViCommand::InsertLineStart
            | ViCommand::InsertLineEnd
            | ViCommand::OpenLineBelow
            | ViCommand::OpenLineAbove
            | ViCommand::SubstituteChar(_) => {
                self.exec_insert_entry(cmd, buffer, cursor);
                result.need_redraw = true;
            }
            ViCommand::ReplaceChar { ch, count } => {
                self.exec_replace_char(cmd, *ch, *count, buffer, cursor);
                result.need_redraw = true;
            }
            ViCommand::JoinLines { count } => {
                self.exec_join_lines(cmd, *count, buffer, cursor);
                result.need_redraw = true;
            }
            ViCommand::SwapCase => {
                self.exec_swap_case(cmd, buffer, cursor);
                result.need_redraw = true;
            }
            ViCommand::DeleteChar(count) => {
                self.exec_delete_char(cmd, *count, buffer, cursor);
                result.need_redraw = true;
            }
            ViCommand::DeletePrevChar(count) => {
                self.exec_delete_prev_char(cmd, *count, buffer, cursor);
                result.need_redraw = true;
            }
            ViCommand::DeleteToEol(reg) => {
                self.exec_delete_to_eol(cmd, *reg, buffer, cursor);
                result.need_redraw = true;
            }
            ViCommand::ChangeToEol(reg) => {
                self.current_insert_cmd = Some(cmd.clone());
                self.current_insert_chars.clear();
                self.execute(&ViCommand::DeleteToEol(*reg), buffer, cursor);
                self.mode = ViMode::Insert;
                result.need_redraw = true;
            }
            ViCommand::OperateLine {
                op,
                count,
                register,
            } => {
                if op == &Operator::Change {
                    self.current_insert_cmd = Some(cmd.clone());
                    self.current_insert_chars.clear();
                } else if op != &Operator::Yank {
                    self.last_change = Some(RepeatableChange::Command(cmd.clone()));
                }
                self.execute_operate_line(*op, *count, *register, buffer, cursor);
                result.need_redraw = true;
            }
            ViCommand::Operate {
                op,
                motion,
                register,
            } => {
                if op == &Operator::Change {
                    self.current_insert_cmd = Some(cmd.clone());
                    self.current_insert_chars.clear();
                } else if op != &Operator::Yank {
                    self.last_change = Some(RepeatableChange::Command(cmd.clone()));
                }
                self.execute_operate(*op, motion, *register, buffer, cursor);
                result.need_redraw = true;
            }
            ViCommand::PasteAfter { count, register } => {
                self.last_change = Some(RepeatableChange::Command(cmd.clone()));
                self.execute_paste(true, *count, *register, buffer, cursor);
                result.need_redraw = true;
            }
            ViCommand::PasteBefore { count, register } => {
                self.last_change = Some(RepeatableChange::Command(cmd.clone()));
                self.execute_paste(false, *count, *register, buffer, cursor);
                result.need_redraw = true;
            }
            ViCommand::Undo => {
                buffer.undo();
                self.clamp_cursor(buffer, cursor);
                result.need_redraw = true;
            }
            ViCommand::Redo => {
                buffer.redo();
                self.clamp_cursor(buffer, cursor);
                result.need_redraw = true;
            }
            ViCommand::SearchForward(pat) => {
                self.last_search_pattern = Some(pat.clone());
                self.last_search_forward = true;
                self.search_pattern(pat, true, buffer, cursor, &mut result);
            }
            ViCommand::SearchBackward(pat) => {
                self.last_search_pattern = Some(pat.clone());
                self.last_search_forward = false;
                self.search_pattern(pat, false, buffer, cursor, &mut result);
            }
            ViCommand::SearchNext => {
                if let Some(ref pat) = self.last_search_pattern.clone() {
                    self.search_pattern(pat, self.last_search_forward, buffer, cursor, &mut result);
                }
            }
            ViCommand::SearchPrev => {
                if let Some(ref pat) = self.last_search_pattern.clone() {
                    self.search_pattern(
                        pat,
                        !self.last_search_forward,
                        buffer,
                        cursor,
                        &mut result,
                    );
                }
            }
            ViCommand::SearchWordUnderCursor { forward, kind } => {
                self.exec_search_word_under_cursor(*forward, *kind, buffer, cursor, &mut result);
            }
            ViCommand::Increment { delta } => {
                self.execute_increment(*delta, buffer, cursor, &mut result);
            }
            ViCommand::ToggleBoolean => {
                self.execute_toggle_boolean(buffer, cursor, &mut result);
            }
            ViCommand::JumpToLastEdit { line_only } => {
                if let Some(pos) = self.last_edit_pos {
                    cursor.pos.line = pos.line.min(buffer.line_count().saturating_sub(1));
                    if *line_only {
                        cursor.pos.col = self.find_first_non_blank(buffer, cursor.pos.line);
                    } else {
                        cursor.pos.col = pos.col;
                        self.clamp_cursor(buffer, cursor);
                    }
                    result.need_redraw = true;
                } else {
                    result.message = Some("直前の編集位置が記録されていません".to_string());
                }
            }
            ViCommand::CopyFromAboveLine { target } => {
                self.execute_copy_from_above(*target, buffer, cursor, &mut result);
            }
            ViCommand::SetMark(mark) => {
                self.marks
                    .insert(*mark, (self.current_file_path.clone(), cursor.pos));
                result.message = Some(format!("マーク '{mark}' を設定しました"));
            }
            ViCommand::JumpMark { mark, line_only } => {
                if let Some((_file, pos)) = self.marks.get(mark).cloned() {
                    cursor.pos.line = pos.line.min(buffer.line_count().saturating_sub(1));
                    if *line_only {
                        cursor.pos.col = self.find_first_non_blank(buffer, cursor.pos.line);
                    } else {
                        cursor.pos.col = pos.col;
                        self.clamp_cursor(buffer, cursor);
                    }
                    result.need_redraw = true;
                } else {
                    result.message = Some(format!("マーク '{mark}' は設定されていません"));
                }
            }
            ViCommand::ListMarks => {
                result.message = Some(self.exec_list_marks());
            }
            ViCommand::TagJump(target_opt) => {
                let tag = target_opt
                    .clone()
                    .or_else(|| self.word_under_cursor(buffer, cursor));
                if let Some(tag_name) = tag {
                    self.execute_tag_jump(&tag_name, buffer, cursor, &mut result);
                } else {
                    result.message = Some("カーソル位置にタグがありません".to_string());
                }
            }
            ViCommand::TagPop => {
                if let Some((_file, pos, tag)) = self.tag_stack.pop() {
                    cursor.pos = pos;
                    self.clamp_cursor(buffer, cursor);
                    result.need_redraw = true;
                    result.message = Some(format!("タグ '{tag}' のジャンプ元へ復帰しました"));
                } else {
                    result.message = Some("タグスタックが空です".to_string());
                }
            }
            ViCommand::ListTags => {
                result.message = Some(if self.tag_stack.is_empty() {
                    "タグスタックは空です".to_string()
                } else {
                    self.tag_stack
                        .iter()
                        .enumerate()
                        .map(|(i, (_f, pos, tag))| format!("{}: {tag} ({}行)", i + 1, pos.line + 1))
                        .collect::<Vec<_>>()
                        .join("; ")
                });
            }
            ViCommand::ExCommand(cmd_str) => {
                self.execute_ex(cmd_str, buffer, cursor, &mut result);
            }
            ViCommand::VisualOperate { op, register } => {
                self.execute_visual_operate(*op, *register, buffer, cursor);
                result.need_redraw = true;
            }
            ViCommand::VisualSwapCase => {
                self.execute_visual_swap_case(buffer, cursor);
                result.need_redraw = true;
            }
            ViCommand::VisualBlockInsert { at_end } => {
                self.execute_visual_block_insert(*at_end, buffer, cursor);
                result.need_redraw = true;
            }
            ViCommand::VisualReplaceChar(c) => {
                self.execute_visual_replace_char(*c, buffer, cursor);
                result.need_redraw = true;
            }
            ViCommand::RecordMacro(reg) => {
                self.recording_register = Some(*reg);
                self.recorded_macro_keys.clear();
                result.message = Some(format!("recording @{reg}"));
                result.need_redraw = true;
            }
            ViCommand::StopRecordMacro => {
                if let Some(reg) = self.recording_register.take() {
                    self.macro_storage
                        .insert(reg, self.recorded_macro_keys.clone());
                    result.message = Some(format!("recorded @{reg}"));
                    result.need_redraw = true;
                }
            }
            ViCommand::ExecuteMacro(target_reg) => {
                if self.exec_macro(*target_reg, buffer, cursor) {
                    result.need_redraw = true;
                }
            }
            ViCommand::Fold(action) => {
                self.exec_fold(*action, buffer, cursor, &mut result);
            }
            ViCommand::ScrollAdjust(target) => {
                result.scroll_adjust = Some(*target);
                result.need_redraw = true;
            }
            ViCommand::RepeatLastChange => {
                if self.exec_repeat_last_change(buffer, cursor) {
                    result.need_redraw = true;
                }
            }
        }

        result
    }

    /// カーソル位置の単語検索（`*`, `#`, `g*`, `g#`, `g<`, `g=`）を実行します。
    fn exec_search_word_under_cursor(
        &mut self,
        forward: bool,
        kind: WordSearchKind,
        buffer: &mut TextBuffer,
        cursor: &mut TextCursor,
        result: &mut ViExecutionResult,
    ) {
        if let Some(word) = self.word_under_cursor(buffer, cursor) {
            let escaped = regex::escape(&word);
            let pat = match kind {
                WordSearchKind::ExactWord => format!(r"\b{escaped}\b"),
                WordSearchKind::Partial => escaped,
                WordSearchKind::Prefix => format!(r"\b{escaped}"),
                WordSearchKind::Suffix => format!(r"{escaped}\b"),
            };
            self.last_search_pattern = Some(pat.clone());
            self.last_search_forward = forward;
            self.search_pattern(&pat, forward, buffer, cursor, result);
        }
    }

    /// 登録されているマーク一覧の整形文字列を返します。
    fn exec_list_marks(&self) -> String {
        if self.marks.is_empty() {
            return "登録されているマークはありません".to_string();
        }
        let mut sorted: Vec<_> = self.marks.iter().collect();
        sorted.sort_by_key(|&(k, _)| *k);
        sorted
            .iter()
            .map(|(k, (file, pos))| {
                let f = if file.is_empty() { "<current>" } else { file };
                format!("'{k}': {}行{}列 ({f})", pos.line + 1, pos.col + 1)
            })
            .collect::<Vec<_>>()
            .join("; ")
    }

    /// 指定レジスタのマクロを実行します。再描画が必要な場合は `true` を返します。
    fn exec_macro(
        &mut self,
        target_reg: char,
        buffer: &mut TextBuffer,
        cursor: &mut TextCursor,
    ) -> bool {
        let reg = if target_reg == '@' {
            match self.last_macro_reg {
                Some(last) => last,
                None => return false,
            }
        } else {
            target_reg
        };
        self.last_macro_reg = Some(reg);

        if let Some(keys) = self.macro_storage.get(&reg).cloned() {
            for ch in keys {
                if let Some(cmd) = self.feed_char(ch) {
                    self.execute(&cmd, buffer, cursor);
                } else if self.mode == ViMode::Insert {
                    let pos = buffer.cursor_to_position(cursor.pos);
                    buffer.insert_char(pos, ch);
                    cursor.pos.col += 1;
                }
            }
            true
        } else {
            false
        }
    }

    /// コード折り畳み操作（`zc`, `zo`, `za`, `zM`, `zR`, `z<N>`）を実行します。
    fn exec_fold(
        &mut self,
        action: FoldAction,
        buffer: &TextBuffer,
        cursor: &TextCursor,
        result: &mut ViExecutionResult,
    ) {
        result.need_redraw = true;
        if self.fold_manager.folds.is_empty() {
            self.fold_manager
                .compute_indent_folds(&buffer.to_string(), 4);
        }
        let line_1based = cursor.pos.line + 1;
        result.message = Some(match action {
            FoldAction::Close => {
                if self.fold_manager.close_fold(line_1based) {
                    "折り畳みを閉じました (zc)".to_string()
                } else {
                    "この行に閉じられる折り畳みはありません (zc)".to_string()
                }
            }
            FoldAction::Open => {
                if self.fold_manager.open_fold(line_1based) {
                    "折り畳みを開きました (zo)".to_string()
                } else {
                    "この行に開く折り畳みはありません (zo)".to_string()
                }
            }
            FoldAction::Toggle => {
                if self.fold_manager.toggle_fold(line_1based) {
                    "折り畳みをトグルしました (za)".to_string()
                } else {
                    "この行に折り畳みはありません (za)".to_string()
                }
            }
            FoldAction::CloseAll => {
                self.fold_manager.close_all();
                "すべての折り畳みを閉じました (zM)".to_string()
            }
            FoldAction::OpenAll => {
                self.fold_manager.open_all();
                "すべての折り畳みを開きました (zR)".to_string()
            }
            FoldAction::CloseLevel(lvl) => {
                self.fold_manager.close_to_level(lvl);
                format!("レベル {lvl} 以上の折り畳みを閉じました")
            }
        });
    }

    /// カーソルを現在の行の有効範囲内にクランプします。
    pub(crate) fn clamp_cursor(&self, buffer: &TextBuffer, cursor: &mut TextCursor) {
        if cursor.pos.line >= buffer.line_count() {
            cursor.pos.line = buffer.line_count().saturating_sub(1);
        }
        let line_len = buffer
            .line_text(cursor.pos.line)
            .map(|s| s.chars().count())
            .unwrap_or(0);
        let max_col = if self.mode == ViMode::Insert {
            line_len
        } else {
            line_len.saturating_sub(1)
        };
        cursor.pos.col = cursor.pos.col.min(max_col);
    }

    /// 行内の最初の非空白文字の列番号を返します。
    pub(crate) fn find_first_non_blank(&self, buffer: &TextBuffer, line: usize) -> usize {
        buffer
            .line_text(line)
            .and_then(|text| text.chars().position(|c| !c.is_whitespace()))
            .unwrap_or(0)
    }
}
