//! Vi キー入力パーサーのコマンドライン入力・多打鍵待機状態ハンドラモジュール。

use crate::command::{
    FoldAction, Motion, Operator, ScrollTarget, TextObject, TextObjectKind, TextObjectModifier,
    ViCommand, WordSearchKind,
};
use crate::mode::ViMode;

use super::{CommandParser, ParserState};

impl CommandParser {
    /// コマンドラインまたは検索入力中（`:`, `/`, `?`）の 1 文字入力を処理します。
    pub(super) fn feed_command_line_char(&mut self, ch: char) -> Option<ViCommand> {
        let ParserState::CommandLine {
            prefix,
            ref mut buffer,
        } = self.state
        else {
            return None;
        };

        match ch {
            '\n' | '\r' => {
                let cmd_str = std::mem::take(buffer);
                let pref = prefix;
                if !cmd_str.is_empty() {
                    self.push_history(pref, &cmd_str);
                }
                self.reset();
                match pref {
                    ':' => Some(ViCommand::ExCommand(cmd_str)),
                    '/' => Some(ViCommand::SearchForward(cmd_str)),
                    '?' => Some(ViCommand::SearchBackward(cmd_str)),
                    _ => None,
                }
            }
            '\x1b' => {
                // Escape でキャンセル
                self.reset();
                Some(ViCommand::EnterMode(ViMode::Normal))
            }
            '\x08' | '\x7f' => {
                // BackSpace で1文字削除
                if buffer.is_empty() {
                    self.reset();
                    Some(ViCommand::EnterMode(ViMode::Normal))
                } else {
                    buffer.pop();
                    let updated = buffer.clone();
                    self.history_index = None;
                    self.history_draft = updated;
                    None
                }
            }
            _ => {
                buffer.push(ch);
                let updated = buffer.clone();
                self.history_index = None;
                self.history_draft = updated;
                None
            }
        }
    }

    /// 多打鍵待機状態（レジスタ・モーション・テキストオブジェクト・`g`/`z`/`#` 等）の 1 文字を処理します。
    pub(super) fn feed_waiting_state(&mut self, ch: char) -> Option<ViCommand> {
        match &self.state {
            ParserState::WaitingForRegister => {
                self.selected_register = Some(ch);
                self.state = ParserState::Idle;
                None
            }
            ParserState::WaitingForFindChar {
                op,
                is_forward,
                is_till,
                count,
                register,
            } => {
                let (op, is_forward, is_till, count, register) =
                    (*op, *is_forward, *is_till, *count, *register);
                self.reset();

                let motion = if is_forward {
                    Motion::FindCharForward {
                        target: ch,
                        till: is_till,
                        count,
                    }
                } else {
                    Motion::FindCharBackward {
                        target: ch,
                        till: is_till,
                        count,
                    }
                };

                if let Some(op) = op {
                    Some(ViCommand::Operate {
                        op,
                        motion,
                        register,
                    })
                } else {
                    Some(ViCommand::Move(motion))
                }
            }
            ParserState::WaitingForG { count, has_count } => {
                let (count, has_count) = (*count, *has_count);
                self.feed_waiting_g(ch, count, has_count)
            }
            ParserState::WaitingForHash { count } => {
                let count = *count;
                self.state = ParserState::Idle;
                match ch {
                    '+' | '#' => Some(ViCommand::Increment {
                        delta: count as i64,
                    }),
                    '-' => Some(ViCommand::Increment {
                        delta: -(count as i64),
                    }),
                    '!' => Some(ViCommand::ToggleBoolean),
                    _ => Some(ViCommand::SearchWordUnderCursor {
                        forward: false,
                        kind: WordSearchKind::ExactWord,
                    }),
                }
            }
            ParserState::WaitingForEqual => {
                self.state = ParserState::Idle;
                match ch {
                    '\n' | '\r' => Some(ViCommand::CopyFromAboveLine { target: None }),
                    _ => Some(ViCommand::CopyFromAboveLine { target: Some(ch) }),
                }
            }
            ParserState::WaitingForMarkSet => {
                self.state = ParserState::Idle;
                ch.is_ascii_alphabetic().then_some(ViCommand::SetMark(ch))
            }
            ParserState::WaitingForMarkJump { line_only } => {
                let line_only = *line_only;
                self.state = ParserState::Idle;
                if ch == '@' || ch == '.' {
                    Some(ViCommand::JumpToLastEdit { line_only })
                } else if ch.is_ascii_alphabetic() {
                    Some(ViCommand::JumpMark {
                        mark: ch,
                        line_only,
                    })
                } else {
                    None
                }
            }
            ParserState::WaitingForMacroRecord => {
                self.state = ParserState::Idle;
                if ch.is_ascii_alphanumeric() {
                    self.is_recording = true;
                    Some(ViCommand::RecordMacro(ch))
                } else {
                    None
                }
            }
            ParserState::WaitingForMacroExecute => {
                self.state = ParserState::Idle;
                (ch.is_ascii_alphanumeric() || ch == '@').then_some(ViCommand::ExecuteMacro(ch))
            }
            ParserState::WaitingForZ => self.feed_waiting_z(ch),
            ParserState::WaitingForBracket { forward } => {
                let is_forward = *forward;
                self.state = ParserState::Idle;
                if ch == 'c' {
                    let cmd = if is_forward { "gitnext" } else { "gitprev" };
                    Some(ViCommand::ExCommand(cmd.to_string()))
                } else {
                    None
                }
            }
            ParserState::WaitingForReplaceChar { count } => {
                let count = *count;
                self.reset();
                (ch != '\x1b').then_some(ViCommand::ReplaceChar { ch, count })
            }
            ParserState::WaitingForVisualReplaceChar => {
                self.reset();
                (ch != '\x1b').then_some(ViCommand::VisualReplaceChar(ch))
            }
            ParserState::WaitingForMotion {
                op,
                count,
                register,
            } => {
                let (op, count, register) = (*op, *count, *register);
                self.feed_waiting_motion(ch, op, count, register)
            }
            ParserState::WaitingForTextObject {
                op,
                modifier,
                count,
                register,
            } => {
                let (op, modifier, count, register) = (*op, *modifier, *count, *register);
                self.feed_waiting_text_object(ch, op, modifier, count, register)
            }
            ParserState::Idle | ParserState::CommandLine { .. } => unreachable!(),
        }
    }

    /// `g` プレフィックスの 2 打鍵目を解釈します。
    fn feed_waiting_g(&mut self, ch: char, count: usize, has_count: bool) -> Option<ViCommand> {
        match ch {
            'g' => {
                self.state = ParserState::Idle;
                if has_count {
                    Some(ViCommand::Move(Motion::DocumentEnd(Some(count))))
                } else {
                    Some(ViCommand::Move(Motion::DocumentStart))
                }
            }
            'u' => {
                self.state = ParserState::WaitingForMotion {
                    op: Operator::ToLower,
                    count,
                    register: None,
                };
                None
            }
            'U' => {
                self.state = ParserState::WaitingForMotion {
                    op: Operator::ToUpper,
                    count,
                    register: None,
                };
                None
            }
            '*' => {
                self.state = ParserState::Idle;
                Some(ViCommand::SearchWordUnderCursor {
                    forward: true,
                    kind: WordSearchKind::Partial,
                })
            }
            '#' => {
                self.state = ParserState::Idle;
                Some(ViCommand::SearchWordUnderCursor {
                    forward: false,
                    kind: WordSearchKind::Partial,
                })
            }
            '<' => {
                self.state = ParserState::Idle;
                Some(ViCommand::SearchWordUnderCursor {
                    forward: true,
                    kind: WordSearchKind::Prefix,
                })
            }
            '=' => {
                self.state = ParserState::Idle;
                Some(ViCommand::SearchWordUnderCursor {
                    forward: true,
                    kind: WordSearchKind::Suffix,
                })
            }
            _ => {
                self.state = ParserState::Idle;
                None
            }
        }
    }

    /// `z` プレフィックスの 2 打鍵目（スクロール位置調整・折り畳み）を解釈します。
    fn feed_waiting_z(&mut self, ch: char) -> Option<ViCommand> {
        self.state = ParserState::Idle;
        match ch {
            'z' => Some(ViCommand::ScrollAdjust(ScrollTarget::Center)),
            't' => Some(ViCommand::ScrollAdjust(ScrollTarget::Top)),
            'b' => Some(ViCommand::ScrollAdjust(ScrollTarget::Bottom)),
            'c' => Some(ViCommand::Fold(FoldAction::Close)),
            'o' => Some(ViCommand::Fold(FoldAction::Open)),
            'a' => Some(ViCommand::Fold(FoldAction::Toggle)),
            'M' => Some(ViCommand::Fold(FoldAction::CloseAll)),
            'R' => Some(ViCommand::Fold(FoldAction::OpenAll)),
            d if d.is_ascii_digit() => {
                let lvl = d.to_digit(10).unwrap_or(0) as usize;
                Some(ViCommand::Fold(FoldAction::CloseLevel(lvl)))
            }
            _ => None,
        }
    }

    /// オペレータ入力後のモーション・行操作・テキストオブジェクト遷移を解釈します。
    fn feed_waiting_motion(
        &mut self,
        ch: char,
        op: Operator,
        count: usize,
        register: Option<char>,
    ) -> Option<ViCommand> {
        // オペレータ連打（例: dd, yy, cc, >>, <<, guu, gUU）は行操作
        let is_double_op = matches!(
            (op, ch),
            (Operator::Delete, 'd')
                | (Operator::Yank, 'y')
                | (Operator::Change, 'c')
                | (Operator::ShiftRight, '>')
                | (Operator::ShiftLeft, '<')
                | (Operator::ToLower, 'u')
                | (Operator::ToLower, 'g')
                | (Operator::ToUpper, 'U')
                | (Operator::ToUpper, 'g')
        );

        if is_double_op {
            self.reset();
            return Some(ViCommand::OperateLine {
                op,
                count,
                register,
            });
        }

        // テキストオブジェクト（i または a）待ちへ遷移
        if ch == 'i' || ch == 'a' {
            let modifier = if ch == 'i' {
                TextObjectModifier::Inner
            } else {
                TextObjectModifier::Around
            };
            self.state = ParserState::WaitingForTextObject {
                op: Some(op),
                modifier,
                count,
                register,
            };
            return None;
        }

        // f, F, t, T は文字入力待ちへ遷移
        if matches!(ch, 'f' | 'F' | 't' | 'T') {
            self.state = ParserState::WaitingForFindChar {
                op: Some(op),
                is_forward: matches!(ch, 'f' | 't'),
                is_till: matches!(ch, 't' | 'T'),
                count,
                register,
            };
            return None;
        }

        // モーションのパース
        if let Some(motion) = self.parse_motion(ch, count, count > 1) {
            self.reset();
            Some(ViCommand::Operate {
                op,
                motion,
                register,
            })
        } else {
            self.reset();
            None
        }
    }

    /// テキストオブジェクト対象文字（`w`, `W`, `"`, `'`, `(`, `{`, `[`, `<` 等）を解釈します。
    fn feed_waiting_text_object(
        &mut self,
        ch: char,
        op: Option<Operator>,
        modifier: TextObjectModifier,
        count: usize,
        register: Option<char>,
    ) -> Option<ViCommand> {
        self.reset();

        let kind = match ch {
            'w' => Some(TextObjectKind::Word),
            'W' => Some(TextObjectKind::BigWord),
            '"' => Some(TextObjectKind::DoubleQuote),
            '\'' => Some(TextObjectKind::SingleQuote),
            '`' => Some(TextObjectKind::BackQuote),
            '(' | ')' | 'b' => Some(TextObjectKind::Parentheses),
            '{' | '}' | 'B' => Some(TextObjectKind::Braces),
            '[' | ']' => Some(TextObjectKind::Bracket),
            '<' | '>' => Some(TextObjectKind::AngleBracket),
            _ => None,
        };

        let kind = kind?;
        let motion = Motion::TextObject(TextObject {
            modifier,
            kind,
            count,
        });
        if let Some(op) = op {
            Some(ViCommand::Operate {
                op,
                motion,
                register,
            })
        } else {
            Some(ViCommand::Move(motion))
        }
    }
}
