# vivivi: Functional Specifications (SPECIFICATION)

This document defines all functional specifications, data structures, algorithms, and editing modes for `vivivi`.

## 🏷️ Specification Lineage Summary

`vivivi` is built with deep respect for **ViVi (ViVi3/ViVi4)** by Nobuhide Tsuda, **OpenViVi**, and **Vim / Gvim**, faithfully inheriting their core design philosophy and power tools while modernizing and extending them in Rust. Below is the lineage breakdown across all **77** sub-specifications in this document (**52 items / ~68%** inherit directly from the ViVi / OpenViVi / Vim & Gvim lineage):

| Lineage Category                              |  Count |    Share | Representative Specifications                                                         |
| :-------------------------------------------- | -----: | -------: | :------------------------------------------------------------------------------------ |
| **ViVi3/ViVi4 Base**                          |     24 |    31.2% | Inline CSV/TSV, Migemo search, Expr substitute, Box calc, Filer, DiffLog, etc.        |
| **OpenViVi Base**                             |     11 |    14.3% | GapBuffer, UndoMgr, Vi engine, Gutter markers, Gravity-drop animation, etc.           |
| **OpenViVi & ViVi Common**                    |      9 |    11.7% | Unicode Keisen auto-join, Outline, Multi-tab, VisualBlock, Swap recovery, etc.        |
| **Vim / Gvim Base (incl. ViVi Common)**       |      2 |     2.6% | Split windows (`:split`/`Ctrl-w`), Search highlight (`:noh`), etc. (+2 below)         |
| **Inherited (ViVi/OpenViVi/Gvim) + Original** |      6 |     7.8% | Persistent Undo, Invisibles, PDF export, External process, 4-pane GUI, etc.           |
| **vivivi Original**                           |     25 |    32.5% | Tree-sitter 18 langs, TOML config/themes, Cloud tree, Auto-update, Git integration    |
| **Total**                                     | **77** | **100%** | —                                                                                     |

---

## 1. Text Buffer & Undo/Redo Specifications (OpenViVi Base)

### 1.1 GapBuffer (`GapBuffer<T>` / OpenViVi Base)
Text editing exhibits strong **locality of editing** — users repeatedly type or delete characters at the current cursor position.

Inserting into a conventional continuous array (`Vec<T>`) costs $O(N)$ due to element shifting.
In contrast, `GapBuffer` maintains an empty gap at the edit cursor, achieving **amortized $O(1)$** local insertions and deletions.

#### Memory Layout & Logical Index Mapping
The buffer consists of pre-gap data, the empty gap, and post-gap data.

```
[Logical Text]: "HelloWorld" (Length: 10)

[Physical Memory]:
  Index:   0   1   2   3   4   5   6   7   8   9  10  11  12  13  14
         [ H | e | l | l | o | ■ | ■ | ■ | ■ | ■ | W | o | r | l | d ]
                             |---- Empty Gap ----|
          gap_start = 5      gap_len = 5         capacity = 15
```

- **Logical to Physical Index Formula**:
  $$
  \text{physical\_index}(i) = \begin{cases}
  i & (i < \text{gap\_start}) \\
  i + \text{gap\_len} & (i \ge \text{gap\_start})
  \end{cases}
  $$

#### Core Operations and Complexity
| Operation                   | Complexity         | Description                                                           |
| :-------------------------- | :----------------- | :-------------------------------------------------------------------- |
| **Insert** (`insert`)       | $O(1)$ (amortized) | Writes element at `gap_start`, `gap_start += 1`, `gap_len -= 1`.      |
| **Remove** (`remove`)       | $O(1)$             | Expands gap over deleted elements, `gap_len += 1`.                    |
| **Move Gap** (`move_gap`)   | $O(K)$             | Only executed when the cursor jumps. Shifts intervening $K$ elements. |
| **Reserve** (`reserve_gap`) | $O(N)$             | Only on gap exhaustion. Doubles buffer size and moves post-gap data.  |

---

### 1.2 Undo Manager (`UndoMgr` / OpenViVi Base)
Provides natural, intuitive undo/redo functionality for Vi editing through three mechanisms:

```mermaid
stateDiagram-v2
    [*] --> Clean: New / Open / Save (save_point set)
    Clean --> Dirty: Edit text (insert / delete)
    Dirty --> Dirty: Continuous typing (auto merge)
    Dirty --> Dirty: Finalize undo block (open_block / close_block)
    Dirty --> Clean: Undo back to save_point
    Dirty --> Dirty: Redo execution
```

#### Action Model (`UndoAction`)
Each operation generates its inverse action upon undo:
- `Insert { pos, text, prohibit_merge }` $\longleftrightarrow$ Inverse: `Delete { pos, text, is_backspace: false }`
- `Delete { pos, text, is_backspace }` $\longleftrightarrow$ Inverse: `Insert { pos, text, prohibit_merge: true }`
- `Replace { pos, old_text, new_text }` $\longleftrightarrow$ Inverse: `Replace { pos, old_text: new_text, new_text: old_text }`

#### Continuous Typing Auto-Merge
- Merges consecutive typings into a single action if contiguous and without newlines.
- Prohibits merging on cursor moves, mode switches (`Escape`), or newlines.

#### Transactional Undo Blocks
- Manages nesting via `open_undo_block()` and `close_undo_block()`.
- Flushes an atomic `UndoBlock` when the nest level reaches 0.
- Applies inverse actions in reverse execution order (LIFO) upon undo.

#### Save Point & Modified Tracking
- Tracks stack depth via `undo_mgr.on_saved()`.
- Automatically restores `is_modified == false` when undone back to the save point.
- **Post-Save Modification Safeguard**: Guarantees that typing or deletion immediately after saving reliably transitions `is_modified` to `true`. Edits crossing the save point boundary are accurately marked dirty even across continuous insert merges.

---

### 1.3 OpenViVi Code Mapping

| Project Crate (`vivivi-core`) | OpenViVi (`vivi/buffer/`)               | Notes                                                       |
| :---------------------------- | :-------------------------------------- | :---------------------------------------------------------- |
| `GapBuffer<T>`                | `gap_buffer<Type>` (`gap_buffer.h`)     | OpenViVi memory shifting algorithm ported to safe Rust      |
| `UndoMgr`                     | `UndoMgr` (`undoMgr.h` / `undoMgr.cpp`) | Recreates nested blocks, continuous merge, inverse actions  |
| `UndoBlock`                   | `UndoAction::FLAG_BLOCK`                | Modernized into a type-safe transactional struct            |
| `TextBuffer`                  | `Buffer` (`Buffer.h` / `Buffer.cpp`)    | Combines GapBuffer and UndoMgr with cursor/line conversions |

---

## 2. Vi Engine Specifications (OpenViVi Base)

### 2.1 Modes (OpenViVi Base)
- **Normal Mode**: Standard vi navigation and command execution.
- **Insert Mode**: Regular text insertion. `Escape` returns to Normal.
- **Replace Mode**: Character overwriting.
- **Visual Mode**: Character-wise selection.
- **Visual Line Mode**: Line-wise selection (`V`).
- **Visual Block Mode**: Rectangular block selection (`Ctrl-V` or Windows-terminal-compatible `Ctrl-Q`).
- **Command-line Mode**: Ex command execution (`:w`, `:q`, `:s`).

---

## 3. Inline CSV/TSV Mode Specifications (ViVi4 Base)
- **Display Specifications**:
  - Automatically calculates column widths and aligns cells inline (auto-synchronized on file open, `:csv` / `:tsv` toggle, and buffer edits).
  - **GUI ViVi4-Style Grid View (`csv_grid.rs`)**: Displays a top column ruler synchronized with horizontal scrolling and renders inactive rows with theme-aware alternating zebra backgrounds, horizontal/vertical cell grid lines (hiding raw commas), and right-aligned numeric / left-aligned text cells.
  - Hides enclosing quotes (`"` / `'`) in display for readability.
  - **Active Line**: Cursor line shows raw text with quotes for accurate editing.
  - **Header Lines**: Recognizes custom header indicator (e.g. `#`) to format table headers.
  - **Multiple Tables**: Supports multiple independent tables within a single document.
- **RFC 4180 Compliance & Apostrophe Robustness**:
  - Fully supports RFC 4180 standard escaped double-quotes (`""`), transparently preserving escaped quotes as single characters within cell data.
  - Robustly distinguishes between quotation delimiters and English word contractions/apostrophes (e.g., `don't`, `it's`) without breaking column parsing.
- **Editing Specifications**:
  - Full editing support inside CSV mode (character insert, line deletion, vi commands).

---

## 4. Box Drawing (Keisen) Mode Specifications (OpenViVi/ViVi4 Base)
- **Operations**:
  - `F5` / `:keisen`: Toggle keisen mode.
  - `Ctrl + Arrow keys` / `Alt + Arrow keys`: Draw box lines with automatic junction joining (automatically expands lines downward).
  - `Shift + Arrow keys`: Erase box lines and repair surrounding connections.
  - Bare arrow keys / `h`/`j`/`k`/`l`: Regular cursor navigation without drawing.
- **Joining Algorithm (Ported from OpenViVi `keisen.cpp`)**:
  - Bitmask state tracking for Unicode box characters (U+2500 - U+254B).
  - Automatically selects correct cross, T-junction, or corner characters (`┼`, `├`, `┬`, `┴`, `┤`).
  - Geometric corner-joining eliminates dangling stubs on closed rectangular paths (`┌`, `┐`, `└`, `┘`).
- **Keisen Protected Edit Specifications (ViVi3/ViVi4 Lineage)**:
  - While typing inside a box frame (`│ ... │`), trailing whitespace on the current line is automatically removed to keep the right border intact (1 space for ASCII, 2 spaces for full-width characters).
  - Deleting text inside boxes—via `Backspace`/`Delete` in Insert mode or `x`/`X` in Normal mode—automatically pads spaces to maintain border positions.
  - Box internal text alignment via `:align left`, `:align center`, `:align right`.

---

## 5. Character Conversion & Box Numeric Calculations (ViVi4 Base)

### 5.1 Batch Character Conversion (`conv.rs` / OpenViVi & ViVi4 Base)
High-speed bijective and unidirectional conversions across full-width, half-width, kana, and case formats:

| Conversion Type                      | Ex Commands               | Description                                                    |
| :----------------------------------- | :------------------------ | :------------------------------------------------------------- |
| Full-width Alphanumeric $\to$ Half   | `:hankaku`, `:%hankaku`   | Maps full-width ASCII/symbols to standard ASCII                |
| Half-width Alphanumeric $\to$ Full   | `:zenkaku`, `:%zenkaku`   | Maps standard ASCII to Unicode full-width (U+FF01〜U+FF5E)     |
| Hiragana $\to$ Full-width Katakana   | `:katakana`, `:%katakana` | Maps Hiragana (U+3041〜U+3096) to Katakana                     |
| Katakana $\to$ Hiragana              | `:hiragana`, `:%hiragana` | Maps Katakana (U+30A1〜U+30F6) to Hiragana                     |
| Full-width Katakana $\to$ Half-width | `:hankata`, `:%hankata`   | Converts full-width Katakana to half-width voiced kana pairs   |
| Half-width Katakana $\to$ Full-width | `:zenkata`, `:%zenkata`   | Composes half-width kana + voice marks into single full glyphs |
| Uppercase / Lowercase Conversion     | `:toupper`, `:tolower`    | Case conversion across ASCII and Unicode text                  |

### 5.2 Box Selection Numeric Calculations (`calc.rs` / ViVi3/ViVi4 Base)
- **Operations**: Select a visual block (`Ctrl-v`) containing numbers and execute `:calc`, `:sum`, or `:total`.
- **Parsing**: Extracts integers, negative numbers, decimals, and comma-separated floats (`1,000.50`).
- **Metrics**: Computes count, sum, arithmetic average, and sample standard deviation, reporting on the status line and copying results to the clipboard.

---

## 6. Advanced Navigation, Search & Layout (ViVi3/ViVi4 / OpenViVi Base)

### 6.1 Romaji Japanese Search (Migemo / `g/` / ViVi3/ViVi4 Base)
- **Specification**: Incremental search for Japanese Kanji, Kana, and symbols directly via Romaji queries without toggling IME.
- **Built-in Clean MIT Dictionary**:
  - Embedded `builtin_mit_dict.txt` compiled via `include_str!`, ensuring complete licensing safety (MIT License) with zero external GPL dependencies in binary distributions.
  - **Included Vocabulary (~128 entries covering primary symbols & editor keywords)**:
    - Brackets & Punctuation (`kakko`): `括弧`, `「` `」` `(` `)` `（` `）` `【` `】` `『` `』` `[` `]` `［` `］` `{` `}` `｛` `｝` `〈` `〉`, etc.
    - Arrow Symbols (`yajirushi`): `矢印`, `→` `←` `↑` `↓` `⇒` `⇔` `->` `=>` `<-`
    - Circles & Marks (`maru`, `ten`, `kara`, `nami`): `○`, `●`, `◎`, `。`, `、`, `・`, `〜`, `～`
    - Directions & Positions: `migi (→)`, `hidari (←)`, `ue (↑)`, `shita (↓)`, inside, outside, vertical, horizontal
    - Editor & UI Core Terms: Search, replace, save, edit, file, line, column, window, command, buffer, cursor, scroll, split, setting, execute, result, etc.
    - Common Daily Words: Japan, Tokyo, world, today, tomorrow, yesterday, time, weather, school, work, company, etc.
  - **Dynamic Incremental Prefix Match**: Expands matching Kanji for prefix queries with 2+ syllables, enhancing interactive typing responsiveness.
- **External SKK Dictionary Expansion (Recommended for Full Use)**:
  - Strongly recommended for extensive document writing, programming comments, and comprehensive vocabulary coverage (~100,000 words).
  - Automatically loads and transparently merges `%USERPROFILE%\.vivivi\SKK-JISYO.L` (or current directory) upon application startup.
  - Automatic charset detection: EUC-JP, UTF-8, and Shift_JIS/CP932.
  - Official download site: [https://github.com/skk-dev/dict](https://github.com/skk-dev/dict) (Recommends `SKK-JISYO.L`).
- **Commands**: Normal mode `g/` prompt, `:migemo <query>` / `:m <query>` ex commands, and synchronized viewport follow.

### 6.2 Symbol Outline Pane (`F2`, `F8`, `:outline` / OpenViVi & ViVi4 Base)
- **Specification**: Extracts Markdown headers (`#`), Rust items (`fn`, `struct`, `impl`), C/C++, and Python symbols.
- **UI & Controls**: Toggle via `F2`, `F8`, or `:outline`. Focus automatically transfers to the outline tree upon opening (`j`/`k` to select, `Enter` to jump). Press `Tab` or `Esc` to toggle focus between outline tree and editor buffer.

### 6.3 Multi-Window Splits (`Ctrl-w`, `:split`, `:vsplit` / ViVi & Gvim Base)
- **Specification**: Independent viewports maintaining separate cursor positions and vertical/horizontal scroll offsets without unwanted sync.
- **Vim-Compatible Nested Split Tree (`WindowTreeNode`)**:
  - Binary tree representation (`WindowTreeNode::Leaf` / `Split`) allows complex nested splits (e.g. splitting the bottom pane horizontally or vertically without mutating top panes).
- **Keybindings**:
  - Split: `Ctrl-w s` / `:split`, `Ctrl-w v` / `:vsplit`
  - Focus Navigation: Geometric nearest-neighbor via `Ctrl-w h/j/k/l` (Left, Down, Up, Right) or cycling via `Ctrl-w w`
  - Close / Maximize: `Ctrl-w c` / `:close` / `:q`, `Ctrl-w o` / `:only`

### 6.4 Horizontal Scrolling for Long Lines (OpenViVi Base)
- **Specification**: Automatically scrolls viewport left and right to follow cursor movements and `$` line-end motions on lines exceeding screen width.
- **Visual Column Metrics**: Accurately computes display widths for ASCII (1), East Asian Wide characters (2), and Tab stops (4) via `UnicodeWidthChar`, clipping characters safely at the window boundary.

---

## 7. Signature ViVi Editing Assists (ViVi3/ViVi4 Base)

### 7.1 Text Alignment (`align.rs` / ViVi3/ViVi4 Base)
- **Command**: `:align <target>` (e.g., `:align =`, `:align :`, `:align //`)
- Aligns columns vertically across selected lines (or whole buffer) on the first occurrence of `target`.
- Preserves unmatched lines and computes visual character display width for precise padding.

### 7.2 Renumbering (`renumber.rs` / ViVi3/ViVi4 Base)
- **Command**: `:renumber [start] [step]` / `:renum [start] [step]` (default: 1, 1)
- Identifies numbered lists (`1.`, `2)`, `(1)`, `[1]`) and renumbers sequences sequentially while retaining existing indent depths and delimiters.

### 7.3 Batch Head/Tail String Insertion (`line_edit.rs` / ViVi4 Base)
- **Commands**: `:insbeg <str>`, `:insend <str>`, `:begend <beg> <end>`
- Inserts prefixes (after indentation, skipping blanks) and suffixes across lines simultaneously.

### 7.4 Expression Substitute (`expr_subst.rs` / ViVi3/ViVi4 Compatible)
- **Commands**: `:s/pattern/expression/e`, `:%s/pattern/expression/e`
- Dynamically parses and evaluates replacement strings as arithmetic or scripting expressions:
  - Arithmetic operators: `+`, `-`, `*`, `/`, `%` with parenthesized grouping `(...)`.
  - Built-in variables:
    - `$0`: Entire matched string.
    - `$1` - `$9`: Regular expression capture groups (automatically parsed as numbers when applicable).
    - `$i` / `$n`: Sequential counter automatically incremented on each replacement match (1, 2, ...).
    - `$line`: Physical 1-based line number of the match.
  - String concatenation: String literals (`"..."`, `'...'`) joined with numbers via `+`.

---

## 8. High-Speed Input & Macro Assistance (ViVi3/ViVi4 Base)

### 8.1 Dynamic Word Completion (dabbrev / `Ctrl-l`, `Ctrl-m` / ViVi3/ViVi4 Base)
- Scans current buffer backward and forward to cyclically complete words matching typed prefix.

### 8.2 Static Abbreviation Expansion (abbrev / `Ctrl-;`, `Alt-;`, `F4`, `:abbrev` / ViVi3/ViVi4 Base)
- Expands short identifiers (`fn`, `struct`, `hw`) into full code snippets.
- Supports `:abbrev <key> <val>` registration and external dictionary text files.

### 8.3 Dynamic Macro (Masui Repeat / `Alt-m`, `Ctrl-Alt-m`, `:dmacro` / ViVi3/ViVi4 Base)
- Automatically detects recurring keystroke patterns (XX) in recent typing history without prior manual recording.
- Replays the detected editing action immediately upon pressing `Alt-m`.

### 8.4 Lexical Edit Prediction (LexEdit / `Ctrl-j`, `:lexedit` / ViVi4 Base)
- Records word-level substitutions and infers subsequent edits on analogous symbols using prefix/suffix rules.

### 8.5 Zen-Coding (Emmet) Expansion (`Ctrl-,`, `Alt-,`, `:zen` / ViVi4 Base)
- Expands shorthand HTML tags (`table>tr>td*3`, `div#main.row`) into nested, formatted HTML trees.

### 8.6 Keyboard Macro Record & Playback (`Ctrl-Alt-r`, `Ctrl-Alt-p`, `F9`, `F10`, `:macro` / OpenViVi & ViVi Base)
- Records keystrokes across Normal, Insert, and Command modes; replays them instantly.
- Interoperable with Vi register macros (`qa` ... `q`, `@a`).

---

## 9. AI Integration Architecture (`:ai` / vivivi Original)

- **Zero-Latency Principle**: Non-blocking asynchronous worker engine ensuring zero typing latency.
- **Local-First & Pluggable**: Native Ollama / llama.cpp support with cloud API hooks (Gemini, Claude, OpenAI).
- **Commands**: `:ai <instruction>` for in-place text transformation; `:ai commit` for conventional commit message generation.
- **Reference**: Detailed design in [`docs/ja/AI_INTEGRATION_DESIGN.md`](../ja/AI_INTEGRATION_DESIGN.md).

---

## 10. ViVi-Exclusive Vi Command Extensions & Navigation (ViVi3/ViVi4 Compatible)

### 10.1 fFtT Full-width Character Matching (`fftt.rs` / ViVi3/ViVi4 Compatible)
- **Commands**: `f<char>`, `F<char>`, `t<char>`, `T<char>`, `;`, `,`
- Typing ASCII characters (alphanumeric, brackets `()`, `[]`, `{}`, punctuation `:` , `!`) automatically matches both half-width and full-width Japanese equivalents (`（）`, `［］`, `｛｝`, `：`, `！`).
- Supports operator motions such as `df)` or `ct]`.

### 10.2 Word Forward/Backward Search & Prefix/Suffix Match (Common / OpenViVi Compatible)
- **Commands**: `*`, `#`, `g*`, `g#`, `g<`, `g=`
- `*` / `#`: Exact word match (`\bword\b`) under cursor forward / backward.
- `g*` / `g#`: Partial word match without word boundary forward / backward.
- `g<`: Prefix match on word under cursor forward.
- `g=`: Suffix match on word under cursor forward.

### 10.3 Numeric / Alphabet Increment & Decrement & Boolean Toggle (ViVi3/ViVi4 Compatible)
- **Commands**: `#+`, `##`, `#-`, `#!`
- `#+` / `##`: Increment number under cursor (`+1`) or advance alphabet (`a` $\to$ `b`, `z` $\to$ `a`).
- `#-`: Decrement number under cursor (`-1`) or reverse alphabet (`b` $\to$ `a`, `a` $\to$ `z`).
- `#!`: Toggle boolean identifier under cursor (`true` ⇄ `false`, `True` ⇄ `False`, `yes` ⇄ `no`, `on` ⇄ `off`).

### 10.4 Last Edit Location / Line Jump & Line Replication (ViVi3/ViVi4 Compatible)
- **Commands**: `@`, `'@`, `` `@ ``, `=<char>`
- `@`: Instantly jump back to the exact character position of the most recent text modification.
- `'@` / `` `@ ``: Jump to the beginning of the line where the most recent edit occurred.
- `=<char>`: Replicate characters from the line above starting at the current column up to `<char>` (or newline).

### 10.5 Global Marks (ViVi3/ViVi4 Compatible)
- **Commands**: `ma` - `mz`, `mA` - `mZ`, `'a`, `` `a ``, `:marks`
- `ma` - `mz`: Set local buffer mark.
- `mA` - `mZ`: Set global workspace mark preserving file path.
- `'a` / `` `a ``: Jump to mark coordinate.
- `:marks`: Display list of active marks in status bar.

### 10.6 Tag Navigation & Jump Stack (Common / OpenViVi Compatible)
- **Commands**: `Ctrl-]`, `Ctrl-t`, `Ctrl-[`, `:tag <name>`, `:tags`
- `Ctrl-]`: Jump to definition of identifier under cursor via `tags` file with syntax AST outline fallback.
- `Ctrl-t` / `Ctrl-[`: Pop tag stack and return to previous jump coordinate.
- `:tags`: Display list of tag jump history stack.

---

## 11. Tool Features & File Management Specification (ViVi3/ViVi4 Compatible)

### 11.1 Persistent Undo (`undo/`, `buffer/` / Gvim Base & vivivi Original)
- **Overview**: Preserves full undo/redo transaction history across editor sessions or file reloads.
- **Storage Location**: `.<filename>.undofile` in the same directory as the target file.
- **Format**: Lightweight, zero-dependency plain-text format with escape sequence handling (`INSERT <pos> <text>`, `DELETE <pos> <text>`, `BLOCK_START`, `BLOCK_END`).
- **Triggers**:
  - Automatically saved upon file write (`:w`).
  - Automatically discovered and loaded upon file open.
  - Manual commands: `:undofile save [path]`, `:undofile load [path]`.

### 11.2 Text Difference & Revision History (`diff.rs`, `difflog.rs` / ViVi3/ViVi4 Base)
- **Diff Engine (`diff.rs`)**:
  - High-accuracy line diff based on Longest Common Subsequence (LCS) algorithm.
  - **Prefix / Suffix Pre-Stripping Optimization**: Pre-strips common leading and trailing identical lines in $O(N)$ time, isolating the LCS dynamic programming matrix strictly to modified blocks and dramatically accelerating large-file comparisons.
  - **Cell Count Safety Guard**: Guards against out-of-memory (OOM) by imposing a 1,000,000-cell ceiling on the LCS matrix (`lines1 * lines2`).
  - Unified Diff generation (`create_unified_diff`) and patch application (`apply_unified_patch`).
  - Synchronized side-by-side line correspondence mapping (`create_side_by_side`).
- **Revision Backup (`difflog.rs`)**:
  - **Storage Location**: `.<filename>.difflog`.
  - Records diffs and UNIX timestamps on each file save.
  - **Commands**:
    - `:difflog`: List all backup revisions with timestamps and line delta counts.
    - `:difflog restore <generation>`: Sequentially apply patches from initial revision to completely restore past file state.
    - `:blame`: Trace per-line last-modified revisions and timestamps (lightweight blame). Overhauled unified diff patch-added line (`+`) tracking logic to compensate for line offset shifts accurately.

### 11.3 Template Auto-Loading (`template.rs` / ViVi3/ViVi4 Base)
- **Specification**:
  - When opening a non-existent new file, automatically searches for `.template.<ext>` in the target directory and parent hierarchy.
  - Expands macro variables into initial buffer content:
    - `%FileName%`: Full filename (e.g., `main.rs`)
    - `%FileBase%`: Stem filename without extension (e.g., `main`)
    - `%Ext%`: File extension (e.g., `rs`)
    - `%Date%`: Current date (`YYYY-MM-DD`)
    - `%Time%`: Current time (`HH:MM:SS`)
    - `%UserName%`: System login username
    - `%Cursor%`: Initial cursor position after loading

### 11.4 In-Code ToDo Extractor (`todo.rs` / ViVi4 Base)
- **Commands**: `:todo [dir]`, `:undone [dir]`
- **Specification**:
  - Recursively scans the current buffer or target directory for tags (`TODO`, `FIXME`, `BUG`, `UNDONE`, `HACK`, `NOTE`, `XXX`).
  - Outputs a structured list (filename, line number, tag, description) accessible via QuickFix navigation.

### 11.5 Code Folding (`folding.rs` / ViVi3/ViVi4 Base)
- **Specification**:
  - Analyzes indentation hierarchy (2/4 spaces or tabs) to detect parent and nested block boundaries.
  - Collapses child blocks and replaces them with summary preview lines (`... (+N lines)`).
- **Commands & Keybindings**:
  - `zc`: Close fold under cursor.
  - `zo`: Open fold under cursor.
  - `za`: Toggle fold under cursor.
  - `zM`: Close all folds across entire buffer.
  - `zR`: Open all folds across entire buffer.
  - `z<lvl>`: Fold all blocks deeper than specified indentation level `<lvl>`.
  - `:fold <toggle|close|open|all|none>`

### 11.6 Fast Project Grep Search (`grep.rs` / OpenViVi & ViVi Base)
- **Commands**: `:grep <pattern> [dir]`, `:cnext` / `:cn`, `:cprev` / `:cp`
- **Specification**:
  - Scans project text files using regex patterns with single-open reads and parallel worker search (16+ files).
  - Automatically skips binary files (NUL byte in first 1 KiB) and dot-prefixed hidden entries, plus user-configurable exclusions via `[tools].grep_exclude_patterns` (default: `["target", "node_modules", "build", "dist"]`, supporting `*` / `?` wildcards and relative paths) and the sidebar exclude field.
  - Highlights matched keywords in the sidebar results via `LayoutJob` (adjusting for `trim()` leading whitespace) and syncs the query (including `(?i)` when case-insensitive) with editor `hlsearch` on jump.
  - Maintains an active search session navigable via `:cnext` / `:cprev`.

### 11.7 2-Pane Directory Browser (Filer / `filer.rs` / ViVi3/ViVi4 Base)
- **Commands**: `:filer [path]`
- **Specification**:
  - Dual independent directory navigation panes.
  - **Identical Path Safeguard & Cross-Device Move Fallback**: Prevents file destruction when attempting to copy to identical paths. Safely falls back to copy-and-delete when moving across different volumes/mounts encountering `EXDEV` errors.
  - **Key Controls**:
    - `Tab`: Switch focus between left and right panes.
    - `j` / `k`: Move selection cursor.
    - `Enter`: Open directory (or `..` to go up) / open selected file in editor.
    - `Space`: Multi-item selection toggle.
    - `c`: Copy selected items to target directory in opposite pane.
    - `m`: Move selected items to target directory in opposite pane.
    - `d`: Delete selected items.

### 11.8 Project Management & Batch Tags Generation (`project.rs` / ViVi3/ViVi4 Base)
- **Commands**: `:maketags [dir]`
- **Specification**:
  - Traverses workspace files, performs AST symbol parsing (functions, structs, traits, modules), and outputs ctags-compatible `tags` files.
  - Accurately captures visibility and async modifiers such as `async fn`, `pub(crate) fn`, and `pub(super) fn`.

### 11.9 Print Preview & Standalone PDF Export (`print.rs` / ViVi3/ViVi4 Base & vivivi Original)
- **Commands**: `:preview [width]` / `:print [width]`, `:pdf [path]`
- **Specification**:
  - **Print Preview**: Standard A4 pagination (60 lines/page, 40–240 columns with default 80, line numbers, header with filename, footer with page numbers). Rendered in TUI/GUI modals with vertical/horizontal scroll (`j`/`k`, `d`/`u`, `g`/`G`), live width adjustment (`-`/`+`, `[`/`]`, and GUI numeric/preset controls), and `p` for PDF export. Includes safety guards against infinite pagination loops and OOM when `lines_per_page <= 4`.
  - **Direct PDF Export**: Zero-dependency standalone PDF 1.4 binary generator (Courier Type 1 font, page stream operators, xref table) written in pure Rust, respecting the configured preview column width.

---

## 12. TUI/UX Editing & Visual Assistance Specifications (OpenViVi Base / vivivi Original)

### 12.1 Line Change Markers in Gutter (`gutter.rs` / OpenViVi Base)
- **Overview**: An OpenViVi visual editing aid that highlights modified lines in real-time within the leftmost gutter column (line number margin).
- **Marker Types**:
  - **Modified (Unsaved / Yellow `▌`)**: Lines where text has been inserted, replaced, or deleted since the last save (or file load).
  - **Saved (Green `▌`)**: Lines that were modified during the session but subsequently saved to disk via `:w`.
  - **Unchanged (None)**: Lines unchanged since file load.
- **Algorithm**:
  - Tracks line-level modifications through `TextBuffer` Undo stack states and `save_point` snapshots.

### 12.2 Recent Files & Favorite Files (`recent.rs` / OpenViVi Base)
- **Overview**: Persistent tracking of recently accessed files and customizable favorites.
- **Storage**: `%USERPROFILE%\.vivivi\recent_files.json`.
- **Keys & Commands**:
  - `F7` / `:recent`: Popup modal dialog for selecting recent files.
  - `:fav`: Popup list of favorite files.
  - `:fav add [path]`: Add current buffer or target path to favorites.
  - `:fav del [path]`: Remove from favorites.
- **Dialog Navigation**:
  - `j` / `k` (or `↑` / `↓`): Navigate list.
  - `Enter`: Open selected file in active buffer.
  - `Esc` / `q`: Close modal dialog.

### 12.3 Invisible / Whitespace Character Visualization (`invisible.rs` / Gvim Base & vivivi Original)
- **Overview**: Prevents indentation errors and full-width Japanese space confusion during code editing.
- **Commands**:
  - `:set list`: Enable invisible character rendering.
  - `:set nolist`: Disable invisible character rendering (default).
  - `:set list!`: Toggle rendering.
- **Glyph Specifications**:
  - **Full-width space (U+3000)**: Rendered preserving exact 2-column fullwidth display with refined wine-red background highlight (`Color::Rgb(120, 35, 35)`) avoiding ambiguous-width glyph shrinkage.
  - **Tab character (`\t`)**: Displayed with lead arrow and trailing dashes (e.g. `▸---` for configured `tabstop`). Rendered as cleanly expanded spaces in standard view mode. Supported via Tab key in Insert and Replace modes.
  - **EOL marker**: Displayed as a dollar sign (`$`) or return symbol.
  - **Trailing spaces**: Highlighted with warning colors or underline.

### 12.4 Search Match Highlighting (ViVi & Gvim Base)
- **Overview**: Real-time visual highlight for all pattern matches in the visible viewport when searching with `/` or `?`.
- **Navigation & Controls**:
  - `n` / `N`: Jump to next / previous match.
  - `:noh`, `:nohl`, `:nohlsearch`: Clear active search highlights.
  - `:set hls` / `:set hlsearch`: Search highlights permanently ON.
  - `:set nohls` / `:set nohlsearch`: Search highlights permanently OFF.

### 12.5 Mode-Synchronized Terminal Cursor Shapes (vivivi Original)
- **Overview**: Dynamically changes the terminal cursor shape using standard DECSCUSR ANSI escape sequences matching the active Vi mode.
- **Modes and Shapes**:
  - **Normal / Visual Mode**: Steady Block cursor (`\x1b[2 q` / █)
  - **Insert Mode**: Steady Bar / Beam cursor (`\x1b[6 q` / ▎)
  - **Replace Mode**: Steady Underline cursor (`\x1b[4 q` /   )

---

## 13. Testing & Documentation Conventions (vivivi Original)

### 13.1 Testing Architecture (`tests/` vs `src/` / vivivi Original)
- **Public API Integration Tests (`tests/*.rs`)**:
  - Black-box verification from external crate perspective using only `pub` APIs.
  - Validates cross-module interactions, realistic multi-step workflows, and end-to-end scenarios.
- **Internal Unit Tests (`src/**/tests.rs` or `mod tests`)**:
  - White-box verification focused purely on private/internal helper logic, edge cases, and internal state invariants.
  - Prevents production source file bloat by migrating public API tests to `tests/`.

### 13.2 Rustdoc Documentation Standard (vivivi Original)
- **Natural Language Descriptions**: Comprehensive Japanese explanations covering context, invariants, and side effects rather than trivial signature restatements.
- **Mandatory Sections**:
  1. **One-line summary**: Purpose of the type or function.
  2. **Detailed explanation**: Invariants, prerequisites, related types ([`Type`]).
  3. **# Errors**: Conditions under which `Result::Err` is returned.
  4. **# Panics**: Boundary or invalid input conditions triggering panic.
  5. **# Examples**: Verifiable, copy-pasteable minimal examples tested by `cargo test --doc`.

---

## 14. Advanced Power Tools & Hardening Specifications (OpenViVi/ViVi Base / vivivi Original)

### 14.1 Multi-Tab Buffer Management (`TabPage`, Tab Bar UI / OpenViVi & ViVi Base)
- **Data Structure**: `TabPage` encapsulates per-tab active buffer ID, recursive window tree (`WindowTreeNode`), cursor position, and scroll offsets.
- **Tab Bar UI**: Automatically drawn at the top line when tab count $\ge 2$. Active tab is highlighted; unsaved modified buffers display a `[+]` badge.
- **State Synchronization**: `sync_active_tab_state` persists active editor states to the tab before switching, and `load_tab_state` restores target tab states, ensuring complete isolation across tabs.
- **Keybindings & Commands**: `gt`, `gT`, `[count]gt`, `:tabnew [file]`, `:tabclose`, `:tabnext`, `:tabprev`, `:tabonly`.
- **Quit Command Separation (`:q` vs `:qa` / `:wqa`)**:
  - `:q` / `:q!` / `:wq` / `:wq!` / `:x` / `:x!` closes only the current tab when multiple tabs are open, and exits the application when on the last remaining tab.
  - `:qa` / `:qall` / `:qa!` / `:qall!` / `:wqa` / `:wqall` / `:xa` / `:xall` closes all tabs and exits the application.
- **Multi-File CLI Startup**:
  - `vivivi [OPTIONS] [FILE...]` and `vivivi-gui [OPTIONS] [FILE...]` open each specified file in its own tab and activate the first tab. Passing `-R` applies read-only mode to all opened tabs.

### 14.2 Visual Block Column Operations (`VisualBlock` / OpenViVi & ViVi Base)
- **Column-wise Manipulation**: Operates on rectangular regions across multiple lines selected via `Ctrl-v`.
- **Prepend (`I`) & Append (`A`)**: Batch text insertion at the left or right column boundary across all selected lines. Short lines are auto-padded with spaces.
- **Replace (`c`) & Fill (`r`)**: Column replacement with arbitrary text or uniform fill with a single character.
- **Delete (`d`, `x`)**: Columnar deletion shifting trailing characters leftward uniformly.

### 14.3 Configuration File & Customization (`config.toml` / vivivi Original)
- **Location**: `%USERPROFILE%\.vivivi\config.toml` (or `~/.vivivi/config.toml`).
- **Configuration Schema (6 Core Categories)**:
  - `[general]`: `default_encoding`, `default_fileformat`, `clipboard`, `crash_recovery`, `check_update`
  - `[appearance]`: `theme`, `line_number`, `relative_number`, `wrap`, `gutter_markers`, `[appearance.gui]` (`show_minimap`, `minimap_width`, `icon_theme` [9 themes], `enable_gravity_drop`, `reactive_idle_sleep`, `cursor_shape`, `cursor_corner_radius`, `ime_auto_restore`, `show_tips_on_startup`, etc.)
  - `[invisibles]`: `enabled`, `zenkaku_space`, `space`, `tab`, `eol`
  - `[editing]`: `tab_width`, `expand_tab`, `keisen_protect`, `match_paren`, `dabbrev_ignorecase`, `ignorecase`, `smartcase`, `trim_on_save`
  - `[tools]`: `grep_ignore_dirs`, `difflog_enabled`, `persistent_undo`, `template_dir`
  - `[keymap.normal]`, `[keymap.insert]`, `[keymap.visual]`: Custom key remapping tables
- **Dynamic Reload & Set**: `:source` (or `:so`, `:config`) reloads settings from disk on the fly, and `:mkvivivirc` (`:wconfig`) explicitly persists in-memory changes. Runtime toggling via `:set` / `:se` for line numbers (`:se nu` / `:se nonu`), line wrapping (`:se wrap` / `:se nowrap`), tabstop, clipboard, etc., with `?` status queries.

### 14.4 Encoding Auto-Detection, Reload & Line Ending Format Specifications (OpenViVi & ViVi Base)
- **Ultra-Fast Early Encoding Detection (`detect_encoding`)**:
  - **BOM Early Return**: Identifies UTF-8 BOM (`EF BB BF`), UTF-16LE (`FF FE`), and UTF-16BE (`FE FF`) on initial bytes.
  - **UTF-8 Validity Verification**: Leverages SIMD-accelerated `std::str::from_utf8`. Valid UTF-8 resolves immediately.
  - **Shift_JIS Deterministic Early Return (1st Character)**:
    - 1st byte in `0x81..=0x9F` (hiragana `0x82`, katakana `0x83`, JIS level 1 kanji) immediately resolves to Shift_JIS.
    - 2nd byte in `0x40..=0x7E` (katakana "Te" `83 65`, 0x5C characters like "Hyou" `95 5C`) strictly cannot exist in EUC-JP/UTF-8 multi-byte trails, immediately resolving to Shift_JIS.
  - **EUC-JP Deterministic Early Return**: Identifies EUC-JP hiragana (`0xA4` + `0xA1..=0xF3`) and katakana (`0xA5` + `0xA1..=0xF6`) on first appearance.
- **Line Ending 3-Line Early Detection (`detect_newline`)**:
  - Immediately resolves when 3 consecutive identical line endings (CRLF, LF, CR) appear, skipping buffer scan.
  - Falls back to 8KB sampling for mixed endings, defaulting to LF for single-line inputs.
- **Explicit Encoding Reopening (`:e ++enc=<enc>`)**: Bypass auto-detection and force reload buffer using `utf-8`, `sjis`, or `euc-jp`.
- **Target Save Encoding (`:set fenc=<enc>`)**: Specify destination encoding on next save.
- **Line Ending Format (`:set ff=unix|dos|mac`)**: Convert newline convention between LF, CRLF, and CR on save (`:set ff?` queries format).

### 14.5 Crash Recovery & Auto-Save Swap Files (.swp / OpenViVi & ViVi Base)
- **Swap Creation**: Creates hidden `.<filename>.swp` in the same directory for modified buffers.
- **Periodic Checkpoints**: Automatically writes buffer snapshots every 20 keystrokes and on `Esc` (return to Normal mode).
- **Recovery Workflow**: Detects uncleaned swap files on startup, emits status warning, and restores buffer content via `:recover` (`:swap` inspects metadata).
- **Safe Cleanup**: Swap files are automatically deleted upon successful `:w` save or clean exit.

### 14.6 System Clipboard Integration (OpenViVi & ViVi Base)
- **Trait Abstraction**: UI-independent `ClipboardProvider` trait defined in `vivivi-vi`.
- **Provider Implementation**: `SystemClipboard` leveraging `arboard` in `vivivi-app`.
- **Register Binding**: Transparent synchronization between `"+` / `"*` registers and the OS system clipboard. Unnamed register sync available via `:set clipboard=unnamed`.

### 14.7 Syntax Highlighting Expansion (20 Languages / 18 Tree-sitter Languages / vivivi Original)
- **Supported Languages (20 total)**: Rust, C/C++, Python, JavaScript/TypeScript, JSON, Markdown, SQL, PL/SQL, Java, HTML, Bash, Go, Ruby, TOML, PowerShell, YAML, XML, Windows Batch (`.bat`, `.cmd`), Hosts (`hosts`, `*.hosts`), and Cron (`crontab`, `crontab.*`, `*.cron`, `*.crontab`, `/etc/cron.d/*`). Manual `:set ft=<lang>` switching supports all languages including `java`, `plsql`, `hosts`, and `cron`.
- **Tree-sitter AST Highlighting (18 languages)**: All 18 programming/markup/config languages (excluding Hosts and Cron) use AST-based syntax highlighting, smart selection, and incremental diff parsing (`parse_incremental`).
- **Dedicated Tokenizers & Status Bar**: Dedicated line tokenizers for Hosts (IP, canonical hostname, aliases, comments) and Cron (comments, env assignments, `@daily` specials, 5-field schedules, command portions), with automatic status bar language badges.

---

## 15. Native Desktop GUI Architecture Specifications (`vivivi-gui` / OpenViVi Base / vivivi Original)

### 15.1 Shared Headless Library Foundation (`vivivi-app` `[lib]` / vivivi Original)
- **Decoupled Core**: `vivivi-app` is structured as both a shared library (`vivivi_app`) and the TUI binary (`vivivi`), exposing the complete editor session state ([`App`]), multi-tab pages ([`TabPage`]), recursive split window tree ([`WindowTreeNode`]), configuration ([`EditorConfig`]), and key/Ex command dispatchers independent of the rendering backend.
- **Frontend-Agnostic Primitives**: Abstracts terminal types into [`LogicalRect`] and [`AppKeyEvent`], enabling 100% shared window geometry navigation (`Ctrl-W h/j/k/l`) and Vi state transitions across TUI and GUI.

### 15.2 Visual Theme & Font Loader (`theme.rs`, `fonts.rs` / vivivi Original)
- **Tokyo Night 3-Tier Contrast Visuals**:
  - Avoids harsh pitch black (`#000000`) in favor of a 3-tier dark palette: Editor Canvas (`#1A1B26`), Side Panels & Command Line (`#16161E`), and Statusline & Active Tab (`#292E42`).
  - Eliminates noisy widget borders (`Stroke::NONE`) and applies uniform `2.0px` flat-design corner rounding (editor cursor rounding is independently configurable via `cursor_corner_radius`, defaulting to `0.0px`).
- **PlemolJP Priority Font Loader**:
  - Scans executable-relative `fonts/`, working directory `fonts/`, user font directory (`%LOCALAPPDATA%\Microsoft\Windows\Fonts`), and system fonts (`C:\Windows\Fonts`) to load `PlemolJP` first, with multi-stage fallback to `BIZ UD Gothic`, `Consolas`, and `Meiryo` for a strict 2:1 CJK/ASCII monospaced grid.

### 15.3 4-Pane Layout & Custom `ui.painter()` Rendering (`app/panels/`, `app/canvas/` / OpenViVi Base & vivivi Original)
- **4-Pane Workspace**:
  1. `TopBottomPanel::top`: Menu bar (File / Edit / View / Mode / Tools / Help) and interactive multi-tab bar (`+` new tab button & tab switching).
  2. `SidePanel::left`: Collapsible left sidebar switching between `Files` (Zed-style indented & collapsible File Explorer with isolated wheel scrolling, `..` parent traversal & directory navigation), `Search` (asynchronous Grep search), `Outline` (symbol tree with one-click line jump), and `Git` (read-only changed-file list with red/green quick Diff preview).
  3. `TopBottomPanel::bottom`: 2-row footer comprising the status bar (mode badge, Keisen/CSV/Macro indicators, encoding/newline badges, line/col coordinates) and the bottom Ex command / Migemo search line.
  4. `CentralPanel`: Nested split editor views computed via `WindowTreeNode::compute_logical_rects` (with independent per-pane wheel scrolling) alongside a right-side Minimap with Viewport Culling and height-proportional click/drag scrolling.
- **Custom Grid Painting & Inline Japanese IME Integration**:
  - Completely bypasses `egui::TextEdit`; captures `Event::Key`, `Event::Text`, and `Event::Ime(Preedit/Commit)` via `ctx.input` and feeds the shared `App` core directly.
  - Guards IME composition keys (`Backspace`, `Enter`, `Escape`, arrow keys) while `ime_preedit` is non-empty so OS IME candidate selection never corrupts the buffer.
  - Uses `ui.painter()` to render visible line numbers, gutter change markers (yellow unsaved / green saved), code folding placeholders, CSV column alignment, invisible characters & full-width space highlights, matching parentheses, visual selections, search matches, and underlined inline IME preedit text.
  - Draws mode-aware or explicitly configured cursors (`CursorShape`: `auto`/`block`/`beam`/`underline`) with adjustable corner radius (`cursor_corner_radius`, default `0.0px`) and updates `ctx.output_mut(|o| o.ime = ...)` every frame with the exact screen cursor rectangle.

### 15.4 Gravity-Drop Deletion Animation & 0% CPU Hybrid Control (`particles.rs` / OpenViVi Base)
- **2D Physics Particles (`ParticleManager`)**:
  - Detects character and line deletions (`x`, `dd`, `dw`, `Backspace`), spawning `Particle` instances at the deleted glyph screen coordinates with initial scatter velocity, `720.0 px/s²` gravity, and a `0.5s` fade-out lifetime.
- **0% CPU Reactive Idle Loop**:
  - Calls `ctx.request_repaint()` strictly while `particles.is_active()` is `true`. Once all particles fade out after 0.5 seconds, repaint requests cease and `egui` returns to reactive event-waiting mode (`0% CPU` usage while idle).

### 15.5 Rendering Performance Optimizations, Caching & GUI Robustness (vivivi Original)
- **Syntax Token Line Cache (`token_cache`)**:
  - Eliminates redundant syntax tokenization per frame by introducing a per-line cache indexed by line number and text hash, minimizing rendering latency during typing.
- **Zero-Allocation Painter Buffer Reuse**:
  - Reuses vertex and highlight glyph vectors across render passes with `clear()` rather than deallocating and reallocating heap memory every frame.
- **Input & Interaction Robustness**:
  - **Full-Width, Tab & Horizontal Scroll-Aware Char Indexing**: Employs hit-testing that precisely maps mouse click columns to buffer character indices accounting for CJK full-width glyphs (width 2), tab expansions (`\t`), and horizontal scroll offsets.
  - **Unsaved Changes Safeguard (E37)**: Intercepts close button events on inactive tabs as well as OS window close requests with unsaved prompts.
  - **Modal Navigation Priority**: Blocks underlying editor key pass-through during modal dialog presentations, strictly prioritizing modal navigation (selection, scrolling, Escape).

---

## 16. Configuration Infrastructure, Themes & Modal Settings Specifications (vivivi Original)

### 16.1 External TOML Themes & 13 Built-in Presets (`theme.rs` / vivivi Original)
- **Theme Data Model (`Theme`, `ThemeColor`)**:
  - Defines a 24-bit RGB TrueColor color model managing color properties across editor canvas, sidebars, statusline, line numbers, cursor, and lexical syntax tokens (keywords, types, strings, numbers, comments, symbols).
- **13 Standard Presets**:
  - `TokyoNight` (`tokyo-night`): High-contrast dark theme based on modern navy blue with cyan and magenta accents.
  - `OpenViVi` (`openvivi`): Classic dark theme paying homage to OpenViVi (Qt).
  - `ViViClassic` (`vivi-classic`): Vintage retro styling inspired by Windows 9x/2000 era ViVi3/4.
  - `ViviviDark` (`vivivi-dark`): Clean, eye-friendly neutral dark theme.
  - `ViviviLight` (`vivivi-light`): High-visibility daylight light theme.
  - `ZedOneDark` (`zed-one-dark`): Modern balanced dark theme inspired by the Zed editor.
  - `ZedOneLight` (`zed-one-light`): Clean, legible light theme inspired by the Zed editor.
  - `Desert` (`desert`): Classic gVim sandy warm dark theme.
  - `GruvboxDark` (`gruvbox-dark` / `gruvbox`): Retro warm earth-tone dark theme.
  - `Molokai` (`molokai`): High-contrast vivid classic dark theme.
  - `SolarizedLight` (`solarized-light`): Eye-friendly cream-background classic light theme.
  - `Nord` (`nord`): Crisp Nordic blue-gray cool dark theme.
  - `CatppuccinMocha` (`catppuccin-mocha` / `catppuccin`): Modern, gentle pastel dark theme.
- **TOML Decoupling & Bootstrap**:
  - Dynamically loads themes from `%USERPROFILE%\.vivivi\themes\<name>.toml`.
  - Automatically deploys bundled standard themes into `%USERPROFILE%\.vivivi\themes\` upon first run.
  - Supports live switching via `:colorscheme <name>` (or `:colo <name>`) and GUI/TUI settings dialogs.

### 16.2 6-Category Configuration Schema & Ephemeral Mutation Rule (`config/`, `settings.rs` / vivivi Original)
- **6 Core Categories (`AppConfig`)**:
  1. `[general]`: System clipboard integration, auto-save interval, and update check settings.
  2. `[appearance]`: Color theme, line numbers, relative numbers, line wrap, minimap, particle drops, and gutter markers.
  3. `[invisibles]`: Full-width space highlights, tab symbols, newline glyphs, and trailing space markers.
  4. `[editing]`: Tab stop width, soft tabs, auto-indent, and keisen border protection mode.
  5. `[tools]`: External Grep engine, diff comparison, DiffLog backups, and template expansion.
  6. `[keymap]`: Custom key remapping dictionaries for Normal, Insert, and Visual modes.
- **In-Memory Ephemeral Mutation Rule**:
  - Ex commands like `:set` and `:colorscheme` only mutate active in-memory settings without automatically overwriting `config.toml` on disk.
  - To persist the active in-memory configuration to disk, users explicitly run **`:mkvivivirc [path]`** (or `:wconfig`).
  - To reload configuration live from disk, users run **`:source [path]`** (or `:so`).

### 16.3 Coexistence of Windows-Style Editing and Modal Vi Commands (`windows_keys.rs` / vivivi Original)
- **Hybrid Input Handling**:
  - `Shift + Arrow keys (←/→/↑/↓)`: Anchors at cursor and seamlessly initiates Visual mode, expanding/shrinking selection intuitively across all modes.
  - `Ctrl+C`: Copies (yanks) visual selection to OS clipboard and safely resets to Normal mode.
  - `Ctrl+X`: Cuts visual selection to OS clipboard.
  - `Ctrl+V`: Pastes clipboard content in Insert mode and Windows preset.
  - `Ctrl+A`: Selects entire buffer in Visual Line mode.
  - `Ctrl+Z` / `Ctrl+Y`: Undo and Redo across Insert and Normal modes.
  - `Ctrl+S`: Instant buffer write (`:w`).

### 16.4 Selected Text Execution, Process Piping & Execution Dialog (`process.rs`, `tools/` / ViVi4 Base & vivivi Original)
- **Partial Execution & Process Piping**:
  - `App::execute_selected_text()` / `App::pipe_selected_text()`: Passes selected text directly to the OS shell (`cmd /C` or `sh -c`) for execution, or pipes selection to an external process via stdin, replacing or inserting stdout into the buffer.
- **Ex Command Integration**:
  - `:!<command>`: Executes command; feeds active visual selection as stdin when selected.
  - `:w !<command>`: Pipes buffer content or visual selection into external command stdin.
  - `:r !<command>` / `:read !<command>`: Executes external command and reads its stdout directly into the buffer immediately below the cursor line (or specified line). Fully undoable via a single transaction block.
  - `:[range]!<command>` / `:'<,'>!<command>`: Pipes line range or visual selection into external command stdin, replacing the target lines with process stdout (ideal for sorting, formatting, or filtering).
- **External Command Execution Dialog (`cmdExecDlg` / `:cmdexec`, `:cmd`)**:
  - Floating dialog allowing users to enter shell commands interactively, choosing execution mode ("Run only", "Read into buffer `:r !`", or "Filter range `:[range]!`").

### 16.5 GUI / TUI Preferences Dialog Specifications (`settings_dialog/`, `settings.rs` / vivivi Original)
- **GUI Preferences Dialog (`920x640` fixed, left category pane `236px`)**:
  - Dimmed modal backdrop and 100% editor input blocking.
  - 2-pane layout separating the `236px` fixed 6-category sidebar from interactive controls.
  - "Apply" (live preview), "Reset to Defaults", "Cancel" (restore backup), and "Save & Close" buttons.
  - Triggered via menu bar (Edit → Preferences), `Ctrl+,`, or `:preferences`.
- **TUI Preferences Modal (Ratatui Centered `86% x 82%`, max `112x28`)**:
  - Bordered floating modal with wide-character boundary clearing (`clear_modal_area`).
  - 2-column layout; focus switched via `h` / `l` / `Tab`.
  - Navigate with `j` / `k`, toggle options or cycle values with `Space` / `Enter` (live editor reflection).
  - Save to `%USERPROFILE%\.vivivi\config.toml` with `s`, dismiss modal with `Esc` / `q`.

### 16.6 Window State Persistence & Multi-Monitor Off-Screen Safeguard (`window_state.rs` / vivivi Original)
- **State Tracking**: Automatically tracks and persists window position (X, Y), size (width, height), and maximized state to `%USERPROFILE%\.vivivi\cache\window_state.json` upon exit.
- **Off-Screen Safeguard**:
  - Checks intersection with virtual screen rectangles (`SM_XVIRTUALSCREEN`, `SM_CXVIRTUALSCREEN`).
  - If disconnected displays leave the window entirely outside or >80% clipped, safely clamps coordinates to the center of the primary display.

---

## 17. Trailing Whitespace Trimming Specification (`:trim`, ViVi4 Parity)

### 17.1 Overview & Target Characters (ViVi4 Base)
- **Functional Overview**:
  Scans all lines across the buffer (or a designated range / visual selection) and strips trailing whitespace.
- **Target Characters**:
  - Half-width space (`' '`, `\u{0020}`)
  - Tab character (`'\t'`, `\u{0009}`)
  - Full-width space (`'　'`, `\u{3000}`)
- **Trimming Modes & Arguments**:
  - `:trim` or `:%trim`: Trims half-width spaces, tabs, and full-width spaces across the entire buffer.
  - `:trim half`: Trims half-width spaces and tabs only (preserves full-width spaces).
  - `:trim zenkaku`: Trims full-width spaces only.
  - `:'<,'>trim`: Trims within the active visual line range.
  - `:[start],[end]trim`: Trims within the specified line range (e.g., `:10,25trim`).

### 17.2 Transactional Undo & Feedback (OpenViVi Base)
- **Strict Undo Atomicity**:
  All line modifications are contained within a single `UndoMgr` transaction block, allowing an immediate rollback with a single `u` keystroke.
- **Status Feedback**:
  - On modifications: `Trim: {N} line(s) trimmed (total: {Total} lines)`
  - When clean: `Trim: No trailing whitespace detected`

### 17.3 Trim On Save (`trim_on_save` / vivivi Original)
- **Configuration Key**: `AppConfig.editing.trim_on_save` (`[editing]` boolean, default: `false`)
- **Interactive Commands**:
  - `:set trim` or `:set trim_on_save`: Enables automated trimming on buffer write.
  - `:set notrim` or `:set notrim_on_save`: Disables automated trimming on buffer write.
- **Write Integration**: Executing `:w` automatically trims the buffer prior to serialization if `trim_on_save` is enabled, recording the edit in undo history and saving clean text.

---

## 18. Asynchronous Cloud-Resilient Sidebar File Explorer Specification (`async_tree.rs` / ViVi4 Base / vivivi Original)

### 18.1 Cloud Sync & Network Drive Fault Tolerance (vivivi Original)
- **100% Non-Blocking Main UI Thread**:
  Scanning directories across OneDrive, Dropbox, Google Drive, Box, or enterprise SMB/NFS/WebDAV shares offloads `std::fs::read_dir` to background worker threads over `mpsc` channels, preventing main UI thread locks.
- **I/O Timeout & Graceful Degradation**:
  Employs a 2.0s I/O timeout threshold to avoid application freezing. In the event of network disruption or permission denials, renders clean error indicators with quick parent-directory recovery.
- **On-Demand Lazy Loading**:
  Subdirectories are queried asynchronously only upon user expansion, drastically minimizing latency and network traffic.
- **Reparse Point / Cloud Placeholder Protection**:
  Inspects `symlink_metadata` and Windows reparse attributes (`FILE_ATTRIBUTE_REPARSE_POINT`) to avoid triggering unintentional bulk hydration of online-only files.

### 18.2 Keyboard & Command Integration (ViVi4 Base)
- **Sidebar Toggle**:
  - Ex commands `:tree`, `:explore`, `:Explore` or `Ctrl+e` shortcut toggle sidebar visibility seamlessly in both GUI and TUI.
- **Recursive Folder File Counts & Collapse All**:
  - When `[appearance.gui].show_tree_file_count` (default: `true`) is enabled, computes and caches recursive file counts per folder in the background, aborting immediately at 999 files to display `999+` (excluding hidden folders, `target`, `node_modules`, `build`, `dist`, `__pycache__`).
  - A "Collapse All" button (`collapse_all()`) next to the Refresh button collapses all expanded folders in one click.

---

## 19. Project Visualizer Graph Specification (`visualize.rs`, ViVi4 Parity)

### 19.1 Force-Directed Physics Simulation (ViVi4 Base)
- **Overview**:
  Parses project source files (nodes) and dependency relationships (edges: `use crate::...`, `mod ...;`, `#include`, Markdown links), simulating their spatial layout using a 2D physics model on `CentralPanel`.
- **Force Equations**:
  - **Coulomb Repulsion**: Applies inverse-square repulsion $F_{\text{rep}} = k_{\text{rep}} / d^2$ across all node pairs to prevent overlap.
  - **Hooke Attraction (Springs)**: Applies spring attraction $F_{\text{att}} = k_{\text{spring}} \times (d - d_0)$ along dependency edges.
  - **Center Gravity & Damping**: Gentle centripetal pull keeps the graph centered, while velocity damping (0.85) ensures stable convergence.
- **0% Idle CPU Hybrid Loop**:
  Automatically puts physics calculations to sleep and halts `ctx.request_repaint()` once total kinetic energy drops below the convergence threshold.

### 19.2 Visual Encoding & Interactivity (ViVi4 Base & vivivi Original)
- **Node Size (Radius)**: Logarithmic scaling based on file size in bytes (14px to 36px).
- **Node Color**:
  - Edit freshness: Recently modified files glow in high-contrast accent colors (Tokyo Night Cyan / Gold).
  - File extension border encoding (`.rs`, `.c`, `.cpp`, `.h`, `.md`, `.toml`).
- **Interactions**:
  - **Node Dragging**: Dragging a node pins its position dynamically, with neighboring nodes reacting in real-time.
  - **One-Click Jump**: Clicking a node immediately opens the file in a new editor tab and returns to the code view.
  - **Zoom & Pan**: Smooth mouse wheel zooming and right-click canvas panning.
- **Commands**:
  - Toggled via `:visualize`, `:graph`, or menu bar View → Visualize (Project Graph).

---

## 20. Application Icon & Visual Identity Specification (`assets/icons/` / vivivi Original)

### 20.1 Design Concept: "Neo-Triple V" (vivivi Original)
- **Symbol Geometry**:
  - Three sharp chevrons (the letter "V") in an offset, layered neon structure.
  - Symbolizes the project name "vivivi" (V-V-V), ultra-fast editing performance, and multi-layered architecture (tabs, window splits, project graph).
- **Color Palette (Tokyo Night Colors)**:
  - Vibrant cyan (`#7dcfff`), neon purple (`#bb9af7`), and sunset orange (`#ff9e64`) glows.
  - Set against a deep titanium navy background (`#1a1b26`), providing high contrast and clarity even at 16x16 / 32x32 system tray dimensions.

### 20.2 Asset Architecture (`assets/icons/` / vivivi Original)
- `icon.png`: 1024x1024 high-resolution master PNG.
- `icon_{size}x{size}.png`: Standalone PNG files for 16x16, 24x24, 32x32, 48x48, 64x64, 128x128, 256x256, and 512x512.
- `icon.ico`: Multi-size Windows ICO container encapsulating 16x16, 24x24, 32x32, 48x48, 64x64, 128x128, and 256x256 resolutions.
- `icon_256.rgba`: 256x256 raw RGBA binary stream (262,144 bytes) for zero-cost instant runtime GUI window icon mapping.

### 20.3 Integration Specification (vivivi Original)
- **GUI Window & Taskbar (`vivivi-gui`)**:
  - Bound via `egui::ViewportBuilder::with_icon` using 256x256 RGBA data, providing official branding in window headers and OS taskbars.
- **Windows Executable (`.exe`) PE Resource Embedding**:
  - Embedded into Windows binaries using `winres` to display the official icon in Windows Explorer, task managers, and desktop shortcuts.

---

## 21. AntiGravity-Style Auto-Update & Synchronized Pair Binary Swap Specification (`moult-update` / vivivi Original)

### 21.1 Core Architecture & Design Philosophy (vivivi Original)
- **Reusable Independent Crate (`crates/moult-update`)**:
  - Designed as an application-agnostic, standalone library free of `vivivi`-specific domain logic. Directly reusable across any custom Rust applications (CLI/GUI/TUI) via `moult-update = { git = "...", ... }` or path dependencies.
  - Named after the biological process of shedding an exoskeleton ("moult" + "update"), symbolizing an active process shedding its old shell and cleanly emerging as the updated binary.
- **Seamless AntiGravity Experience**:
  - Background asynchronous version checking upon launch without intrusive popups.
  - Silent streaming download & SHA-256 integrity validation without blocking the editor UI thread.
  - Instant in-place binary swap & restart upon one click or `:restart` command.
- **Synchronized Pair Binary Updates**:
  - Distributes a unified archive (`vivivi-windows-x86_64.zip`) containing both `vivivi-gui.exe` (GUI) and `vivivi.exe` (TUI).
  - Updating from either frontend atomically upgrades both executables simultaneously, eliminating version drift across the CLI and GUI tools.

### 21.2 Network & Verification Architecture (`moult_update::check`, `moult_update::download` / vivivi Original)
- **Lightweight HTTP Client (`ureq`)**:
  - Avoids heavyweight asynchronous runtimes (tokio) by using minimal synchronous `ureq` running inside dedicated background worker threads (`std::thread::Builder`).
  - Checks GitHub Releases API (`/releases/latest`, or `/releases?per_page=10` when prereleases are enabled) and compares `tag_name` with `CARGO_PKG_VERSION` via `semver`.
  - Rate-limit protection via configurable TTL caching (`config.general.update_check_interval_hours`, default 24h), `ETag` / `If-None-Match` (`304 Not Modified` reuse), transient network retries, and settings (`config.general.check_update` / `update_prerelease` / `skipped_update_version`).
- **Integrity Verification (`sha2`, `zip`) & Cancellation**:
  - Enforces **mandatory SHA-256 checksum verification by default (fail-closed)**; missing, unreachable, or mismatched `.sha256` assets abort extraction.
  - Checks an atomic cancellation flag (`cancel_download()`) every 16 KB chunk, removing partial archives and cleanly restoring `UpdateAvailable` status.
  - Safely extracts into an isolated temporary folder (`%TEMP%\moult_staging\`) with Zip Slip protection.

### 21.3 Windows In-place Rename & Swap Mechanism (`moult_update::swap` / vivivi Original)
- **Bypassing OS File Locks (Rename & Swap)**:
  1. Rename running active binary (e.g. `vivivi-gui.exe`) to `vivivi-gui.exe.old` (permitted by Windows kernel).
  2. Copy extracted new executable to the canonical path (`vivivi-gui.exe`).
  3. Atomically overwrite the inactive sibling binary (e.g. `vivivi.exe`).
  4. Spawn the new binary process forwarding all currently open tab file paths (falling back to original CLI arguments) via `spawn_new_process_with_args`.
  5. Terminate the active legacy process immediately (`std::process::exit(0)`).
- **Pre-Flight Guards (Permissions & Unsaved Buffers)**:
  - Probes write permissions on the installation directory before swapping, returning `MoultError::PermissionDenied` for protected directories (e.g., `Program Files`) and directing users to manual download (`:updateweb`).
  - Standard `:restart` and GUI `[Restart]` buttons check all tabs (including Hex mode) for unsaved changes and block with `E37` (override via `:restart!`).
- **Startup Cleanup (`moult_update::cleanup`)**:
  - At the start of `main()`, purges lingering `*.old` binaries with short retry backoff (only when locked) and cleans up `%TEMP%\moult_staging\`.

### 21.4 User Interface & Ex Commands (vivivi Original)
- **GUI Frontend (`vivivi-gui`)**:
  - Status bar displays Checking, Available (hover release-note preview & right-click menu for download/release page/skip), Download progress + `✕` cancel button, Ready (`[Restart]`), and Error badge (with details & manual download link).
  - Settings dialog General tab exposes check interval, prerelease toggle, skipped version reset, and manual check/cancel/manual-download actions.
- **TUI Frontend (`vivivi-app`)**:
  - Statusline displays checking/available/progress/ready/error states and surfaces manual check outcomes (`UpToDate` / errors) in the status message.
- **Ex Commands**:
  - `:checkupdate` / `:checkup`: Manual query for newer releases.
  - `:update` / `:upgrade`: Download and prepare deployment.
  - `:updatecancel`: Cancel an active download.
  - `:updateskip`: Skip automatic notifications for the currently available version.
  - `:updateweb` / `:updatenotes`: Open the release page in the default browser.
  - `:restart` / `:restart!`: Execute binary swap and restart preserving open tabs (`!` bypasses unsaved-buffer guard).

### 21.5 Testability & Mock Architecture (`moult_update::mock` / vivivi Original)
- Automated E2E tests using a local mock HTTP server (`TcpListener`) and `MockReleaseBuilder` verify the entire check → ETag 304 cache → skip/prerelease → download & SHA-256 verify & extract → swap → `.old` & staging cleanup lifecycle without external network calls.

---

## 22. Zed-Style Git Integration Specification (`vivivi_modes::git` / vivivi Original)

### 22.1 Async CLI Engine & Real-Time Diff
- **Zero-Dependency Backend**: Invokes the `git` CLI on background threads (with Windows `CREATE_NO_WINDOW`) on startup, save, file open, tab switch, and sidebar navigation—avoiding heavy native `git2` dependencies.
- **Zero-Lag Gutter Diffs**: Caches `git show HEAD:<rel_path>` lines in memory and recomputes `GitLineChange`, `Vec<GitHunk>`, and `GitDiffSummary` via the existing LCS diff engine (`vivivi_modes::diff::diff_slices`) only when buffer revisions change (automatically skipped in LargeFile mode).

### 22.2 UI Visualization, Hunk Actions & Ex Commands
- **Visualization**: Color-coded sidebar Files tree & tab bar (Modified: yellow `M`, Untracked/Added: green `U`/`A`, Deleted/Conflicted: red, Ignored: dimmed), read-only sidebar Git panel (2-row header showing changed file count plus total `+N -M` line counts and quick Diff preview), left editor gutter diff bars (GUI & TUI), and branch + diff summary (`🔀 branch (+A -D)`) in the status bar.

---

## 23. SVG Preview & Lightweight Raster Image Viewer (`vivivi_gui::image_viewer` / vivivi Original)

### 23.1 Supported Formats & Safety Limits
- **Vector Format**: `.svg` (reusing the existing `resvg` pipeline, **4 MiB** size limit).
- **Lightweight Raster Formats**: `.png`, `.jpg`/`.jpeg`, `.gif` (first static frame), `.webp`, `.bmp`, and `.ico` (minimal `image` crate features).
  - File size limit: **32 MiB** (`MAX_IMAGE_FILE_BYTES`)
  - Dimension limit: **8192 px** per side (`MAX_IMAGE_SIDE_PX`)
- **LRU Texture Cache**: Retains up to **16** `egui::TextureHandle` entries (`MAX_IMAGE_CACHE_ENTRIES`), evicting the least recently used entry when exceeded.

### 23.2 UI Controls & Markdown Preview Integration
- **Central Image Viewer (`app/canvas/image_view.rs`)**: Features a monochrome line-art toolbar providing zoom controls (fit, 100%, zoom in/out), background toggle, SVG source edit toggle, and raster Hex view toggle.
- **Markdown Preview Integration**: Renders fenced ```` ```svg ```` code blocks inline with per-block diagram/code toggling and click-to-zoom modal support.
- **Navigation & Preview**: Jump between hunks via `]c` / `[c` (`:gitnext` / `:gitprev`); inspect red/green highlighted Hunk Diff popups via gutter click or `:gitdiff` / `:hunk` (GUI & TUI).
- **Lightweight Git Actions**: Undoable per-hunk revert (`:gitrevert` / `:hunkrevert`), file staging/unstaging (`:gitadd` / `:gitstage` / `:gitunstage` / `:gitstatus`), and right-click staging from the GUI Files tree.
