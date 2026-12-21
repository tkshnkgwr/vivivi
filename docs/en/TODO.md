# vivivi: Development Roadmap & TODOs (TODO)

## 0. Lineage & Feature Architecture: OpenViVi vs. ViVi 3 / ViVi 4

`vivivi` is an ambitious, modern reconstruction in **Rust** that bridges two legendary lineages:
1. **ViVi (ViVi 3 / ViVi 4)** by Nobuhide Tsuda: Renowned for its rich Japanese editing assists, inline CSV mode, dynamic macros, Migemo search, and generational backup.
2. **OpenViVi** by vivisuke: The open-source C++ / Qt project focused on clean, high-performance data structures (`GapBuffer`, `UndoMgr`) and modern GUI concepts.

### 🏷️ Lineage Classification
- **[OpenViVi Lineage]**: High-efficiency, memory-safe data structures (`GapBuffer`, `UndoMgr`, `ViewLineMgr`) and modern GUI/UX features (minimap, gutter change markers, gravity drop animation).
- **[ViVi 3 / ViVi 4 Lineage]**: Battle-tested editing power tools (keisen protection, inline CSV, expression substitution, visual block math, renumbering), rapid input assistants (dabbrev, dynamic macros, LexEdit, Zen-Coding), custom Vi commands (Migemo Romaji search, fFtT full-width match, numeric increments), and document management (generational DiffLog, in-code ToDo extraction, 2-pane filer).
- **[Common / Integrated]**: Unicode box-drawing border joining, syntax highlighting, outline parsing, Grep search, side-by-side DIFF, and multi-view splitting.

### 📊 Feature Lineage Matrix

| Category           | Feature Name                                  | Lineage (Origin)         | Key Capabilities & Description                                              | vivivi Status            |
| :----------------- | :-------------------------------------------- | :----------------------- | :-------------------------------------------------------------------------- | :----------------------- |
| Data Architecture  | GapBuffer                                     | OpenViVi                 | O(1) local cursor editing with memory shifting algorithm                    | Implemented (core)       |
| Data Architecture  | UndoMgr (Transactional Undo)                  | OpenViVi                 | Undo blocks, typing merge, and Save Point tracking                          | Implemented (core)       |
| Data Architecture  | ViewLineMgr (Wrap Line Mgr)                   | OpenViVi                 | Bi-directional mapping between logical & wrapped screen lines               | Implemented (core)       |
| Data Architecture  | Early Encoding & Line Ending Auto-Detection   | OpenViVi                 | UTF-8, Shift_JIS, EUC-JP, BOM recognition & signature byte return           | Implemented (core)       |
| Editing Assists    | Unicode Keisen Mode (Box-Drawing)             | Common (ViVi / OpenViVi) | Ctrl+Arrow draw/join, Shift+Arrow erase box borders                         | Implemented (modes)      |
| Editing Assists    | Inline CSV/TSV Column Mode                    | ViVi 3 / ViVi 4          | Auto column alignment & transparent quote editing                           | Implemented (modes)      |
| Editing Assists    | Batch Character Conversion                    | Common (ViVi / OpenViVi) | Full-width ⇄ Half-width, Kana, Upper ⇄ Lowercase                            | Implemented (modes)      |
| Editing Assists    | Keisen Protected Edit Mode                    | ViVi 3 / ViVi 4          | Automatic whitespace adjust inside boxes to keep frames intact              | Implemented (modes)      |
| Editing Assists    | Text Alignment                                | ViVi 3 / ViVi 4          | Multi-line columnar vertical alignment on target chars (=, :)               | Implemented (app)        |
| Editing Assists    | Batch Head/Tail Insertion                     | ViVi 4                   | Batch prefix/suffix insertion on selected lines or document                 | Implemented (app)        |
| Editing Assists    | Renumbering                                   | ViVi 3 / ViVi 4          | Automatic sequential renumbering for ordered lists (1., 2.)                 | Implemented (app)        |
| Editing Assists    | Expression Substitute (:s/.../e)              | ViVi 3 / ViVi 4          | Dynamic evaluation of replacement string as arithmetic/script expr          | Implemented (modes)      |
| Editing Assists    | Box Selection Calculation                     | ViVi 3 / ViVi 4          | Instant Sum, Average, StdDev calculation on visual block numbers            | Implemented (app)        |
| Input & Macros     | Dynamic Completion (dabbrev / Ctrl-L)         | ViVi 3 / ViVi 4          | Dynamic forward/backward in-buffer word completion                          | Implemented (app)        |
| Input & Macros     | Static Abbreviation (abbrev / Ctrl-;)         | ViVi 3 / ViVi 4          | Boilerplate expansion from external abbreviation dictionary                 | Implemented (app)        |
| Input & Macros     | Dynamic Macro (Ctrl-Alt-M)                    | ViVi 3 / ViVi 4          | Infer recurring keystrokes (XX, XYX) to repeat complex edits                | Implemented (app)        |
| Input & Macros     | Lexical Edit Prediction (LexEdit / Ctrl-J)    | ViVi 4                   | Word-level edit history prediction in interactive popup menu                | Implemented (app)        |
| Input & Macros     | Zen-Coding (Emmet) Expansion (Ctrl-,)         | ViVi 4                   | Expand shorthand syntax (table>tr>td*3) into HTML/XML tags                  | Implemented (app)        |
| Input & Macros     | Clipboard History (cbHist)                    | ViVi 3 / ViVi 4          | Interactive history list and insertion of past yanks/copies                 | Implemented (app)        |
| Input & Macros     | Keyboard Macro Record & Playback              | Common (ViVi / OpenViVi) | Dynamic keystroke sequence recording and replay (@q)                        | Implemented (app)        |
| Vi Commands        | Romaji Japanese Search (Migemo / g/)          | ViVi 3 / ViVi 4          | Incremental Japanese search directly via Romaji (SKK / Migemo)              | Implemented (app)        |
| Vi Commands        | fFtT Full-width Auto-Match                    | ViVi 3 / ViVi 4          | Type ASCII char to match both half-width & full-width variants              | Implemented (modes)      |
| Vi Commands        | Word Search (*, g*) & Prefix/Suffix Match     | Common (ViVi / OpenViVi) | Instant cursor word search & prefix/suffix matching (g<, g=)                | Implemented (vi)         |
| Vi Commands        | Numeric/Alpha Increment & Toggle (#!))        | ViVi 3 / ViVi 4          | Increment/decrement numbers/alpha (#+, #-), toggle true/false               | Implemented (vi)         |
| Vi Commands        | Jump Last Edit (@, '@) & Line Replicate       | ViVi 3 / ViVi 4          | Instant return to previous edit, replicate text from above line             | Implemented (vi)         |
| Vi Commands        | Global Marks (mA - mZ, :marks)                | ViVi 3 / ViVi 4          | Cross-file workspace-persistent marks using uppercase letters               | Implemented (vi)         |
| Vi Commands        | Tag Jump (Ctrl-], Alt-])                      | Common (ViVi / OpenViVi) | Jump to declaration/definition via tags file & AST syntax analysis          | Implemented (vi)         |
| Vi Commands        | Text Objects (iw, aw, i", a", i(, a()         | Common (Gvim / ViVi)     | Edit/select target ranges inside or around words, quotes, and brackets      | Implemented (vi)         |
| Vi Commands        | Case Conversion (gu, gU, guu, gUU, u, U)      | Common (Gvim / ViVi)     | Lowercase/uppercase target motion, current line, or visual selection        | Implemented (vi)         |
| Vi Commands        | Indent & Repeat (>>, <<, >, <, .)             | Common (Gvim / ViVi)     | Line/block indentation shifting and dot repeat of previous change           | Implemented (vi)         |
| Vi Commands        | Scroll Adjust & Paragraphs (zz, zt, zb, {, }) | Common (Gvim / ViVi)     | Center/top/bottom screen scroll adjust and paragraph jump motions           | Implemented (vi)         |
| Tools & Files      | Generational Backup (DiffLog / .difflog)      | ViVi 3 / ViVi 4          | Differential backups on save; version rollback & per-line blame             | Implemented (modes)      |
| Tools & Files      | Persistent Undo (undofile)                    | Common (Gvim / Custom)   | Preserve Undo/Redo history on disk to resume undos across sessions          | Implemented (core)       |
| Tools & Files      | In-Code ToDo Extraction (undone/TODO)         | ViVi 4                   | Scan member files for ToDo tags and interactive jump list                   | Implemented (modes)      |
| Tools & Files      | Code Folding (zc, ze, zE)                     | ViVi 3 / ViVi 4          | Indentation & bracket scope line folding and unfolding                      | Implemented (modes)      |
| Tools & Files      | Dual-Pane Directory View (Filer)              | ViVi 3 / ViVi 4          | 2-pane file manager, directory diff, and 1-key file actions                 | Implemented (modes)      |
| Tools & Files      | Project Management (Project View)             | ViVi 3 / ViVi 4          | Multi-file workspace tree, batch tags generation & backup                   | Implemented (modes)      |
| Tools & Files      | Template Auto-Loading (.template)             | ViVi 3 / ViVi 4          | Auto-populate new files with boilerplate & macro substitutions              | Implemented (modes)      |
| Tools & Files      | Side-by-Side Diff Comparison                  | Common (ViVi / OpenViVi) | Split-view line and character diff highlighting                             | Implemented (modes)      |
| Tools & Files      | Project-wide Grep Search (:grep)              | Common (ViVi / OpenViVi) | High-speed recursive scan, regex engine & interactive jump list             | Implemented (modes)      |
| Tools & Files      | Print Preview & PDF Printing                  | ViVi 3 / ViVi 4          | Rendered Markdown preview and standalone PDF 1.4 output                     | Implemented (modes)      |
| Tools & Files      | Help System (:help / F1 / Markdown)           | Custom Extension         | Topic Markdown doc collection & in-app viewer (:help / F1)                  | Implemented (app)        |
| UI/UX Visual       | Multi-View Split Windows (:split, :vsplit)    | Common (Gvim / ViVi)     | Horizontal/vertical split views, focus switching & resizing                 | Implemented (app)        |
| UI/UX Visual       | Outline Tree & Side Pane                      | Common (ViVi / OpenViVi) | Markdown headings and function/struct symbols tree sidebar                  | Implemented (app)        |
| UI/UX Visual       | Modified/Saved Line Indicators (Gutter)       | OpenViVi                 | Gutter bar markers for unsaved modified (yellow) & saved (green)            | Implemented (app)        |
| UI/UX Visual       | Invisible Characters Rendering (:set list)    | Common (Gvim / Custom)   | Render full-width spaces (2-cell wine-red bg), tabs (▸---), and EOL ($)     | Implemented (modes)      |
| UI/UX Visual       | Search Match Highlighting (:noh / :set hls)   | Common (Gvim / ViVi)     | Real-time visible match highlight & :noh clearing                           | Implemented (app)        |
| UI/UX Visual       | Mode-Synchronized Cursor Shape (DECSCUSR)     | Custom Extension         | Block (Normal) / Bar (Insert) / Underline (Replace)                         | Implemented (app)        |
| UI/UX Visual       | Recent Files & Favorite Files                 | OpenViVi                 | Persistent tracking and quick access modal dialog for recent files          | Implemented (app)        |
| UI/UX Visual       | Multi-Tab Buffer Management (Tab Bar UI)      | Common (ViVi / OpenViVi) | Top tab bar for multi-buffer switching, per-tab split layouts               | Implemented (Phase 4.8)  |
| Editing Assists    | Visual Block Operations (Ctrl-v + I/A/c/r)    | Common (ViVi / OpenViVi) | Multi-line column text insertion, replacement, and blank fill               | Implemented (Phase 4.8)  |
| Config & Env       | Configuration File (config.toml / vivivirc)   | Common (ViVi / OpenViVi) | Persistent user keymaps, tab width, colors, and startup options             | Implemented (Phase 4.8)  |
| Encoding           | Explicit Encoding Reload & Format (:e ++enc)  | Common (ViVi / OpenViVi) | Force reopen with SJIS/EUC/UTF-8; convert CRLF/LF on save                   | Implemented (Phase 4.8)  |
| Robustness         | Auto-Save & Crash Recovery (.swp)             | Common (ViVi / OpenViVi) | Periodic background swap dumps & unsaved recovery on startup                | Implemented (Phase 4.8)  |
| OS Integration     | System Clipboard Integration ("+y, "*p)       | Common (ViVi / OpenViVi) | Bidirectional transparent sync with OS clipboard registers                  | Implemented (Phase 4.8)  |
| Languages & Syntax | Syntax Highlighting Expansion (20 Languages)  | Common (ViVi / OpenViVi) | Syntax highlighting for Go, Ruby, TOML, PS, YAML, XML, Batch, Hosts, Cron   | Implemented (Phase 4.8+) |
| UI/UX Visual       | Minimap Overview                              | OpenViVi                 | Bird's-eye code preview with viewport and search highlights                 | Implemented (vivivi-gui) |
| UI/UX Visual       | Sidebar File Explorer (File Tree)             | ViVi 4 / Modern          | Hierarchical tree, async lazy loading, cloud/NAS-safe design                | Implemented (vivivi-gui) |
| UI/UX Visual       | Gravity Drop Deletion Animation               | OpenViVi                 | Playful physical falling character animation upon deletion                  | Implemented (vivivi-gui) |
| UI/UX Visual       | Desktop GUI (egui / eframe)                   | OpenViVi (Qt rewrite)    | Modern GUI frontend with rich borders and custom fonts                      | Implemented (vivivi-gui) |
| Future             | Tree-sitter Syntax Engine Integration         | Modern Extension         | Accurate AST-based syntax highlighting and AST node selection               | Implemented (modes/app)  |
| Future             | Binary / Hex Editor Mode                      | ViVi 3 / ViVi 4          | Hex dump + ASCII parallel view and byte-level editing                       | Implemented (modes/app)  |
| Future             | Scripting Engine (Modern ViViScript)          | ViVi 3 / ViVi 4          | Editor automation via Rhai / Lua integration                                | Planned (Phase 6)        |
| Future             | Project Visualizer Graph (Visualize)          | ViVi 4                   | 2D force-directed graph of file sizes, dependencies & freshness             | Implemented (vivivi-gui) |
| Distribution       | Update Check, Notify & Auto-Update Prep       | Modern Extension         | GitHub Releases sync, moult-update self-update, notification UI & pair swap | Completed (moult-update) |
---

## 1. Completed Tasks (v0.0.1-alpha - v0.1.0-alpha: Completed)
- [x] Initial workspace environment & multi-crate architecture setup. [v0.0.1-alpha]
- [x] **[OpenViVi]** `vivivi-core`: Implemented OpenViVi-compatible `GapBuffer<T>`. [v0.1.0-alpha]
- [x] **[OpenViVi]** `vivivi-core`: Implemented transactional `UndoMgr` (nested blocks, typing merge, save point tracking). [v0.1.0-alpha]
- [x] **[OpenViVi]** `vivivi-core`: Implemented `TextBuffer` combining `GapBuffer` and `UndoMgr`. [v0.1.0-alpha]
- [x] Agent infrastructure setup (`.agents/`, `GEMINI.md`, `RULES.md`).
- [x] Bilingual documentation structure (`docs/ja/`, `docs/en/`).

---

## 2. Completed Milestones (v0.2.0-alpha - v0.9.0-alpha)

### Phase 1: Full Vi Command Engine Port (`vivivi-vi`) [v0.2.0-alpha]
- [x] **[Common]** Basic cursor motions (`h`, `j`, `k`, `l`, `w`, `b`, `e`, `0`, `$`, `^`, `gg`, `G`).
- [x] **[Common]** Operators and deletions/changes/yanks (`d`, `c`, `y` + motion / `dd`, `yy`, `cc`).
- [x] **[Common]** Paste (`p`, `P`) and register operations (`"a` - `"z`, clipboard).
- [x] **[Common]** Search commands (`/`, `?`, `n`, `N`).
- [x] **[Common]** Basic ex commands (`:w`, `:q`, `:wq`, `:s`, `:%s`).

### Phase 2: Advanced Editing Modes (`vivivi-modes`) [v0.2.0-alpha]
- [x] **[Common (ViVi / OpenViVi)]** Keisen key handling (`Ctrl+Arrow` draw/join, `Shift+Arrow` erase).
- [x] **[Common (ViVi / OpenViVi)]** Box-internal text alignment (left, center, right).
- [x] **[ViVi 3 / ViVi 4]** Inline CSV/TSV column calculation view.
- [x] **[ViVi 3 / ViVi 4]** Transparent quote display and active-line raw view in CSV mode.

### Phase 3: Frontend Implementation (`vivivi-app`) [v0.3.0-alpha]
- [x] **[Original]** Terminal UI (Ratatui + crossterm) frontend implementation (interactive Vi editing & realtime render).
- [x] **[OpenViVi]** File I/O and charset/newline auto-detection (UTF-8, Shift_JIS, EUC-JP / CRLF, LF).
- [x] **[Common]** Syntax highlighting (Rust, C++, Python, JS, JSON), matching paren highlight, and paren jump (`%`).

---

### Phase 4: Daily Driver ViVi Features & Advanced Extensions (`vivivi-vi`, `vivivi-modes`, `vivivi-app`)

Focusing on features essential for primary/daily driver use (Gvim-compatible workflows) and advanced features from ViVi 3, ViVi 4, and OpenViVi.

#### 4.1-4.3 Daily Driver Features & Advanced Typing Assistance [v0.4.0-alpha]
- [x] **[Common (Gvim / ViVi)] Split & Vertical Split Windows (`:split`, `:vsplit`, `Ctrl-w`)**
  - Split views (horizontal & vertical) for the same or multiple buffers.
  - Window focus switching (`Ctrl-w h/j/k/l`) and window resizing.
- [x] **[Common (Gvim / ViVi)] Full Visual Block (BOX Selection) Support (`VisualBlock` / `Ctrl-v`)**
  - Block deletion (`d`, `x`) and yank (`y`).
  - Block multi-line insert (`I`, `A`).
  - Multi-line block paste (`p`).
- [x] **[Common (ViVi / OpenViVi)] Outline Analysis & Side Pane Tree**
  - Markdown heading outline and function/struct symbol trees for code (Rust, C++, etc.).
  - Toggleable side pane with instantaneous jump to target lines.

#### 4.2 Signature ViVi Editing Assists (`vivivi-modes`)
- [x] **[ViVi 3 / ViVi 4] Keisen Protected Edit Mode**
  - Automatic whitespace padding/trimming when inserting/deleting text inside box-drawing borders so that the outer frame stays intact.
- [x] **[ViVi 3 / ViVi 4] Text Alignment**
  - Multi-line columnar alignment based on target characters (e.g., `=`, `:` via `:align <target>`).
- [x] **[ViVi 3 / ViVi 4] Renumbering**
  - Automatic renumbering of numbered lists or lines (`:renumber [start] [step]`).
- [x] **[Common (ViVi / OpenViVi)] Character Conversion**
  - Batch conversions: Full-width ⇄ Half-width, Hiragana ⇄ Katakana, Uppercase ⇄ Lowercase.
- [x] **[ViVi 3 / ViVi 4] Expression Substitute (`:s/pattern/expression/e`)**
  - Dynamic evaluation of substitution replacement string as an arithmetic/scripting expression (arithmetic, `$var` variables, sequential renumbering).
- [x] **[ViVi 3 / ViVi 4] BOX Selection Numeric Calculations (Sum, Average, StdDev)**
  - Automatic columnar calculation on visual block selections with status bar display and clipboard copying (`:calc`, `:sum`, `:total`).
- [x] **[ViVi 4] Batch Line Head/Tail String Insertion (`insBegEndLine`)**
  - Batch insertion of prefixes/suffixes across selected lines or entire document (`:insbeg`, `:insend`, `:begend`).

#### 4.3 High-Speed Input & Macro Assistance (ViVi 3 / ViVi 4 Compatible)
- [x] **[ViVi 3 / ViVi 4] Dynamic Completion (dabbrev / `Ctrl-l`, `Ctrl-m`)**
  - Forward/backward cyclic in-buffer word dynamic completion based on typed prefix.
- [x] **[ViVi 3 / ViVi 4] Static Abbreviation (`Ctrl-;`, `Alt-;`, `F4`, `:abbrev`)**
  - File-based boilerplate abbreviation expansion and header file completion for `#include`.
- [x] **[ViVi 3 / ViVi 4] Dynamic Macro (Dynamic Macro / Masui Repeat / `Alt-m`, `Ctrl-Alt-m`, `:dmacro`)**
  - Automatically infer recurring keystroke patterns (XX, XYX) from keyboard event log to repeat complex editing tasks.
- [x] **[ViVi 4] Lexical Edit Prediction UI (LexEdit / `Ctrl-j`, `:lexedit`)**
  - Predict upcoming edit patterns based on word-level insertion/deletion/replacement history.
- [x] **[ViVi 4] Zen-Coding (Emmet) Expansion (`Ctrl-,`, `Alt-,`, `:zen`)**
  - Instantaneous expansion of HTML/XML shorthand expressions (e.g., `table>tr>td*3`, `ul.menu>li*3>a`) into full tags.
- [x] **[ViVi 3 / ViVi 4] Clipboard History (`cbHist` / `F6`, `:cbhist`)**
  - Maintain recent yank/copy history with interactive modal preview and insertion.
- [x] **[Common (ViVi / OpenViVi)] Keyboard Macro Record & Playback (`Ctrl-Alt-r` / `Ctrl-Alt-p`, `F9` / `F10`, `:macro`, `@q`)**
  - Interactive keystroke sequence recording and replay.

#### 4.4 ViVi-Exclusive Vi Command Extensions & Navigation [v0.5.0-alpha]
- [x] **[ViVi 3 / ViVi 4] Romaji Japanese Search (Migemo / `g/` Command)**
  - Incremental Japanese search directly via Romaji keyboard input without toggling IME (SKK dictionary / Migemo integration, `n`/`N` navigation).
- [x] **[ViVi 3 / ViVi 4] fFtT Full-width Character Matching (`fFtT.txt` Mapping)**
  - Automatic matching of full-width counterparts (digits, brackets, punctuation) when typing ASCII characters in `f`/`F`/`t`/`T`.
- [x] **[Common (ViVi / OpenViVi)] Cursor Word Forward/Backward Search (`*`, `g*`) & Prefix/Suffix Match (`g<`, `g=`)**
  - Instantaneous word search under cursor or matching prefix/suffix for selected text.
- [x] **[ViVi 3 / ViVi 4] Numeric / Alphabet Increment & Decrement (`#+`, `##`, `#-`) & Boolean Toggle (`#!`)**
  - In-place numeric adjustment, alphabetical cycling (`a`⇄`b`...`z`), and boolean negation (`true` ⇄ `false`).
- [x] **[ViVi 3 / ViVi 4] Last Edit Location / Line Jump (`@`, `'@`) & Above Line Text Replication (`=<char>`)**
  - Instant jump to previous edit coordinate/line, and selective character duplication from the line above.
- [x] **[ViVi 3 / ViVi 4] Global Marks (`mA` - `mZ`, `:marks`)**
  - Cross-file, workspace-persistent marks using uppercase letters.
- [x] **[Common (ViVi / OpenViVi)] Tag Jump (`Ctrl-]`, `Ctrl-[`, `Alt-]`, `Alt-[`)**
  - Code navigation to function/variable/local declarations via `tags` files and AST analysis with history stack.

#### 4.5 Tooling, File Management & Projects [v0.6.0-alpha]
- [x] **[Custom] Help System Infrastructure (Markdown Topic Docs & In-App Viewer `:help` / `F1`)**
  - Topic-based Markdown help documentation organized in `doc/help/`, viewable directly in-app via `:help [topic]` or `F1` (with scrolling, Markdown styling, and full modal display).
- [x] **[Common (ViVi / OpenViVi)] Project-wide Grep Search (`:grep`)**
  - High-speed recursive directory traversal and regex search engine.
  - Search results session model and jump navigation with `:cnext` (`:cn`) and `:cprev` (`:cp`).
- [x] **[Common (ViVi / OpenViVi)] Side-by-Side File Comparison (DIFF)**
  - LCS-based line/character diff engine and synchronized Side-by-Side data generation.
- [x] **[ViVi 3 / ViVi 4] Generational Backup (DiffLog / `.difflog`)**
  - Differential backups on save; version rollback & per-line generation history (blame).
- [x] **[Common (Gvim / Custom)] Persistent Undo (undofile)**
  - Serialize Undo/Redo stacks to undofile format on disk and deserialize on reopen.
  - Resume undoing past editing operations seamlessly with `u` across separate sessions.
- [x] **[ViVi 4] In-Code ToDo Extraction & Jump List (`undone` / `TODO` / `FIXME`)**
  - Scan member files for ToDo tags and interactive jump navigation.
- [x] **[ViVi 3 / ViVi 4] Code Folding (`zc`, `ze`, `zE`, `z<level>`, `z%`)**
  - Indentation-based line folding and unfolding (`zc`, `zo`, `za`, `zM`, `zR`, `z<lvl>`).
- [x] **[ViVi 3 / ViVi 4] Dual-Pane Directory View (Integrated Filer)**
  - 2-pane file manager with Tab switching and single-key file actions.
- [x] **[ViVi 3 / ViVi 4] Project Management (Project View)**
  - Multi-file/directory workspace tree, batch tags generation (`:maketags`).
- [x] **[ViVi 3 / ViVi 4] Template Auto-Loading (`.template.<ext>`)**
  - Automatic template boilerplate generation on new file creation with macro substitutions (`%FileName%`, `%Date%`, `%UserName%`, `%Cursor%`).
- [x] **[ViVi 3 / ViVi 4] Print Preview & PDF Printing**
  - Standalone PDF 1.4 direct generation (supports page sizing, line numbers, headers/footers).
  - **Markdown Print Preview**: Modal paginated print preview with headers and footers.

#### 4.6 TUI/UX Editing & Visual Enhancements [v0.7.0-alpha]
- [x] **[OpenViVi] Modified / Saved Line Gutter Indicators (Change Markers)**
  - Visual gutter indicators and highlighting for unsaved modified lines (yellow) and saved lines (green) in TUI line number area.
- [x] **[OpenViVi] Recent Files & Favorite Files Management**
  - Persistent tracking and quick access to recently edited and bookmarked documents via TUI modal dialog (`F7` / `:recent` / `:fav`).
- [x] **[Gvim / Custom] Invisible / Whitespace Character Visualization (`:set list` / `listchars`)**
  - Toggle visual markers for fullwidth spaces (`□`), tabs (`▸---`), and end-of-line symbols (`$`).

#### 4.7 Immediate Feedback Issues [v0.8.0-alpha]
- [x] **Fix keisen protected edit when inserting Japanese / full-width characters**
  - In keisen protected edit mode, inserting a 2-column wide Japanese/full-width character consumes 2 trailing spaces (or 1 full-width space) to prevent pushing the right box border.
- [x] **Keisen protected edit for Normal mode `x` / `X` deletion**
  - Extended protected editing to Normal mode single-character deletions (`x` and `X`), automatically padding spaces before the right border to maintain box geometry without corruption.
- [x] **Clear search highlights on double Esc keypress instead of single Esc**
  - Changed search highlight clearance (`hlsearch` off) from single `Esc` to double `Esc` (rapid double-press within ~400ms), reserving single `Esc` for regular command cancellation.
- [x] **Nested Window Layout Tree & Vim-compatible Directional Navigation**
  - Upgraded flat split axis into hierarchical `WindowTreeNode` (Window Layout Tree). Splitting vertically inside the lower pane of a horizontal split keeps the top pane intact while dividing only the bottom pane into left and right, matching Vim's behavior.
  - Added spatial geometric focus navigation via `Ctrl-W h/j/k/l` (Left/Down/Up/Right) based on actual screen coordinates.
- [x] **Eliminate synchronized scrolling across split windows (Independent Scroll & Cursor)**
  - Each split window now retains its own independent scroll offsets (vertical & horizontal) and cursor coordinates, completely preventing unwanted sync scrolling and allowing simultaneous parallel viewing of separate sections.
- [x] **Outline navigation & help key unification**
  - Unified toggle shortcuts on both `F2` and `F8`. Focus automatically transfers to the outline tree upon opening (`j`/`k` to select, `Enter` to jump). Pressing `Tab` or `Esc` seamlessly switches focus back to the editor buffer.
- [x] **Horizontal scrolling for lines exceeding 80 columns**
  - Replaced character-count scrolling with true Visual Column display-width tracking (`UnicodeWidthChar`). Multi-byte East Asian characters and tabs smoothly follow cursor and `$` motions without clipping artifacts or line corruption.
- [x] **Romaji search (Migemo) Kanji matching with embedded SKK dictionary**
  - Embedded standard SKK dictionary entries (`BUILTIN_SKK_ENTRIES`) directly into the binary for zero-configuration, instant offline Kanji matching. Added `:migemo <query>` ex command and automatic viewport scroll tracking to matched occurrences.

#### 4.8 Advanced Editing Power Tools & Hardening [v0.9.0-alpha: Alpha Final]
- [x] **[Common (ViVi / OpenViVi)] Multi-Tab Buffer Management (Tab Bar UI)**
  - Top tab bar displaying active buffers with independent per-tab split window layouts (`:split`, `:vsplit`)
  - Key controls & commands: `gt`, `gT`, `[count]gt`, `:tabnew [file]`, `:tabclose` (`:tabc`), `:tabnext`, `:tabprev`
- [x] **[Common (ViVi / OpenViVi)] Visual Block Column Operations**
  - Advanced multi-line operations on `Ctrl-v` visual block selections:
  - `I<text>Esc`: Prepend text across all selected lines simultaneously
  - `A<text>Esc`: Append text to the end of all selected block lines
  - `c<text>Esc`: Replace rectangular block with replacement text
  - `r<char>`: Fill entire block area with specified character
  - `d` / `x`: Delete block and shift columns leftward
- [x] **[Common (ViVi / OpenViVi)] Configuration File & Customization (`config.toml` / `vivivirc`)**
  - Automatic settings loading from `%USERPROFILE%\.vivivi\config.toml` (or `~/.vivivi/config.toml`)
  - User remapping for keys (Normal, Insert, Visual), tab widths, line numbers, color schemes, and invisible character symbols
- [x] **[Common (ViVi / OpenViVi)] Early Encoding Auto-Detection & Format Conversion (:e ++enc, :set fenc, :set ff)**
  - **Signature-Driven Early Auto-Detection Engine (`vivivi-core::encoding`)**:
    - BOM early return (UTF-8 BOM, UTF-16LE, UTF-16BE)
    - Fast UTF-8 validity verification (`std::str::from_utf8`)
    - Shift_JIS deterministic early return (1st byte `0x81..=0x9F` / 2nd byte `0x40..=0x7E`) on first character
    - EUC-JP deterministic early return (hiragana `0xA4` / katakana `0xA5` + `0xA1..=0xFE`)
    - Line ending 3-line early return upon 3 consecutive identical endings (CRLF, LF, CR)
  - `:e ++enc=sjis [file]`, `:e ++enc=euc-jp [file]`: Force reload file with specified character encoding
  - `:set fenc=utf-8 / sjis / euc-jp`: Target file encoding on save
  - `:set ff=unix / dos`: Convert line endings (LF vs CRLF) on save
  - Comprehensive 12-way roundtrip save-and-reload test suite implemented and verified
- [x] **[Common (ViVi / OpenViVi)] Auto-Save & Crash Recovery (.swp)**
  - Periodic background swap file checkpoints triggered by keystroke counts or idle timer
  - Unsaved buffer recovery dialog prompt upon restarting after unexpected crash or disconnect
- [x] **[Common (ViVi / OpenViVi)] System Clipboard Integration ("+y, "*p)**
  - Transparent bidirectional sync with OS system clipboard (Windows API & OSC 52 ANSI escape sequences)
- [x] **[Common (ViVi / OpenViVi)] Syntax Highlighting Expansion (Go, Ruby, TOML, PowerShell, YAML, XML, bat/cmd)**
  - **Go (`.go`)**: Keywords (`func`, `package`, `import`, `go`, `chan`, `defer`, `type`, `struct`, `interface`), primitive & struct types, `//` & `/* */` comments, raw string literals
  - **Ruby (`.rb`)**: Keywords (`def`, `end`, `class`, `module`, `do`, `yield`, `attr_accessor`), symbols (`:symbol`), `#` comments, strings, heredocs
  - **TOML (`.toml`)**: `[...]` / `[[...]]` table headers, key names, strings, numbers, booleans, datetimes, `#` comments
  - **PowerShell (`.ps1`, `.psm1`, `.psd1`)**: Cmdlets (`Get-...`, `Set-...`), control flow, variables (`$var`), `#` and `<# #>` comments, strings
  - **YAML (`.yaml`, `.yml`)**: Keys, list hyphens (`-`), scalar values, strings, numbers, booleans, anchors/aliases (`&`, `*`), `#` comments
  - **XML (`.xml`)**: Tag names, attribute names, attribute values, `<?xml ...?>` declarations, `<!-- ... -->` comments, `<![CDATA[...]]>`
  - **bat / cmd (`.bat`, `.cmd`)**: Batch commands (`echo`, `set`, `goto`, `call`, `if`, `for`, `pause`, `rem`), env variables (`%VAR%`), labels (`:label`), comments (`rem`, `::`)
  - Status bar language badges (`[Go]`, `[Ruby]`, `[TOML]`, `[PowerShell]`, `[YAML]`, `[XML]`, `[Batch]`)
- [x] **[Design & Maintainability] Large-Scale Module Split Refactoring**
  - Modularized all large components (`app/`, `event/`, `syntax/`, `keisen/`, `engine/exec.rs`, `undo/`), achieving sub-1,000 lines across 100% of production source files.

---

## 3. Currently in Progress: Beta Testing & Practical Verification (v0.9.9-beta)
- [x] **[Verification & Dogfooding] Boss's Hands-on Manual Testing (`MANUAL_TEST_GUIDE.md`)**
  - Daily coding and production usage, discovering friction points, edge-cases, and bugs.
  - [x] **Dynamic Option Control**: Implemented `:se nu` / `:se nonu` / `:se wrap` / `:se nowrap` and status query commands (`:se nu?`, `:se wrap?`).
  - [x] **Full-Width Space Display**: Eliminated glyph shrinking caused by ambiguous-width marks; preserved 2-cell width with wine-red background highlight.
  - [x] **Input Robustness**: Implemented `KeyCode::Tab` input in Insert and Replace modes and full space-expansion tab rendering.
  - [x] **Vi Standard Editing Command Enhancements (Phase 1 & Phase 2)**:
    - **Indentation Operators**: Line-wise (`>>`, `<<`), motion-targeted (`>`, `<`), and visual selection (`>`, `<`).
    - **Dot Repeat (`.`)**: Exact one-key repetition of the previous modification (commands, insert, indent, changes).
    - **Scroll Adjust & Paragraph Motions**: Screen centering/top/bottom (`zz`, `zt`, `zb`) and paragraph jumps (`{`, `}`).
    - **Text Objects**: Words (`iw`, `aw`, `iW`, `aW`), quotes (`i"`, `a"`, `i'`, `a'`, `` i` ``, `` a` ``), brackets (`i(`, `a(`, `ib`, `ab`, `i{`, `a{`, `iB`, `aB`, `i[`, `a[`, `i<`, `a<`).
    - **Case Conversion**: Motion-targeted (`gu`, `gU`), line-wise (`guu`, `gUU`), and visual selection (`u`, `U`).
  - [x] **PDF Export Dual-File Bug Fix & DiffLog Exclusion**:
    - Fixed dual PDF file generation in print preview / `:pdf` to cleanly output a single PDF. Standardized `.<filename>.difflog` and ignored via `.gitignore`.
  - [x] **Complete Japanese (CJK) PDF Mojibake Resolution**:
    - Implemented Adobe standard CIDFont (`Type 0` / `HeiseiKakuGo-W5` / `UniJIS-UTF16-H`) with exact 2:1 monospaced grid, UTF-16BE hex encoding, and `unicode-width` display-width column wrapping/centering.
  - [x] **Multi-Line Visual Yank & Paste Bug Fix**:
    - Completely resolved line-wise paste corruption after multi-line visual yank.
  - [x] **Filer `d` Key Conflict Resolution**:
    - Resolved key event conflict between Filer delete prompt and Vi delete operator.
  - [x] **Full Quality Audit & Hardening Fixes (34+ items across codebase)**:
    - **Core & Vi Engine Hardening**: Fixed `is_modified` freeze after save, cross-platform path escaping for undofile, UTF-16/CRLF line break detection, nested parenthesis boundary checks, multi-quote detection accuracy, Ex substitute (`:s`) count accuracy, cursor clamp safety.
    - **Modes Module Hardening (22 items)**: Fixed full-width space indent panic, tab stop alignment for full-width characters, Keisen corner alignment, ToDo full-width column calculation, wave dash (`〜`) conversion, dynamic abbreviation symbol filtering, LCS common prefix/suffix optimization & OOM cell cap, zero-division guards, small-page PDF protection, filer same-path & EXDEV fallback, operator alignment guards, CSV RFC 4180 escaping, calc comma-separated number handling, nested renumbering, DiffLog blame generation tracking, regex expression substitution capture groups, token separation for method calls, tags modifier extraction, template sanitization.
    - **TUI Frontend Usability & Safety (12 items)**: Unsaved changes guard across `:e`, filer, history, grep, tabs, `:q`, `:qa`; prevent accidental app exit on window close when other tabs exist; `Ctrl+[` support across all modes; command-line `Ctrl+u/w/h` editing; `:set nonumber` cursor alignment; Migemo full-width cursor width fix; horizontal scroll split prevention; modal scroll sync; centered scroll jump; Ex escaped slash handling; narrow terminal statusline overflow prevention.
    - **GUI Performance Optimization & Usability (11 items)**: Syntax token line cache, paint buffer reuse, PlemolJP font precedence loader, mouse click char index calculation, inactive tab & window close unsaved guard, modal key event capture, blank path safety, viewport scroll sync, IME candidate window coordinate clamp, shortcut additions, particle heap reduction.
  - [x] **Configuration Infrastructure, Theme Decoupling, Windows Keys & Process Piping [v0.9.11-beta – v0.9.12-beta]**:
    - External TOML themes (5 presets), 6-category configuration schema (`config.toml`), ephemeral mutation rule (`:mkvivivirc`, `:source`), Windows-style editing (`Shift+Arrows`, `Ctrl+C/X/V/A/Z/Y/S`), external process execution & piping (`:!`, `:w !`), overhauled GUI settings dialog (dimmed overlay & input blocking), TUI floating settings modal (Vi keys & vertical alignment), window state persistence and off-screen safeguard.
  - [x] **[Test Robustness & Memory Safety Objectives] (Priority: High)**:
    - [x] **Prevent Windows Clipboard API Concurrency Crash (STATUS_HEAP_CORRUPTION Fix)**: `App::new()` currently always instantiates the live `SystemClipboard` (`arboard`), causing heap corruption (`0xc0000374`) during multi-threaded `cargo test` execution due to Windows OLE/clipboard lock contention. Introduce an in-memory `MockClipboard` for concurrent test runs.
    - [x] **Eliminate `Box::leak` Memory Leak**: Replace `zenkaku_space: Box::leak(...)` in `App::new` with `Cow<'static, str>` or `Arc<str>` to prevent heap leakage during long sessions or bulk instantiation.
    - [x] **Isolate Real User Directory I/O in Tests**: Refactor `App::new` to avoid writing to `%USERPROFILE%\.vivivi\recent_files.json` and reading real `config.toml` during automated tests by introducing a sandbox/mock builder.
    - [x] **Ensure TUI Settings Modal Rollback on Cancel**: Unify behavior so dismissing the TUI settings modal with `Esc` or `q` completely restores pre-modal backup settings, matching the GUI dialog.
- [x] **[Hands-on Feedback Bugs & Feature Requests] (2026-11-13)**:
  - [x] **Window & UI Colors Not Updating on Theme Change**: Fix issue where changing the theme only updates text foreground colors while leaving window background and overall UI colors unchanged.
  - [x] **Settings Screen Display Failure (Dimmed Overlay Only)**: Fix issue where opening the settings dialog only darkens the entire screen and blocks interaction (overlay display / z-order issue hiding the underlying settings dialog).
  - [x] **Keisen Mode Drawing Failure**: Fix issue where drawing box lines in Keisen (box-drawing) mode fails to input or render lines properly.
  - [x] **Substitute Command (`:s`) Match Count Display Bug**: Fix counting logic where executing commands like `:s/abc/xyz/g` reports "0 replacements made" even though text was actually replaced.
  - [x] **Missing Feature: Implement `:sort` Command**: Implement text line sorting functionality via the `sort` command.
- [x] **[Stability & Operations] Automatic Panic Log Persistence (Shared GUI/TUI Hook)**:
  - Install a shared panic hook (`std::panic::set_hook`) across GUI and TUI entrypoints to automatically persist panic messages, source locations, backtraces, and app version metadata under `%USERPROFILE%\.vivivi\logs\` for streamlined crash diagnostics.
- [x] **[GUI Settings Dialog] Fixed Window Width & Long Error Wrapping**:
  - Fix settings dialog width expanding on long Update check error strings or fluctuating across left-pane category switches by enforcing a fixed dialog width and wrapped error labels.
- [x] **[Syntax Highlighting] Fix Tree-sitter AST Color Offset Drift & Missing Comments**:
  - Fix token gaps causing syntax highlight colors to shift left on lines with whitespace/punctuation, fix non-leaf comment/literal nodes (`line_comment`, `block_comment`, `string_literal`, `char_literal`) losing colors, and keep AST synchronized on edits/tab switches with UTF-8 boundary safety.
- [x] **[GUI Help Viewer] Double Help Window Width & Prevent Unwanted Wrapping**:
  - Widen the help viewer default width by 2x (1240px baseline, clamped to screen bounds) and prevent premature line wrapping with horizontal scroll support.
- [x] **[Outline Auto-Sync] Fix Missing Outline Refresh on Startup, File Open, and GUI Tab Switch**:
  - Automatically refresh/sync outline symbols via `refresh_outline` / `sync_outline_if_dirty` during `App::new`, `open_file_with_encoding`, GUI `🔖 Outline` tab switch/render, and buffer edits.
- [x] **[GUI Sync] Connect `:outline` / `F8` Key with GUI Outline Sidebar**:
  - Sync `toggle_outline()` requests (`:outline` / `F8`) with `ViviviGuiApp` so the GUI sidebar opens/toggles directly onto `SidebarTab::Outline`.
- [x] **[GUI Modal] Implement External Command Execution Dialog (`:cmd` / `:cmdexec`) in GUI**:
  - Add an `egui::Window` modal for `show_cmd_exec_dialog` supporting execution mode switching (run only / `:r!` / range replace), command input, and output preview.
- [x] **[GUI Rendering] Support Word Wrap (`:set wrap` / Settings Option) on GUI Canvas**:
  - Render soft-wrapped visual lines in the GUI monospace canvas when `self.core.wrap` is enabled, keeping cursor, click hit-testing, selection, gutter, and IME coordinates aligned.
- [x] **[GUI Sidebar] Zed-Style Hierarchical File Tree, Full-Row Hover Highlight & Single-Click Open (Files / Outline)**:
  - Extend `AsyncFileTree` with per-directory expand/collapse state and async child scanning, rendering vertical indent guide lines like Zed
  - Use full-width row hit-testing across both Files and Outline tabs for full-row hover highlight, active-row emphasis, `PointingHand` cursor anywhere on the row, and single-click open/jump
- [x] **[GUI Settings Dialog] Wider Layout, Single-Line Labels & Aligned Group Frames**:
  - Expand the settings dialog size (`920x640px`) and left category pane (`236px`), enforcing single-line labels (`TextWrapMode::Extend`) for categories, setting item labels, and keymap mode/key columns
  - Unify group frame widths in Appearance across the right pane while keeping long error messages wrapped within the fixed dialog width

---

## 4. Phase 5: Next-Gen Desktop GUI & Advanced Extensions (`vivivi-gui` / v2.0.0 Foundation)
- [x] **[OpenViVi (Qt Rewrite)] Desktop GUI (egui / eframe) Frontend (`vivivi-gui`)**
  - Cross-platform desktop GUI frontend powered by OpenGL/wgpu backend alongside existing terminal TUI (Steps 0–4 completed).
  - **Step 0**: Decoupled `vivivi-app` into a headless library (`LogicalRect`, `AppKeyEvent`, shared `App` session state).
  - **Step 1**: Tokyo Night 3-tier contrast theme & PlemolJP priority font loader (`theme.rs`, `fonts.rs`).
  - **Step 2**: 4-pane skeletal layout (top menu & multi-tab bar, collapsible left sidebar, 2-row bottom status bar & ex command line, central nested split canvas + right-side minimap).
  - **Step 3**: Shared `App` core coupling, custom `ui.painter()` monospaced grid rendering, inline Japanese IME integration (underlined preedit & OS candidate window rect sync), and floating modal windows.
  - **Step 4**: Gravity-drop character deletion physics animation (0.5s fade-out) & 0% CPU reactive idle hybrid loop (`particles.rs`).
  - *(※For detailed evaluation, framework comparison, theme styling, and prompt templates, see [GUI_DESIGN.md](./GUI_DESIGN.md))*

- [x] **[egui GUI Roadmap] Aesthetic Maturation & ViVi-Native UX Evolution (Phase 5 Expansion)**
  - *(※Design specs: see [SETTINGS_DESIGN.md](./SETTINGS_DESIGN.md) & [GUI_DESIGN.md](./GUI_DESIGN.md))*
  - **Phase 1: Aesthetic & Thematic Foundations (External TOML Themes & High-Contrast Support)**:
    - [x] Standalone external theme TOML separation (`%USERPROFILE%\.vivivi\themes\<name>.toml`)
    - [x] Standard presets implementation & dynamic menu switching (`TokyoNight`, `OpenViVi`, `ViViClassic`, `ViviviDark`, `ViviviLight`)
    - [x] Startup bootstrap pipeline (auto-deploy `%USERPROFILE%\.vivivi\` and bundled standard themes)
    - [x] Dynamic I-beam text input cursor switching on central editor canvas hover (`ctx.set_cursor_icon(CursorIcon::Text)`)
    - [x] Flat modern design tuning: line-height padding (1.3–1.5x), hairline borders (<=1px), unified widget rounding (2.0px)
    - [x] Reactive-only frame repaint on input/cursor/event to guarantee 0% idle CPU footprint
  - **Phase 2: 6-Category Configuration Infrastructure & Ephemeral Mutation Rules**:
    - [x] **[GUI] Automatic Window State Persistence (`window_state.json`) & Off-Screen Safeguard (Virtual Screen Intersection & Overflow Clamp)**
    - [x] 6-category `config.toml` persistence schema (`[general]`, `[appearance]`, `[invisibles]`, `[editing]`, `[tools]`, `[keymap]`)
    - [x] First-launch auto-generation of annotated Japanese template `config.toml`
    - [x] In-session ephemeral mutation rule for Ex commands (`:set` and `:colorscheme` only mutate memory)
    - [x] Implementation of **`:mkvivivirc`** (or `:wconfig`) command to dump active in-memory settings to `config.toml`
    - [x] Implementation of **`:source`** (or `:so`) command for live external reload
    - [x] egui flat 2-pane categorical settings GUI modal dialog
    - [x] TUI (Ratatui) centered floating settings modal with full Vi keyboard navigation
    - [x] Dedicated theme documentation (`doc/help/theme.md`)
  - **Phase 3: ViVi Signature UX Restoration & TUI Parity**:
    - [x] Coexistence of Windows-style editing (Shift+Arrow selection, Ctrl+C/V) with modal vi commands
    - [x] Selected text partial execution & external process piping
    - [x] Port shared theme logic to terminal TUI (`ratatui`)

- [x] **[OpenViVi] Minimap Overview (egui-backed)**
  - High-level bird's-eye code overview displaying viewport rectangle, click-to-scroll jump, and Viewport Culling (`vivivi-gui`).
- [x] **[OpenViVi] Gravity Drop Character Deletion Animation (egui-backed)**
  - Playful physical falling character animation upon deletions (`vivivi-gui::particles`).
- [x] **[ViVi 4 / Modern Extension] Sidebar File Explorer Async Cloud-Resilient Enhancements**
  - Implemented left-pane directory listing, parent `..` traversal, click-to-open, keyboard-driven toggle (`:tree` / `:explore` / `Ctrl-e`), and **async on-demand lazy loading with I/O timeouts & cloud placeholder safety** in `vivivi-gui` (`async_tree.rs`).
- [x] **[ViVi 3 / ViVi 4] Binary / Hex Editor Mode**
  - Hex dump + ASCII parallel view and byte-level editing (`vivivi-modes::hex`).
  - 3-column synchronized grid: address offsets (8-digit HEX), hex byte dump (16 bytes/row with 8-byte space grouping), printable ASCII preview.
  - High/low nibble editing in Hex pane, direct character typing in ASCII pane, Undo/Redo, and byte pattern search.
  - TUI (Ratatui) and GUI (egui) integration with `:hex` / `:binary` Ex command switching and statusline reporting.
- [x] **[ViVi 4] Project Visualizer Graph (Visualize / Force-Directed Graph)**
  - 2D force-directed layout graph visualizing file sizes, include dependencies, and edit freshness.
- [x] **[Visual & Brand] Official Application Icon & Native Embedding (Neo-Triple V)**
  - Adoption of "Neo-Triple V (Dynamic Asymmetric Neon)" design and asset generation (1024px PNG, 256px PNG, multi-resolution ICO, and raw RGBA stream under `assets/icons/`).
  - Native embedding into desktop GUI (`egui::ViewportBuilder::with_icon`) and Windows `.exe` binaries (`winres`).
- [ ] **[Original]** Gigabyte file (1GB+) handling (Phased approach):
  - [x] **Lv.2 (Large-File Lightweight Mode)**: Automatically throttle MiniMap, Tree-sitter, LSP, Outline, ChangeTracker, full-file CSV width scans, and full-buffer crash dump snapshots above a threshold (5MB / 50k lines) with a `[LargeFile]` status badge (manual toggle via `:largemode` / `:large`).
  - [x] **Lv.2.5 (Read-Only Lazy Loading)**: Fast `memmap2` + line-offset index read-only viewer mode for multi-hundred-MB to 1GB+ logs (auto-activated above 100MB with on-demand line decoding without modifying the core editing/undo buffer).
  - [ ] **Lv.3 (Full Editing Support)**: Piece Tree + `memmap2` backend for 1GB+ lazy loading with full editing and Undo/Redo.
- [x] **[Common (Vim / ViVi)] Read-Only Mode (`-R` / `:view` / `:set ro`)**:
  - Auto-detect OS read-only file attributes, display `🔒 [RO]` indicator & prominent top `READ-ONLY` banner, and guard against accidental edits/writes (override via `:w!` or `:set noro` / unlock button).
- [x] **[Utility] Quick Markdown Preview for Open `.md` Buffers (`:mdpreview` / `:mdp`)**:
  - Reuses the shared TUI/GUI help Markdown preview renderer to inspect open Markdown buffers in formatted view (toggleable with raw Markdown via `m` / GUI button).
- [x] **[Print Enhancement] Full Print / PDF Export & Print Preview Upgrade**:
  - Implemented paper size & orientation (A4/B5/Letter, portrait/landscape), margin presets, header/footer, line numbers, color syntax-highlighted print HTML generation, Japanese font-embedded PDF export via headless Edge/Chrome (with built-in PDF fallback), and OS native print dialog integration (`File -> Print Preview...` / `:preview` / `:pdf`).
- [x] **[Modern Extension] Tree-sitter Syntax Engine Integration**
  - Integrate AST (Abstract Syntax Tree) parsing engine via `tree-sitter` crate (`vivivi-modes::treesitter::TreeSitterEngine`, supporting 18 languages: Rust, C/C++, Python, JS/TS, JSON, Markdown, SQL, PL/SQL, Java, HTML, Bash, Go, Ruby, TOML, PowerShell, YAML, XML, Batch).
  - Accurate contextual highlighting for nested scopes, blocks, and identifiers (collaborating with builtin tokenizers through layered rendering).
  - Syntax node-based smart selection (expand/shrink visual selection by AST node via `Alt+Up` / `Alt+Down` / `Alt++` / `Alt+-`).
  - Ex commands `:smartselect [expand|shrink]` and `:ast` (AST S-expression preview inspection).
  - Incremental parsing architecture guaranteeing zero input latency during typing (`edit` / `parse_incremental` diff sync).
- [x] **[Original] LSP (Language Server Protocol) Client Integration**
  - LSP v3.17 compliant asynchronous client engine (`vivivi-modes::lsp`).
  - JSON-RPC 2.0 / Content-Length communication stream over background stdio child processes (`rust-analyzer`, `clangd`, `pyright-langserver`, `gopls`, `typescript-language-server`, `jdtls`, `solargraph`, `bash-language-server`, `taplo`, etc.).
  - Automatic `textDocument/didChange` syncing, real-time diagnostics (`textDocument/publishDiagnostics`), hover (`textDocument/hover`), cross-file definition navigation (`textDocument/definition`), and completion (`textDocument/completion`).
  - TUI/GUI integration with `:lsp start [cmd]`, `:lsp stop`, `:lsp hover` (key: `K`), `:lsp def` (key: `gd`), `:lsp comp`, and `:lsp diag` Ex commands.
- [ ] **[On Hold] [Original]** Multi-cursor editing.
  - *Note: Deferred as Vi visual block (`Ctrl-V`), substitution (`:s`), and dot-repeat (`.`) cover most multi-site editing workflows.*
- [x] **[Update Management & Operations] Update Check, Notification & In-App Self-Update Client (`moult-update`) (Medium priority)**
  - *(Note: actual `.github/workflows/release.yml` CI workflow file creation remains tracked as pending in Phase 6.)*
  - **1. Release Standards & Versioning Conventions**:
    - Strict semantic versioning (`v<Major>.<Minor>.<Patch>`). Pre-releases use `v0.1.0-alpha.1` with automated pre-release flag.
    - Standard release asset naming (`vivivi-v<X.Y.Z>-<target-triple>.zip`, e.g., `vivivi-v0.1.0-x86_64-pc-windows-msvc.zip`) and zip bundle contents: `vivivi.exe`, `README.md`, `LICENSE`, and `doc/help/` (self-contained offline help documentation).
  - **2. In-App Client Integration Protocol (Reusable Crate `crates/moult-update` for Moult Swap & Synchronized Pair Sync)**:
    - **Independent Crate Architecture (`moult-update`)**: Separated as an application-agnostic crate reusable across any custom Rust applications.
    - **Lightweight HTTP Client (`ureq`)**: tokio-free lightweight synchronous networking running in detached worker threads with 0ms UI impact.
    - **GitHub Releases API Query & Cache**: `latest` endpoint query, 24-hour rate-limit TTL, configuration-backed (`config.general.auto_update_check`).
    - **SHA256 Integrity Verification & Streaming Extraction**: Verifies checksums and safely unpacks archives into `%TEMP%`.
    - **GUI/TUI Pair Binary In-Place Replacement (Rename & Swap)**: Renames active binary to `.old` and deploys new binary while simultaneously updating the sibling executable (`vivivi.exe` / `vivivi-gui.exe`).
    - **Seamless Restart & Startup Cleanup**: Spawns fresh process and exits cleanly, automatically deleting legacy `*.old` files on subsequent launches.
    - **UI/UX & Ex Commands**: Statusline progress indicator, `:checkupdate`, `:update`, and `:restart` Ex commands.
  - **3. Package Manager (Scoop / Winget) Coexistence & Detection**:
    - Detect executable path (e.g. within `scoop\apps\vivivi\` or `WindowsApps`) to determine if installed via a package manager.
    - When managed by a package manager, inhibit in-app binary overwrites and guide users to execute `scoop update vivivi` or `winget upgrade vivivi`.
- [x] **[Quality & Extreme Performance] Benchmarking Suite (`benches/`) (Medium priority)**
  - Establish statistical benchmarking harness and HTML report generation using `criterion`.
  - Measure $O(1)$ vs $O(N)$ insertion/deletion speedup comparing GapBuffer against standard Vec on 1M chars.
  - Latency profiling for inline CSV/TSV width calculation and Migemo incremental search on 100k lines.
- [x] **[Developer Ergonomics] Standalone Executable Examples (`examples/`) (Low priority)**
  - Minimal CLI demos verifying `vivivi-core` and `vivivi-modes` logic without launching the entire TUI.
  - `gap_buffer_demo.rs` (buffer locality visualization), `keisen_combine.rs` (Unicode box drawing intersection test), `inline_csv_align.rs` (instant table formatter), and `dabbrev_runner.rs` (dynamic word expansion).
  - Ready to run via `cargo run --example <name>` and accompanied by `examples/README.md`.

---

## 5. Phase 6: Multi-Platform Expansion & Ecosystem Infrastructure
- [x] **[Distribution & CI/CD] GitHub Actions Automated Release Pipeline (`.github/workflows/release.yml`)**
  - Windows x86_64 portable zip (`vivivi.exe`, `vivivi-gui.exe`, `doc/help/`) & SHA256 checksum generation triggered on `v*` tags.
- [x] **[General Availability Criteria] TUI / GUI Edition Official GA Release Sign-off (v1.0.0)**
- [ ] **[External Package Managers] Windows Package Managers Support (Scoop / Winget) (Medium priority)**
  - **Scoop**: Create custom bucket (`scoop-bucket`) and `vivivi.json` manifest for portable, non-admin CLI/TUI distribution.
  - **Winget**: Submit package manifest to `microsoft/winget-pkgs` using `wingetcreate` for Windows 11 default package manager integration.
  - Establish release automation workflow tied to GitHub Releases (portable zip).
- [ ] **[Platform Expansion] macOS Support (Low priority)**
  - Validate and ensure compatibility for terminal TUI keybindings and future GUI under macOS.
- [ ] **[Platform Expansion] Linux Support (Low priority)**
  - Validate and ensure compatibility for terminal TUI and future GUI under Linux (X11/Wayland).
- [ ] **[On Hold] [ViVi 3 / ViVi 4] Scripting Engine Integration (Modern ViViScript via Rhai / Lua)**
  - Macro recording/playback, custom automation scripts, and external plugin scripting foundation.
  - *Note: Deferred to prioritize a lightweight single-binary design, as Vi macros, Dynamic Macro, external command piping, LSP, and TOML configuration cover practical needs.*

---

## 6. Phase 7: Candidate Features from ViVi 3 / ViVi 4 Help & Asset Analysis (Staging Pool)
*(※Extracted from analysis of ViVi 3 & 4 distribution bundles, CHM help contents, and built-in symbol definitions. To be re-categorized into respective phases later.)*

- [x] **[ViVi 3 / ViVi 4] External Command Execution Dialog & Process Piping (`cmdExecDlg` / `:!`, `:r!`)**
  - Execute external CLI commands, pipe selected text into standard input, and directly capture stdout back into the editor view.
- [ ] **[On Hold] [ViVi 3 / ViVi 4] Document Encryption & Decryption (`cryptDlg` / Password-Protected Editing)**
  - Symmetric password encryption/decryption of document buffers for secure storage of confidential notes and credentials.
  - *Note: Deferred as modern workflows typically rely on dedicated password managers or OS-level encryption.*
- [ ] **[On Hold] [ViVi 3 / ViVi 4] C/C++ Inactive `#ifdef` Block Dimming / Commenting (`defineDlg`)**
  - Define macro symbol configurations to automatically dim or format inactive `#ifdef` / `#if 0` preprocessor code blocks.
  - *Note: Deferred as a C/C++-specific legacy feature (replaceable by LSP integration such as `clangd` in modern environments).*
- [ ] **[On Hold] [ViVi 3 / ViVi 4] C/C++ Member Completion on Object/Pointer (`cpp.html` / `.` and `->` trigger)**
  - Scope and type-aware dynamic member completion triggered immediately after `.` or `->`.
  - *Note: Deferred as a C/C++-specific legacy feature (replaceable by LSP integration such as `clangd` in modern environments).*
- [x] **[ViVi 3 / ViVi 4] Trailing Whitespace Trimming (`trimming.html` / `:trim`)**
  - Automated or command-invoked removal of redundant trailing spaces and full-width whitespaces upon file saving or explicit call.
- [x] **[ViVi 3 / ViVi 4] Aggregate Crash Dump File (`crashFile.html` / `vivicrsh.out` format)**
  - Save all open unsaved buffers into a structured fallback crash dump file (`■ <path>` + line indent) upon fatal termination (also triggerable via `:crashdump`).
- [ ] **[On Hold] [ViVi 3 / ViVi 4] Automation Server & IPC External Process Control (`automation.html` / `ViVi.Application`)**
  - Expose IPC/automation interface to allow external scripts (Python, PowerShell, etc.) to command editor buffers and actions.
  - *Note: Deferred as a legacy Windows COM-era feature with low priority in modern environments.*
- [ ] **[On Hold] [ViVi 3 / ViVi 4] ViViScript Built-in API Compatibility Layer (`ViViScript.txt` / `vvsbltin.txt`)**
  - Formalize object model specifications for `View` (cursor, selection, UndoBlock, visual column map), `Document`, `String`, `DateTime`, and `File` into the scripting engine binding.
  - *Note: Deferred alongside Scripting Engine Integration.*
- [x] **[ViVi 4] One-Point Tips & Help Dialog (`onePointTipsDlg` / `:tips`)**
  - Startup or menu-triggered operational tips dialog introducing useful editor shortcuts and workflow tricks (20 built-in tips, prev/next navigation, and startup toggle persistence).

---

## 7. Bug Fixes, UI/UX Enhancements & Refactoring (From 2026-11-13 Notes)

### 🐛 Bug Fixes
- [x] **MiniMap Behavior & Rendering Issues**
  - Overall behavior and rendering are broken
  - Behavior is broken when splitting the screen vertically (top/bottom)
- [x] **Scroll Synchronization Bug**
  - Scrolling in the sidebar causes the editor's scroll position to move in sync

### ✨ Features & Enhancements
- [x] **Implement Version Display Command**
  - Allow displaying current version information via the `:version` command
- [x] **Consider Cursor Shape & Corner Radius Customization**
  - Allow changing cursor shape (block, vertical bar, underline, etc.)
  - Adjust `egui` `CornerRadius` (`Rounding`) or rendering settings so corners can be rendered sharp (right-angled) instead of rounded

### 🧹 Refactoring & Maintenance
- [x] **Split Bloated Source Files**
  - Since the scope of changes has grown large, check if any source files exceed 1,000 lines and refactor/split them if found

---

## 8. Windows Explorer Integration & Auto-Update Hardening (From 2026-12-08 Notes)

### ✨ Features & Enhancements
- [x] **Toggleable Windows Explorer Integration from Settings UI** (Implemented in `shell_integration.rs`: hybrid "Open with Vivivi" & "Open with" app registration, folder context menu, SendTo shortcut, and folder CLI launch handling)
  - **"Open with Vivivi" (Context Menu)**:
    - Register under `HKCU\Software\Classes` (`*\shell\OpenWithVivivi`, `Directory\shell\OpenWithVivivi`, `Directory\Background\shell\OpenWithVivivi`) so it can be toggled without administrator privileges (UAC), using a crate such as `winreg`
    - Set `Icon` to the executable's embedded icon (`"<exe_path>",0`) and `command` to `"<exe_path>" "%1"` (`"%V"` for directory background)
    - *Note: On Windows 11, registry entries appear in the classic context menu ("Show more options")*
  - **"Send to" (SendTo) Menu**:
    - Create/remove `%APPDATA%\Microsoft\Windows\SendTo\Vivivi.lnk` (using `IShellLinkW` / `mslnk`, etc.)
    - Supports passing multiple selected files as arguments in a single launch
  - **Settings UI Design**:
    - Show checkboxes only on Windows (file context menu / folder context menu / SendTo)
    - Read the actual OS state (registry keys / `.lnk` existence) directly rather than relying on a saved boolean in config files
    - Handle executable path changes (update/re-register when `vivivi-gui.exe` is moved)
  - **CLI Arguments & Launch Behavior**:
    - Define and verify behavior when folder paths or multiple file paths are passed via CLI arguments (e.g., opening in sidebar tree/filer, setting working directory, or integrating with an existing window)

- [x] **Production-Ready Auto-Update (`moult-update`) Design & Hardening** (Implemented: enforced SHA-256 verification, ETag 304 caching & retries, prerelease/interval/skip settings, download cancellation, install-dir permission checks & manual download fallback, unsaved-buffer E37 guard & open-tabs restart preservation, and local mock HTTP server E2E tests; cryptographic signing/SmartScreen remains future work)
  - **Strict Release Artifact Contract (GitHub Releases / CI)**:
    - Align ZIP asset naming conventions (per OS/architecture) with `moult-update` asset discovery logic
    - Automate `.sha256` checksum generation and upload in release workflows, and enforce verification (define policy when checksums are missing)
    - Define prerelease (`alpha` / `beta` / `rc`) handling (stable-only vs. selectable update channels)
  - **Networking, Security & API Rate Limits**:
    - Cache check intervals and support `ETag` / `If-None-Match` to avoid GitHub API unauthenticated rate limits (60 req/hr)
    - Safe fail-safe and retry handling for proxy environments, offline states, and timeouts
    - Evaluate future cryptographic signature verification (e.g., Minisign) and Windows SmartScreen considerations
  - **Permissions & File-Lock Edge Cases**:
    - Handle read-only installation directories such as `Program Files` (UAC elevation vs. fallback link to manual download)
    - Handle pair-binary swap contention when GUI and TUI (or multiple windows) run concurrently, and ensure reliable `.old` cleanup on next launch
  - **GUI / TUI UX, Unsaved Buffer Protection & Restart Flow**:
    - Protect unsaved (dirty) buffers before applying an update and restarting (save prompt or session backup/restore)
    - Download progress UI, cancellation support, clear error messages, and manual download fallback link
    - Configurable check frequency (on startup / daily / manual only) and "Skip this version" option
    - Preserve open files/tabs or CLI arguments across restart
  - **End-to-End Verification**:
    - Establish a real-environment E2E verification workflow (local mock server or test release) covering check → download → SHA-256 verification → swap → restart → `.old` cleanup

- [x] **Zed-Style Git Integration (Status Coloring, Gutter Diffs & Hunk Preview)** (Phases 1–3 implemented: `vivivi_modes::git` async CLI engine, file tree & tab bar coloring/badges, GUI/TUI gutter diff bars & branch summary, `]c`/`[c` hunk navigation, gutter-click & `:gitdiff`/`:hunk` diff popup, `:gitrevert` & `:gitadd`/`:gitunstage`, and real Git repo E2E tests)
  - **Backend Engine (`git` CLI-based, Async Updates)**:
    - Avoid heavy native dependencies (`git2`); invoke `git rev-parse --abbrev-ref HEAD`, `git status --porcelain=v1 -z`, and `git show HEAD:<rel_path>` asynchronously on background threads (on startup, save, and tab switch)
    - Compute real-time line-by-line diffs between cached `HEAD` text and the active `GapBuffer` in memory with zero UI lag
  - **Phase 1 (Visual Foundation)**:
    - Color-code sidebar file tree entries and tab bar items (Modified: amber/yellow, Untracked: green, `.gitignore`: dimmed, status badges `M`/`U`)
    - Render Git diff vertical bars in the left editor gutter (Added: green, Modified: blue/yellow, Deleted: red marker; both GUI and TUI)
    - Display current branch name and diff summary (e.g., `🔀 main (+12 -3)`) in the status bar
  - **Phase 2 (Diff Inspection & Navigation)**:
    - Jump between diff hunks with `]c` / `[c`
    - Inspect before/after hunk diffs (red/green highlights) via gutter click or `:gitdiff` / `:hunk` popup/preview
  - **Phase 3 (Optional Basic Git Actions)**:
    - Per-hunk revert and lightweight staging (`git add`)

- [ ] **AI API-Powered Translation & Summarization (Tooltip, Markdown Preview & Save)**
  - **Backend Architecture (Pluggable Providers via Existing `ureq`)**:
    - Standardize on **AI APIs (Gemini API / OpenAI-compatible API)** to handle both translation and summarization with high accuracy, while supporting **local LLMs (Ollama / LM Studio)** through the same interface
    - Configure `endpoint`, `model`, and `api_key_env` (environment variable reference only; no raw keys) in `config.toml`, running requests asynchronously on background threads
    - Support chunked processing for large documents and clearly indicate the active target (local vs. cloud)
  - **Phase 1 (Selection Translation Tooltip)**:
    - Trigger translation from character/line selection (Visual / VisualLine) via shortcut (e.g., `Alt+T`) or context menu
    - Display results in a floating tooltip reusing the LSP hover popup mechanism (`⏳ Translating...` spinner, copy button, dismiss on `Esc` or cursor move)
  - **Phase 2 (Full-Document Translation / Summarization & Save)**:
    - Run `:translate` / `:summarize` (or via `Tools` menu) and render results in the existing Markdown preview modal
    - Add **Save to file (`s`)** and **Open in new tab (`t`)** actions directly inside the preview modal
  - **Phase 3 (UX Enhancements)**:
    - Streaming output, target language toggle (JA ⇄ EN), and context menu integration

- [ ] **[On Hold] Headless `vivivi` Invocation from AI Agents (CLI Subcommands / MCP Server)**
  - **Overview**: Leverage the headless design of `vivivi-core` / `vivivi-modes` so external AI agents can invoke `vivivi`'s text-processing engines as tools (currently on hold)
  - **Potential Use Cases**:
    - Reliable charset/newline detection and safe conversion (e.g., `vivivi --detect-encoding <file>`)
    - Headless Markdown-to-A4 PDF export (e.g., `vivivi --export-pdf in.md out.pdf`)
    - Exposing Tree-sitter outline extraction, inline CSV alignment, and ToDo scanning via CLI or MCP

- [ ] **[On Hold] Integration of Companion Tools (MyNKF / MyMsg / MyTree) into `vivivi`**
  - **MyNKF Integration (Batch Encoding & Newline Conversion)**: Combine with `vivivi-core`'s encoding detection to support directory-wide batch charset/newline conversion (e.g., `:nkf`) directly inside `vivivi`
  - **MyMsg Integration (Always-on-Top Popup Notifications & Reminders)**: Integrate with the companion lightweight popup notification tool `MyMsg` (`egui/eframe`, always-on-top popups, `--delay`/`--interval`/`--at` timers, and OS toast notifications) to trigger build/command completion alerts or work reminders (e.g., `:notify` / `:remind`) directly from `vivivi`
  - **MyTree Integration (Enhanced Tree View)**: Reuse `MyTree`'s fast, feature-rich directory tree engine (`.gitignore` filtering, line/size summaries, structured output, etc.) for `vivivi`'s sidebar and tree views

- [x] **Mermaid Diagram Rendering in Markdown Preview (Zed Approach: Pure-Rust SVG + Rasterization + Click-to-Zoom)**
  - **Zero Startup Impact**:
    - Lazily initialize the font database only when Markdown preview (`:mdpreview` / `:mdp`, `:help`) encounters a ```` ```mermaid ```` block, and cache textures keyed by `(code hash, theme palette, DPI scale)` with LRU eviction and a 4096px max-side safety guard
  - **Zed Approach (`mermaid-rs-renderer` + `resvg`, Scoped to `vivivi-gui`)**:
    - Browser-less, offline millisecond rendering supporting up to 23 diagram types, automatic light/dark `GuiPalette` theming, Japanese font support reusing existing font discovery (`PlemolJP` / `BIZ UD Gothic`), and safe raw-code fallback on parse errors (`crates/vivivi-gui/src/mermaid.rs`)
    - Auto-fit display to preview width, per-block Diagram/Code toggle, and a **click-to-zoom / actual-size (100%) viewer modal** with fit/actual/custom zoom, scrolling, and isolated `Esc` close
  - **Next Phase (Future Enhancement)**:
    - [x] Embed generated SVG diagrams directly into Markdown Print / PDF HTML output (implemented in `print_engine.rs` with print-friendly light theme inline SVG embedding and safe raw-code fallback on syntax errors)

- [ ] **Background `cargo check` / Diagnostics Integration (On Hold / Deferred)**
  - **Policy**: Deferred for now to preserve fast startup, low CPU/memory footprint, and avoid `target/` lock contention; use manual `:! cargo check` when needed
  - **Future Design**: Opt-in setting (default OFF), triggered asynchronously on file save, feeding warnings/errors into gutter markers and Quickfix navigation

- [ ] **Integrated Terminal Pane (Under Consideration)**
  - **Evaluation**: Weigh startup speed, binary size, and maintenance cost of Windows ConPTY (`portable-pty`) + VT100 emulation against external terminals and `:!` command execution
  - **Proposed Design**: Collapsible bottom panel (e.g., toggle with `` Ctrl+` ``) with **lazy shell initialization on first open** so normal editor startup speed remains unaffected
  - **Phased Implementation Plan (for a VSCode / Antigravity IDE-style interactive terminal)**:
    - [ ] **Step 1 (MVP)**: Single terminal (`pwsh`) lazy launch, interactive I/O, resize handling, and clean process shutdown
    - [ ] **Step 2 (Usability)**: Scrollback buffer, mouse text selection & copy/paste, and Japanese IME input refinement
    - [ ] **Step 3 (Extensions)**: Multiple terminal tabs, shell selector (`pwsh` / `cmd`, etc.), and clickable URL navigation

- [ ] **[On Hold] High-Resolution & Syntax-Colored MiniMap (Offscreen Texture Cache)**
  - **Policy**: Deferred for now since the current ultra-lightweight single-color line rendering (1 line = 1 horizontal bar) is sufficient for practical use
  - **Future Design**: Rasterize 1–2px token-colored dots into an offscreen `ColorImage` texture only when the buffer revision changes, keeping per-frame rendering cost to a single textured quad

- [x] **Archive File Listing & Read-Only Viewer (`.zip` / `.tar.gz`)** (Phase 1 implemented: `vivivi_modes::archive` `.zip` magic-byte detection, Shift-JIS filename decoding, ZIP-bomb/path-traversal guards, Vim `zip.vim`-style read-only listing buffer, and `Enter`/double-click read-only tab viewing)
  - **Phase 1 (`.zip` Entry Listing & Read-Only Viewing)**: Done
    - Reuses the existing workspace `zip` crate to detect archives by extension + magic bytes (`PK\x03\x04`) and displays entry listings (path, size, timestamp) in a read-only buffer
    - Extracts selected entries in memory and opens them in a read-only tab (`archive.zip::path/to/file [RO]`) with `vivivi-core` automatic encoding detection and syntax highlighting based on the inner file extension
    - Handles Windows Shift-JIS (CP932) filenames in legacy ZIPs, enforces ZIP-bomb guards (50 MB decompressed size & 10,000 entry limits), sanitizes path traversal entries, and gracefully reports encrypted/corrupted archives
  - **Phase 2 (Additional Formats & Extraction / Future Enhancement)**:
    - [ ] Local extraction for selected entries or full archives, `.tar` / `.tar.gz` / `.tgz` / `.gz` support, and nested archive browsing

- [x] **Sidebar "Files" Tree Folder Context Menu ("Open Folder as Root")**
  - **Overview**: Added a right-click context menu to folder rows in the left sidebar "Files" tab (`attach_folder_context_menu`) with an "Open Folder (Set as Root)" action that sets the selected folder as the tree root directory (via `navigate_sidebar_dir` + Git repository status refresh)

- [x] **QuMaEditor-Style Zen Mode (Distraction-Free Writing Mode)** (Step 1 & Step 2 Complete)
  - **Overview**: Introduce a Zen mode to `vivivi` that hides surrounding UI chrome (menu bar, tab bar, sidebar, status bar, etc.) and centers the editor body for distraction-free writing
  - **Phased Implementation**:
    - [x] **Step 1 (Zen Mode Core + Pomodoro Timer)**: Toggle centered distraction-free layout via `F11` or `View > Zen Mode`, hiding chrome/minimap with a floating top-right Pomodoro timer (`25:00` work / `05:00` break cycles, start/pause/reset/completion status)
    - [x] **Step 2 (Ambient Sound)**: Added asset-free procedural synthesis (`cpal` lazy-initialized output stream) with 5 color noises (White, Pink, Brown, Grey, Green), gentle high-frequency roll-off, ultra-slow subtle drift, light stereo crossfeed, play/stop toggle, and volume slider in the Zen overlay

- [x] **Grep Search & Jump-to-File from Search Results**
  - **Overview**: Added a "🔍 Search" tab (`SidebarTab::Search` / `Ctrl+Shift+F` / Tools menu) in the left sidebar supporting directory/extension filtering, case-sensitivity toggle, and direct click-to-open navigation to the matched file and line/column

- [x] **TSV Support in CSV Mode (Table View & Editing)**
  - **Overview**: Extended CSV mode to support `.tsv` (tab-separated) files with automatic `Delimiter::Tab` detection on open, `[TSV]` status bar badge in TUI/GUI, and `Toggle TSV Mode` (`:tsv`) in the GUI Edit menu

- [x] **Japanese GUI Menu Localization (Settings Toggle, Japanese Default)**
  - **Overview**: Added `GeneralConfig::menu_language` (defaulting to `"ja"`) with a Japanese/English selector in the Settings dialog ("General"), localizing the top menu bar and all dropdown menu items

- [x] **Document Diff / Side-by-Side Comparison Feature**
  - **Overview**: Implemented a Side-by-Side Diff viewer modal (`Tools > Compare Documents (Diff)...`) supporting open tab selection, auto-detected encoding file loading, left/right swap, and color-highlighted additions/deletions

- [x] **Add Zed-Style Color Theme**
  - **Overview**: Added modern, high-readability Zed editor-inspired color themes (`zed-one-dark` / `zed-one-light`) to the built-in theme presets (with TOML bootstrapping and `:theme` lookup)

- [x] **Sidebar "Files" Tree Protected Junction Folder Handling**
  - **Overview**: When clicking to expand or navigate into Windows protected compatibility junctions (such as `All Users` or `Default User`), show a clear status notification instead of silently failing or appearing empty due to Access Denied errors

- [x] **CSV / TSV Mode Status Label & Menu Checkmark Cleanup**
  - **Overview**: Fix mixed `[CSV]` / `TSV` status messages (e.g., `"TSV モード: 有効 [CSV] ..."`) so TSV mode consistently displays `[TSV]`, and fix the GUI Edit menu so selecting TSV mode does not also check "Toggle CSV Mode" (make checkmarks exclusive by delimiter: Comma vs Tab)

- [x] **2-Pane Filer Default Directory When No File Is Open**
  - **Overview**: Fix the issue where opening the 2-pane filer (`:filer`) on an unnamed buffer shows nothing; default to opening the current root/working directory instead

- [x] **Fix Keyword Input in Sidebar Grep Search**
  - **Overview**: Fix the issue where keyboard input is not received by the search query `TextEdit` in the sidebar "🔍 Search" tab so users can type search keywords normally

- [x] **Expand Zen Mode Editor Width to Full Window Width**
  - **Overview**: Remove or relax the `zen_max_width` side-margin restriction in Zen mode (`F11`) so the editor fills the full window width



