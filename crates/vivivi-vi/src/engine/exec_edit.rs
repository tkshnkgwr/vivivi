//! ViEngine のモード遷移・挿入・単一/行編集・削除・ドットリピート実行ヘルパーモジュール。

use crate::command::ViCommand;
use crate::engine::RepeatableChange;
use crate::mode::ViMode;
use crate::register::RegisterContent;
use vivivi_core::{TextBuffer, TextCursor};

use super::ViEngine;

impl ViEngine {
    /// モード遷移（Normal / Visual 系 / Insert 等）とドットリピート・矩形一括挿入確定を処理します。
    pub(super) fn exec_enter_mode(
        &mut self,
        mode: ViMode,
        buffer: &mut TextBuffer,
        cursor: &mut TextCursor,
    ) {
        let prev_mode = self.mode;
        self.mode = mode;
        buffer.prohibit_merge_undo();

        if matches!(
            mode,
            ViMode::Visual | ViMode::VisualLine | ViMode::VisualBlock
        ) {
            cursor.anchor = Some(cursor.pos);
        } else if mode == ViMode::Normal {
            cursor.clear_selection();

            // 挿入モードを抜けた際にドットリピート用変更操作として確定
            if prev_mode == ViMode::Insert
                && let Some(insert_cmd) = self.current_insert_cmd.take()
            {
                let text: String = self.current_insert_chars.drain(..).collect();
                self.last_change = Some(RepeatableChange::Insert {
                    cmd: insert_cmd,
                    text,
                });
            }

            // 矩形一括挿入セッションが完了した場合
            // ※ `feed_char('\x1b')` で先に `self.mode = ViMode::Normal` へ遷移しているため、
            //    `prev_mode` ではなくセッション有無で直接判定する
            if self.block_insert_session.is_some() {
                self.finish_block_insert(buffer);
            }
        }
    }

    /// 挿入モード開始系コマンド（`i`, `a`, `I`, `A`, `o`, `O`, `s`）を実行します。
    pub(super) fn exec_insert_entry(
        &mut self,
        cmd: &ViCommand,
        buffer: &mut TextBuffer,
        cursor: &mut TextCursor,
    ) {
        self.current_insert_cmd = Some(cmd.clone());
        self.current_insert_chars.clear();
        self.mode = ViMode::Insert;

        match cmd {
            ViCommand::InsertBefore => {
                buffer.prohibit_merge_undo();
            }
            ViCommand::InsertAfter => {
                buffer.prohibit_merge_undo();
                let line_len = buffer
                    .line_text(cursor.pos.line)
                    .map(|s| s.chars().count())
                    .unwrap_or(0);
                if cursor.pos.col < line_len {
                    cursor.pos.col += 1;
                }
            }
            ViCommand::InsertLineStart => {
                buffer.prohibit_merge_undo();
                cursor.pos.col = self.find_first_non_blank(buffer, cursor.pos.line);
            }
            ViCommand::InsertLineEnd => {
                buffer.prohibit_merge_undo();
                let line_len = buffer
                    .line_text(cursor.pos.line)
                    .map(|s| s.chars().count())
                    .unwrap_or(0);
                cursor.pos.col = line_len;
            }
            ViCommand::OpenLineBelow => {
                buffer.open_undo_block();
                if cursor.pos.line + 1 >= buffer.line_count() {
                    let end_pos = buffer.len();
                    buffer.insert_text(end_pos, "\n");
                } else {
                    let next_line_start = buffer.line_start_position(cursor.pos.line + 1);
                    buffer.insert_text(next_line_start, "\n");
                }
                buffer.close_undo_block();
                cursor.pos.line += 1;
                cursor.pos.col = 0;
            }
            ViCommand::OpenLineAbove => {
                buffer.open_undo_block();
                let line_start_pos = buffer.line_start_position(cursor.pos.line);
                buffer.insert_text(line_start_pos, "\n");
                buffer.close_undo_block();
                cursor.pos.col = 0;
            }
            ViCommand::SubstituteChar(count) => {
                buffer.open_undo_block();
                let line_len = buffer
                    .line_text(cursor.pos.line)
                    .map(|s| s.chars().count())
                    .unwrap_or(0);
                if line_len > 0 && cursor.pos.col < line_len {
                    let del_count = (*count).min(line_len - cursor.pos.col);
                    let pos = buffer.cursor_to_position(cursor.pos);
                    buffer.delete_text(pos, del_count, false);
                }
                buffer.close_undo_block();
            }
            _ => {}
        }
    }

    /// 単一／カウント付き文字置換コマンド（`r`）を実行します。
    pub(super) fn exec_replace_char(
        &mut self,
        cmd: &ViCommand,
        ch: char,
        count: usize,
        buffer: &mut TextBuffer,
        cursor: &mut TextCursor,
    ) {
        self.last_change = Some(RepeatableChange::Command(cmd.clone()));
        buffer.open_undo_block();
        let line_len = buffer
            .line_text(cursor.pos.line)
            .map(|s| s.chars().count())
            .unwrap_or(0);
        if line_len > 0 && cursor.pos.col < line_len {
            let start_col = cursor.pos.col;
            let replace_count = count.min(line_len - start_col);
            let pos = buffer.cursor_to_position(cursor.pos);
            buffer.delete_text(pos, replace_count, false);
            let replace_str: String = std::iter::repeat_n(ch, replace_count).collect();
            buffer.insert_text(pos, &replace_str);
            // カーソルは置換した最後の文字へ
            cursor.pos.col = start_col + replace_count.saturating_sub(1);
        }
        buffer.close_undo_block();
    }

    /// 行結合コマンド（`J`）を実行します。
    pub(super) fn exec_join_lines(
        &mut self,
        cmd: &ViCommand,
        count: usize,
        buffer: &mut TextBuffer,
        cursor: &mut TextCursor,
    ) {
        self.last_change = Some(RepeatableChange::Command(cmd.clone()));
        let times = count.max(1);
        buffer.open_undo_block();
        for _ in 0..times {
            if cursor.pos.line + 1 < buffer.line_count() {
                let cur_line_len = buffer
                    .line_text(cursor.pos.line)
                    .map(|s| s.chars().count())
                    .unwrap_or(0);
                let next_line_start = buffer.line_start_position(cursor.pos.line + 1);
                let next_line_text = buffer.line_text(cursor.pos.line + 1).unwrap_or_default();
                let indent_len = next_line_text
                    .chars()
                    .take_while(|c| c.is_whitespace())
                    .count();

                // カレント行末の改行（1文字）＋次行のインデント文字を削除し、半角スペース1文字に置換
                let del_start = next_line_start.saturating_sub(1);
                let del_len = 1 + indent_len;
                buffer.delete_text(del_start, del_len, false);
                buffer.insert_text(del_start, " ");

                cursor.pos.col = cur_line_len;
            }
        }
        buffer.close_undo_block();
    }

    /// カーソル位置文字の大小文字反転コマンド（`~`）を実行します。
    pub(super) fn exec_swap_case(
        &mut self,
        cmd: &ViCommand,
        buffer: &mut TextBuffer,
        cursor: &mut TextCursor,
    ) {
        self.last_change = Some(RepeatableChange::Command(cmd.clone()));
        let pos = buffer.cursor_to_position(cursor.pos);
        if let Some(ch) = buffer.char_at(pos)
            && ch != '\n'
        {
            let swapped = if ch.is_uppercase() {
                ch.to_lowercase().next().unwrap_or(ch)
            } else {
                ch.to_uppercase().next().unwrap_or(ch)
            };
            buffer.open_undo_block();
            buffer.delete_text(pos, 1, false);
            buffer.insert_char(pos, swapped);
            buffer.close_undo_block();

            let line_len = buffer
                .line_text(cursor.pos.line)
                .map(|s| s.chars().count())
                .unwrap_or(0);
            if cursor.pos.col + 1 < line_len {
                cursor.pos.col += 1;
            }
        }
    }

    /// カーソル位置の文字削除コマンド（`x`）を実行します。
    pub(super) fn exec_delete_char(
        &mut self,
        cmd: &ViCommand,
        count: usize,
        buffer: &mut TextBuffer,
        cursor: &mut TextCursor,
    ) {
        self.last_change = Some(RepeatableChange::Command(cmd.clone()));
        let line_len = buffer
            .line_text(cursor.pos.line)
            .map(|s| s.chars().count())
            .unwrap_or(0);
        let rem = line_len.saturating_sub(cursor.pos.col);
        let del_len = count.min(rem);
        if del_len > 0 {
            buffer.open_undo_block();
            let pos = buffer.cursor_to_position(cursor.pos);
            let deleted = buffer.delete_text(pos, del_len, false);
            buffer.close_undo_block();
            if !deleted.is_empty() {
                self.registers
                    .set(None, RegisterContent::CharacterWise(deleted));
            }
            self.last_edit_pos = Some(cursor.pos);
        }
        self.clamp_cursor(buffer, cursor);
    }

    /// カーソル直前の文字削除コマンド（`X`）を実行します。
    pub(super) fn exec_delete_prev_char(
        &mut self,
        cmd: &ViCommand,
        count: usize,
        buffer: &mut TextBuffer,
        cursor: &mut TextCursor,
    ) {
        self.last_change = Some(RepeatableChange::Command(cmd.clone()));
        let pos = buffer.cursor_to_position(cursor.pos);
        let delete_len = count.min(cursor.pos.col);
        if delete_len > 0 {
            buffer.open_undo_block();
            let start_pos = pos.saturating_sub(delete_len);
            let deleted = buffer.delete_text(start_pos, delete_len, true);
            buffer.close_undo_block();
            cursor.pos.col = cursor.pos.col.saturating_sub(delete_len);
            if !deleted.is_empty() {
                self.registers
                    .set(None, RegisterContent::CharacterWise(deleted));
            }
        }
    }

    /// 行末までの削除コマンド（`D`）を実行します。
    pub(super) fn exec_delete_to_eol(
        &mut self,
        cmd: &ViCommand,
        reg: Option<char>,
        buffer: &mut TextBuffer,
        cursor: &mut TextCursor,
    ) {
        self.last_change = Some(RepeatableChange::Command(cmd.clone()));
        let pos = buffer.cursor_to_position(cursor.pos);
        let next_line_start = buffer.line_start_position(cursor.pos.line + 1);
        let end_pos = if cursor.pos.line + 1 < buffer.line_count() {
            next_line_start.saturating_sub(1)
        } else {
            buffer.len()
        };
        if end_pos > pos {
            buffer.open_undo_block();
            let deleted = buffer.delete_text(pos, end_pos - pos, false);
            buffer.close_undo_block();
            self.registers
                .set(reg, RegisterContent::CharacterWise(deleted));
        }
        self.clamp_cursor(buffer, cursor);
    }

    /// 直前の変更操作をドットリピート（`.`）として再実行します。
    /// 実行対象が存在して再描画が必要な場合は `true` を返します。
    pub(super) fn exec_repeat_last_change(
        &mut self,
        buffer: &mut TextBuffer,
        cursor: &mut TextCursor,
    ) -> bool {
        let Some(change) = self.last_change.clone() else {
            return false;
        };
        match change {
            RepeatableChange::Command(c) => {
                self.execute(&c, buffer, cursor);
            }
            RepeatableChange::Insert { cmd, text } => {
                self.execute(&cmd, buffer, cursor);
                if !text.is_empty() {
                    buffer.open_undo_block();
                    let cur = cursor.pos;
                    let pos = buffer.cursor_to_position(cur);
                    buffer.insert_text(pos, &text);
                    let char_cnt = text.chars().count();
                    cursor.pos = buffer.position_to_cursor(pos + char_cnt.saturating_sub(1));
                    buffer.close_undo_block();
                }
                self.current_insert_cmd = None;
                self.current_insert_chars.clear();
                self.mode = ViMode::Normal;
            }
        }
        true
    }
}
