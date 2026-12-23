//! 文字種変換（全角/半角・大小文字・ひらがな/カタカナ等）および BOX 選択数値集計ツールモジュール。

use super::super::*;

impl App {
    /// バッファ全文に対して指定された文字種変換（全角/半角、ひらがな/カタカナ等）を実行します (`:zenkaku`, `:hankaku` 等)。
    ///
    /// 操作全体は単一のアンドゥブロックとして記録され、1回のアンドゥ操作で復元できます。
    ///
    /// # 引数
    /// - `conv_type`: 適用する変換ルール（[`ConversionType`]）
    ///
    /// # Examples
    /// ```rust,ignore
    /// use vivivi_app::tui::App;
    /// use vivivi_modes::ConversionType;
    ///
    /// let mut app = App::new("hello", None, Default::default(), Default::default());
    /// app.convert_buffer_text(ConversionType::ToUppercase);
    /// assert_eq!(app.buffer.line_text(0).unwrap(), "HELLO");
    /// ```
    pub fn convert_buffer_text(&mut self, conv_type: ConversionType) {
        self.convert_text_in_range(conv_type, None);
    }

    /// 指定行範囲・ビジュアル選択範囲・またはバッファ全体の文字種を一括変換します。
    ///
    /// 優先順位は以下の通りです：
    /// 1. `explicit_range` が `Some((start, end))` の場合はその行範囲（0-based, inclusive）
    /// 2. `self.cursor.anchor` が設定されている場合は現在のビジュアル選択範囲
    ///    - 文字選択 (`ViMode::Visual`): 選択された文字範囲のみ変換
    ///    - 矩形選択 (`ViMode::VisualBlock`): 選択された矩形列範囲のみ変換
    ///    - 行選択 (`ViMode::VisualLine`): 選択された行全体を変換
    /// 3. それ以外の場合はバッファ全体
    pub fn convert_text_in_range(
        &mut self,
        conv_type: ConversionType,
        explicit_range: Option<(usize, usize)>,
    ) {
        if self.guard_read_only() {
            return;
        }
        let total = self.buffer.line_count();
        if total == 0 {
            return;
        }

        let mut count = 0usize;
        let range_label: String;

        if let Some((s, e)) = explicit_range {
            let start_line = s.min(e).min(total - 1);
            let end_line = s.max(e).min(total - 1);
            self.buffer.open_undo_block();
            for line in start_line..=end_line {
                if self.convert_whole_line(line, conv_type) {
                    count += 1;
                }
            }
            self.buffer.close_undo_block();
            range_label = format!("{}〜{} 行", start_line + 1, end_line + 1);
        } else if let Some(anchor) = self.cursor.anchor {
            let visual_mode = if self.vi.mode().is_visual() {
                self.vi.mode()
            } else {
                self.last_visual_mode.unwrap_or(ViMode::Visual)
            };
            let pos = self.cursor.pos;
            self.buffer.open_undo_block();
            match visual_mode {
                ViMode::VisualLine => {
                    let start_line = anchor.line.min(pos.line).min(total - 1);
                    let end_line = anchor.line.max(pos.line).min(total - 1);
                    for line in start_line..=end_line {
                        if self.convert_whole_line(line, conv_type) {
                            count += 1;
                        }
                    }
                    range_label = format!("{}〜{} 行", start_line + 1, end_line + 1);
                }
                ViMode::VisualBlock => {
                    let start_line = anchor.line.min(pos.line).min(total - 1);
                    let end_line = anchor.line.max(pos.line).min(total - 1);
                    let min_col = anchor.col.min(pos.col);
                    let max_col = anchor.col.max(pos.col);
                    for line in start_line..=end_line {
                        if self.convert_line_span(line, min_col, Some(max_col), conv_type) {
                            count += 1;
                        }
                    }
                    range_label = format!("矩形選択 {}〜{} 行", start_line + 1, end_line + 1);
                }
                _ => {
                    // 文字選択 (ViMode::Visual / マウスドラッグ等)
                    let (start, end) = if (anchor.line, anchor.col) <= (pos.line, pos.col) {
                        (anchor, pos)
                    } else {
                        (pos, anchor)
                    };
                    let start_line = start.line.min(total - 1);
                    let end_line = end.line.min(total - 1);
                    for line in start_line..=end_line {
                        let changed = if start_line == end_line {
                            self.convert_line_span(line, start.col, Some(end.col), conv_type)
                        } else if line == start_line {
                            self.convert_line_span(line, start.col, None, conv_type)
                        } else if line == end_line {
                            self.convert_line_span(line, 0, Some(end.col), conv_type)
                        } else {
                            self.convert_whole_line(line, conv_type)
                        };
                        if changed {
                            count += 1;
                        }
                    }
                    range_label = "選択範囲".to_string();
                }
            }
            self.buffer.close_undo_block();
        } else {
            self.buffer.open_undo_block();
            for line in 0..total {
                if self.convert_whole_line(line, conv_type) {
                    count += 1;
                }
            }
            self.buffer.close_undo_block();
            range_label = format!("全 {total} 行");
        }

        self.vi.set_mode(ViMode::Normal);
        self.cursor.anchor = None;
        self.last_visual_mode = None;
        self.status_message = Some(format!("文字変換完了 ({count} 行変更 / {range_label})"));
    }

    /// 指定行全体の文字種を変換します（変更があった場合 `true`）。
    fn convert_whole_line(&mut self, line: usize, conv_type: ConversionType) -> bool {
        if let Some(line_str) = self.buffer.line_text(line) {
            let converted = convert_text(&line_str, conv_type);
            if converted != line_str {
                let start_pos = self.buffer.line_start_position(line);
                let old_len = line_str.chars().count();
                self.buffer.delete_text(start_pos, old_len, false);
                self.buffer.insert_text(start_pos, &converted);
                return true;
            }
        }
        false
    }

    /// 指定行の文字範囲 (`start_col..=end_col_inclusive`、または `None` の場合は行末まで) のみ変換します。
    fn convert_line_span(
        &mut self,
        line: usize,
        start_col: usize,
        end_col_inclusive: Option<usize>,
        conv_type: ConversionType,
    ) -> bool {
        let Some(line_str) = self.buffer.line_text(line) else {
            return false;
        };
        let chars: Vec<char> = line_str.chars().collect();
        let len = chars.len();
        if len == 0 || start_col >= len {
            return false;
        }
        let end_exclusive = match end_col_inclusive {
            Some(end_col) => (end_col + 1).min(len),
            None => len,
        };
        if start_col >= end_exclusive {
            return false;
        }
        let target_slice: String = chars[start_col..end_exclusive].iter().collect();
        let converted = convert_text(&target_slice, conv_type);
        if converted == target_slice {
            return false;
        }
        let start_pos = self.buffer.line_start_position(line) + start_col;
        let old_len = end_exclusive - start_col;
        self.buffer.delete_text(start_pos, old_len, false);
        self.buffer.insert_text(start_pos, &converted);
        true
    }

    // --- BOX選択数値集計 (:calc / :sum) ---

    /// 現在のBOX選択（矩形選択）範囲内の数値を抽出し、合計・平均・最大・最小・標準偏差を集計します (`:calc` / `:sum`)。
    ///
    /// 集計結果はステータスラインに表示され、合計値（Sum）は自動的に無名レジスタ（`"`）にコピーされます。
    ///
    /// # Examples
    /// ```rust,ignore
    /// use vivivi_app::tui::App;
    ///
    /// let mut app = App::new("10\n20\n30", None, Default::default(), Default::default());
    /// app.calculate_current_box_selection();
    /// ```
    pub fn calculate_current_box_selection(&mut self) {
        let anchor = self.cursor.anchor.unwrap_or(self.cursor.pos);
        let pos = self.cursor.pos;

        let min_line = anchor.line.min(pos.line);
        let max_line = anchor.line.max(pos.line);
        let min_col = anchor.col.min(pos.col);
        let max_col = anchor.col.max(pos.col);

        if let Some(result) =
            calculate_box_selection(&self.buffer, min_line, max_line, min_col, max_col)
        {
            let summary = result.formatted_summary();
            // 合計値を無名レジスタにコピー
            let sum_str = format!("{}", result.sum);
            self.vi
                .registers_mut()
                .set(None, RegisterContent::CharacterWise(sum_str));
            self.status_message = Some(format!("{summary} [合計値をレジスタにコピーしました]"));
        } else {
            self.status_message =
                Some("BOX選択範囲から有効な数値を検出できませんでした".to_string());
        }
    }
}
