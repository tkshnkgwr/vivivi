//! インラインCSV/TSVモードモジュール。
//!
//! ViVi 4 の「インラインCSV表示」仕様に基づき、CSV (カンマ区切り) や TSV (タブ区切り) の
//! 各列（カラム）の最大文字幅を自動算出し、整然とした表形式ビューを構成します。

use unicode_width::UnicodeWidthStr;

/// フィールド区切り文字の種類。
///
/// カンマ（`,`）またはタブ（`\t`）に対応します。
///
/// # Examples
///
/// ```
/// use vivivi_modes::csv::Delimiter;
///
/// assert_eq!(Delimiter::Comma.as_char(), ',');
/// assert_eq!(Delimiter::Tab.as_char(), '\t');
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Delimiter {
    /// カンマ区切り（CSV）
    #[default]
    Comma,
    /// タブ区切り（TSV）
    Tab,
}

impl Delimiter {
    /// 区切り文字の `char` 表現を返します。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_modes::csv::Delimiter;
    ///
    /// assert_eq!(Delimiter::Comma.as_char(), ',');
    /// ```
    pub fn as_char(&self) -> char {
        match self {
            Self::Comma => ',',
            Self::Tab => '\t',
        }
    }
}

/// CSV/TSVモードの動作オプション。
///
/// 列の最小/最大幅やクォートの透過表示などを細かく制御します。
///
/// # Examples
///
/// ```
/// use vivivi_modes::csv::{CsvOptions, Delimiter};
///
/// let options = CsvOptions {
///     delimiter: Delimiter::Tab,
///     min_col_width: 5,
///     ..Default::default()
/// };
/// assert_eq!(options.delimiter, Delimiter::Tab);
/// assert_eq!(options.min_col_width, 5);
/// ```
#[derive(Debug, Clone)]
pub struct CsvOptions {
    /// 区切り文字（カンマまたはタブ）
    pub delimiter: Delimiter,
    /// ヘッダ行判定文字（例: `#` で始まる行をヘッダとして扱う）
    pub header_prefix: Option<char>,
    /// 最小列幅（空セルや短い文字列でも確保する幅）
    pub min_col_width: usize,
    /// 最大列幅（極端に長いセルに対する制限）
    pub max_col_width: Option<usize>,
    /// 表示時に囲み記号（" または '）を非表示にするかどうか
    pub hide_quotes_in_view: bool,
}

impl Default for CsvOptions {
    fn default() -> Self {
        Self {
            delimiter: Delimiter::Comma,
            header_prefix: Some('#'),
            min_col_width: 3,
            max_col_width: None,
            hide_quotes_in_view: true,
        }
    }
}

/// インラインCSVモード管理構造体。
///
/// バッファ全体のテキストから各カラムの最大表示幅を自動計算し、
/// 非アクティブ行を縦に整然と整列してフォーマット表示します。
///
/// # Examples
///
/// ```
/// use vivivi_modes::csv::{CsvMode, CsvOptions};
///
/// let mut csv = CsvMode::new(CsvOptions::default());
/// csv.calculate_widths(vec!["id,name", "1,Alice"]);
/// assert_eq!(csv.column_widths.len(), 2);
/// ```
#[derive(Debug, Clone, Default)]
pub struct CsvMode {
    /// オプション設定
    pub options: CsvOptions,
    /// 各列の計算済み表示幅リスト
    pub column_widths: Vec<usize>,
}

impl CsvMode {
    /// 指定したオプションで新しい `CsvMode` を生成します。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_modes::csv::{CsvMode, CsvOptions};
    ///
    /// let mode = CsvMode::new(CsvOptions::default());
    /// assert!(mode.column_widths.is_empty());
    /// ```
    pub fn new(options: CsvOptions) -> Self {
        Self {
            options,
            column_widths: Vec::new(),
        }
    }

    /// 行イテレータを走査し、各カラムの最大表示幅（全角半角を考慮）を計算します。
    ///
    /// # Parameters
    /// - `lines`: CSV/TSV テキストの行文字列イテレータ。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_modes::csv::CsvMode;
    ///
    /// let mut csv = CsvMode::default();
    /// csv.calculate_widths(vec!["a,bb", "ccc,d"]);
    /// assert_eq!(csv.column_widths[0], 3); // "ccc" の幅3
    /// assert_eq!(csv.column_widths[1], 3); // min_col_width = 3
    /// ```
    pub fn calculate_widths<'a, I>(&mut self, lines: I)
    where
        I: IntoIterator<Item = &'a str>,
    {
        let mut widths = Vec::new();
        let delim = self.options.delimiter.as_char();

        for line in lines {
            let cells = Self::parse_csv_cells(line, delim);
            for (col_idx, cell) in cells.iter().enumerate() {
                let text = if self.options.hide_quotes_in_view {
                    cell.content
                } else {
                    cell.raw
                };
                let cell_width = UnicodeWidthStr::width(text).max(self.options.min_col_width);

                if col_idx >= widths.len() {
                    widths.push(cell_width);
                } else if cell_width > widths[col_idx] {
                    widths[col_idx] = cell_width;
                }
            }
        }

        self.column_widths = widths;
    }

    /// 既存の列幅キャッシュを維持したまま、指定行のセル幅で最大列幅を差分拡張します。
    ///
    /// 大容量ファイルモードにおいて、先頭行サンプリング後に編集行や可視行のみを
    /// $O(\text{対象行数})$ で追従更新する用途に使用します。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_modes::csv::CsvMode;
    ///
    /// let mut csv = CsvMode::default();
    /// csv.calculate_widths(vec!["a,b"]);
    /// csv.update_widths_for_lines(vec!["longer_val,x"]);
    /// assert_eq!(csv.column_widths[0], 10);
    /// ```
    pub fn update_widths_for_lines<'a, I>(&mut self, lines: I)
    where
        I: IntoIterator<Item = &'a str>,
    {
        let delim = self.options.delimiter.as_char();
        for line in lines {
            let cells = Self::parse_csv_cells(line, delim);
            for (col_idx, cell) in cells.iter().enumerate() {
                let text = if self.options.hide_quotes_in_view {
                    cell.content
                } else {
                    cell.raw
                };
                let cell_width = UnicodeWidthStr::width(text).max(self.options.min_col_width);
                if col_idx >= self.column_widths.len() {
                    self.column_widths.push(cell_width);
                } else if cell_width > self.column_widths[col_idx] {
                    self.column_widths[col_idx] = cell_width;
                }
            }
        }
    }

    /// 行文字列をクォートを考慮してセル配列に分割します。
    ///
    /// クォート（`"` または `'`）内部に含まれる区切り文字はフィールド分割として扱われません。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_modes::csv::CsvMode;
    ///
    /// let cells = CsvMode::parse_csv_cells("1,\"hello, world\",ok", ',');
    /// assert_eq!(cells.len(), 3);
    /// assert_eq!(cells[1].content, "hello, world");
    /// ```
    pub fn parse_csv_cells<'a>(line: &'a str, delim: char) -> Vec<CsvCell<'a>> {
        let mut cells = Vec::new();
        let mut quote_char: Option<char> = None;
        let mut start = 0;
        let chars: Vec<(usize, char)> = line.char_indices().collect();
        let len = chars.len();
        let mut i = 0;

        while i < len {
            let (idx, ch) = chars[i];
            if let Some(q) = quote_char {
                if ch == q {
                    // 二重クォートエスケープ ("" または '') の判定
                    if i + 1 < len && chars[i + 1].1 == q {
                        i += 2;
                        continue;
                    } else {
                        quote_char = None;
                    }
                }
            } else if ch == '"' {
                quote_char = Some('"');
            } else if ch == delim {
                let raw_cell = &line[start..idx];
                cells.push(CsvCell::from_raw(raw_cell));
                start = idx + ch.len_utf8();
            }
            i += 1;
        }

        if start <= line.len() {
            let raw_cell = &line[start..];
            cells.push(CsvCell::from_raw(raw_cell));
        }

        cells
    }

    /// 行を表示用にフォーマットします。
    ///
    /// - `is_active_line == true`（カーソル行）: 編集の直感性を保つため生のテキストをそのまま返します。
    /// - `is_active_line == false`（非アクティブ行）:
    ///   クォートの透過（非表示）と各列のパディングを行い、縦の列が美しく整列したビューを返します。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_modes::csv::CsvMode;
    ///
    /// let mut csv = CsvMode::default();
    /// csv.calculate_widths(vec!["1,Alice", "100,Bob"]);
    /// let formatted = csv.format_line("1,Alice", false);
    /// assert_eq!(formatted, "1  , Alice");
    /// ```
    pub fn format_line(&self, line: &str, is_active_line: bool) -> String {
        if is_active_line {
            return line.to_string();
        }

        let delim = self.options.delimiter.as_char();
        let cells = Self::parse_csv_cells(line, delim);
        let mut formatted = String::new();

        for (i, cell) in cells.iter().enumerate() {
            if i > 0 {
                formatted.push(delim);
                formatted.push(' ');
            }

            let text = if self.options.hide_quotes_in_view {
                cell.content
            } else {
                cell.raw
            };

            formatted.push_str(text);

            // カラム最大幅に合わせたスペースパディング
            if let Some(&max_width) = self.column_widths.get(i) {
                let current_width = UnicodeWidthStr::width(text);
                if max_width > current_width {
                    formatted.push_str(&" ".repeat(max_width - current_width));
                }
            }
        }

        formatted
    }

    /// 指定列番号のセルが生テキスト内のどの文字範囲 `[start, end)` にあるかを返します。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_modes::csv::CsvMode;
    ///
    /// let csv = CsvMode::default();
    /// let range = csv.cell_range_in_raw_line("id,name,score", 1);
    /// assert_eq!(range, Some((3, 7))); // "name"
    /// ```
    pub fn cell_range_in_raw_line(&self, line: &str, target_col: usize) -> Option<(usize, usize)> {
        let delim = self.options.delimiter.as_char();
        let mut current_col = 0;
        let mut start = 0;
        let mut in_quotes = false;

        for (idx, ch) in line.char_indices() {
            if ch == '"' || ch == '\'' {
                in_quotes = !in_quotes;
            } else if ch == delim && !in_quotes {
                if current_col == target_col {
                    return Some((start, idx));
                }
                current_col += 1;
                start = idx + ch.len_utf8();
            }
        }

        if current_col == target_col {
            Some((start, line.len()))
        } else {
            None
        }
    }

    /// 計算済み列幅からグリッド描画用の列レイアウト一覧を生成します。
    ///
    /// 各列はコンテンツ最大幅に左右各1桁の余白（計 `+2` 桁）を加えた幅を持ち、
    /// ルーラー目盛りや縦罫線の描画座標計算に利用できます。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_modes::csv::CsvMode;
    ///
    /// let mut csv = CsvMode::default();
    /// csv.calculate_widths(vec!["1,Alice", "100,Bob"]);
    /// let layouts = csv.column_layouts();
    /// assert_eq!(layouts.len(), 2);
    /// assert_eq!(layouts[0].start_col, 0);
    /// assert_eq!(layouts[0].content_width, 3);
    /// assert_eq!(layouts[0].total_width, 5);
    /// assert_eq!(layouts[1].start_col, 5);
    /// ```
    pub fn column_layouts(&self) -> Vec<CsvColumnLayout> {
        let mut layouts = Vec::with_capacity(self.column_widths.len());
        let mut cur_col = 0usize;
        for &w in &self.column_widths {
            let content_width = w.max(self.options.min_col_width);
            let total_width = content_width + 2;
            layouts.push(CsvColumnLayout {
                start_col: cur_col,
                content_width,
                total_width,
            });
            cur_col += total_width;
        }
        layouts
    }

    /// 指定行をグリッド描画用のセル配列へ変換します。
    ///
    /// 計算済みの [`Self::column_widths`] を基準に各セルの開始表示桁・幅・数値右寄せ判定を付与します。
    /// 行内の列数が `column_widths` を超える場合も安全に後続列を配置します。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_modes::csv::CsvMode;
    ///
    /// let mut csv = CsvMode::default();
    /// csv.calculate_widths(vec!["id,name", "42,Alice"]);
    /// let grid = csv.grid_cells_for_line("42,Alice");
    /// assert_eq!(grid.len(), 2);
    /// assert!(grid[0].is_numeric);
    /// assert!(!grid[1].is_numeric);
    /// ```
    pub fn grid_cells_for_line<'a>(&self, line: &'a str) -> Vec<CsvGridCell<'a>> {
        let delim = self.options.delimiter.as_char();
        let cells = Self::parse_csv_cells(line, delim);
        let mut result = Vec::with_capacity(cells.len());
        let mut cur_col = 0usize;

        for (col_idx, cell) in cells.into_iter().enumerate() {
            let text = if self.options.hide_quotes_in_view {
                cell.content
            } else {
                cell.raw
            };
            let text_width = UnicodeWidthStr::width(text);
            let content_width = self
                .column_widths
                .get(col_idx)
                .copied()
                .unwrap_or(text_width)
                .max(self.options.min_col_width)
                .max(text_width);
            let total_width = content_width + 2;
            let is_numeric = is_numeric_cell(text);

            result.push(CsvGridCell {
                text,
                text_width,
                start_col: cur_col,
                content_width,
                total_width,
                is_numeric,
            });
            cur_col += total_width;
        }

        result
    }
}

/// セル文字列が数値として右寄せ表示すべき値かどうかを判定します。
///
/// 前後の空白を除いた文字列が符号付き整数または小数（例: `0`, `0040`, `-12.5`, `+3.14`）
/// に該当する場合に `true` を返します。空文字列や英字・記号混在文字列は `false` です。
///
/// # Examples
///
/// ```
/// use vivivi_modes::csv::is_numeric_cell;
///
/// assert!(is_numeric_cell("79293"));
/// assert!(is_numeric_cell(" 0040 "));
/// assert!(is_numeric_cell("-12.34"));
/// assert!(!is_numeric_cell(""));
/// assert!(!is_numeric_cell("2X3.5SQ"));
/// assert!(!is_numeric_cell("503-868~869"));
/// ```
pub fn is_numeric_cell(s: &str) -> bool {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return false;
    }
    let body = trimmed
        .strip_prefix('+')
        .or_else(|| trimmed.strip_prefix('-'))
        .unwrap_or(trimmed);
    if body.is_empty() {
        return false;
    }
    let mut has_digit = false;
    let mut has_dot = false;
    for ch in body.chars() {
        if ch.is_ascii_digit() {
            has_digit = true;
        } else if ch == '.' && !has_dot {
            has_dot = true;
        } else {
            return false;
        }
    }
    has_digit
}

/// CSV グリッド表示における1列分のレイアウト情報。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CsvColumnLayout {
    /// 列の開始表示桁（0-based、半角文字幅単位）
    pub start_col: usize,
    /// セル内コンテンツの最大表示幅（半角文字幅単位）
    pub content_width: usize,
    /// 左右余白を含むセル全体の表示幅（半角文字幅単位）
    pub total_width: usize,
}

/// CSV グリッド描画用の1セル分の配置情報。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvGridCell<'a> {
    /// 描画対象テキスト（クォート非表示オプション反映済み）
    pub text: &'a str,
    /// `text` の表示幅（全角2・半角1）
    pub text_width: usize,
    /// セルの開始表示桁（0-based、半角文字幅単位）
    pub start_col: usize,
    /// 列のコンテンツ最大表示幅（半角文字幅単位）
    pub content_width: usize,
    /// 左右余白を含むセル全体の表示幅（半角文字幅単位）
    pub total_width: usize,
    /// 数値セル（右寄せ対象）かどうか
    pub is_numeric: bool,
}

/// CSVセルの情報構造体。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvCell<'a> {
    /// 生のセル文字列（外側のクォートを含む）
    pub raw: &'a str,
    /// クォート記号を除去した表示用文字列
    pub content: &'a str,
    /// 外側がクォート記号で囲まれていたかどうか
    pub is_quoted: bool,
}

impl<'a> CsvCell<'a> {
    /// 生の文字列から外側のクォート有無を解析して `CsvCell` を構築します。
    ///
    /// # Examples
    ///
    /// ```
    /// use vivivi_modes::csv::CsvCell;
    ///
    /// let cell = CsvCell::from_raw("\"quoted value\"");
    /// assert!(cell.is_quoted);
    /// assert_eq!(cell.content, "quoted value");
    /// ```
    pub fn from_raw(raw: &'a str) -> Self {
        let trimmed = raw.trim();
        let (content, is_quoted) =
            if (trimmed.starts_with('"') && trimmed.ends_with('"') && trimmed.len() >= 2)
                || (trimmed.starts_with('\'') && trimmed.ends_with('\'') && trimmed.len() >= 2)
            {
                (&trimmed[1..trimmed.len() - 1], true)
            } else {
                (raw, false)
            };

        Self {
            raw,
            content,
            is_quoted,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_csv_column_widths_calculation() {
        let mut csv = CsvMode::default();
        let lines = vec!["id,name,score", "1,\"Alice\",100", "20,\"Bob (ボブ)\",85"];

        csv.calculate_widths(lines);

        // 列0: "20" (幅2) -> min_col_width 3 なので 3
        assert_eq!(csv.column_widths[0], 3);
        // 列1: "Bob (ボブ)" -> 'Bob ' (4) + '(' (1) + 'ボブ' (全角2*2=4) + ')' (1) = 10
        assert_eq!(csv.column_widths[1], 10);
        // 列2: "score" (幅5)
        assert_eq!(csv.column_widths[2], 5);
    }

    #[test]
    fn test_tsv_delimiter() {
        let mut tsv = CsvMode::new(CsvOptions {
            delimiter: Delimiter::Tab,
            ..Default::default()
        });

        let lines = vec!["ColA\tColB", "LongerData\t1"];
        tsv.calculate_widths(lines);

        assert_eq!(tsv.column_widths[0], 10); // "LongerData"
        assert_eq!(tsv.column_widths[1], 4); // "ColB"
    }

    #[test]
    fn test_csv_format_line_and_quote_hiding() {
        let mut csv = CsvMode::default();
        let lines = vec!["id,name", "1,\"Alice\""];
        csv.calculate_widths(lines);

        // アクティブ行（カーソル行）は生のまま
        let active = csv.format_line("1,\"Alice\"", true);
        assert_eq!(active, "1,\"Alice\"");

        // 非アクティブ行はクォートが外れ、幅に合わせて整列
        let inactive = csv.format_line("1,\"Alice\"", false);
        // idの最小幅3 -> '1  ', Aliceの幅5 -> 'Alice'
        assert_eq!(inactive, "1  , Alice");
    }

    #[test]
    fn test_cell_range_in_raw_line() {
        let csv = CsvMode::default();
        let line = "10,\"Alice, Smith\",99";

        // 第0列: "10" (0..2)
        assert_eq!(csv.cell_range_in_raw_line(line, 0), Some((0, 2)));
        // 第1列: "\"Alice, Smith\"" (3..17)
        assert_eq!(csv.cell_range_in_raw_line(line, 1), Some((3, 17)));
        // 第2列: "99" (18..20)
        assert_eq!(csv.cell_range_in_raw_line(line, 2), Some((18, 20)));
        // 範囲外列
        assert_eq!(csv.cell_range_in_raw_line(line, 3), None);
    }

    #[test]
    fn test_csv_apostrophe_and_escaped_quotes() {
        let line = "it's fine,\"hello \"\"world\"\", ok\",end";
        let cells = CsvMode::parse_csv_cells(line, ',');
        assert_eq!(cells.len(), 3);
        assert_eq!(cells[0].raw, "it's fine");
        assert_eq!(cells[1].raw, "\"hello \"\"world\"\", ok\"");
        assert_eq!(cells[2].raw, "end");
    }
}
