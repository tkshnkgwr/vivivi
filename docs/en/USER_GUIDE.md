# vivivi: User Guide (USER_GUIDE)

This document provides a comprehensive operational guide for `vivivi`, covering basic editing, multi-window navigation, signature ViVi assists, macros, and AI integration.

---

## 1. Basic Operations & Modes

| Mode Name   | Switch Key                      | Cursor Shape  | Responsibilities & Actions                                                           |
| :---------- | :------------------------------ | :-----------: | :----------------------------------------------------------------------------------- |
| **Normal**  | `Escape`                        |     Block     | Navigation, deletion, yanking, and command entry                                     |
| **Insert**  | `i`, `a`, `o`, `O`              |   Bar (`|`)   | Regular typing & Tab key insertion (continuous typing merged into single undo)       |
| **Replace** | `R`                             | Underline (_) | In-place character overwrite (Tab key replaces with tab, returns to Normal on `Esc`) |
| **Visual**  | `v` / `V` / `Ctrl-v` (`Ctrl-q`) |     Block     | Character-wise / Line-wise / Rectangular block selection (`Ctrl-q` alias supported)  |
| **Command** | `:`                             |     Block     | Save (`:w`), quit (`:q`), substitute (`:s`), ex commands                             |

> [!NOTE]
> **Dynamic Terminal Cursor Synchronization**: Following Vim/Gvim tradition, the native terminal cursor shape automatically changes (Block, Bar, or Underline) based on the active editing mode. It reliably resets to your terminal's default shape upon exit or abnormal termination.

> [!TIP]
> **Horizontal Scrolling & Line Wrap Control for Long Lines**:
> The default mode is `:se nowrap` (horizontal scrolling). For lines exceeding screen width (e.g. > 80 columns), the viewport automatically and smoothly scrolls horizontally as the cursor moves or jumps to line ends (`$`). It computes true visual widths (Visual Column via `UnicodeWidthChar`) for multi-byte characters and tabs, clipping text cleanly without visual artifacts.
> To toggle line wrapping at the screen edge on the fly, run `:se wrap` (`:set wrap`). Revert back to horizontal scrolling via `:se nowrap` (`:se wrap?` to query status).

### 1.2 Coexistence with Windows-Style Editing
Alongside modal Vi commands, familiar Windows shortcut keys operate transparently across all modes:

| Shortcut Key         | Action                                                                              |
| :------------------- | :---------------------------------------------------------------------------------- |
| `Shift + Arrow keys` | Anchors at cursor and begins Visual mode, intuitively expanding/shrinking selection |
| `Ctrl+C`             | Copies (yanks) selection to system clipboard and safely returns to Normal mode      |
| `Ctrl+X`             | Cuts selection to system clipboard                                                  |
| `Ctrl+V`             | Pastes system clipboard text in Insert mode and Windows key preset                  |
| `Ctrl+A`             | Selects entire buffer in Visual Line mode                                           |
| `Ctrl+Z` / `Ctrl+Y`  | Undo and Redo operations across Insert and Normal modes                             |
| `Ctrl+S`             | Instant buffer write (equivalent to `:w`)                                           |
| `Ctrl+,`             | Opens Preferences dialog (GUI: 2-pane modal / TUI: centered floating panel)         |

---

## 2. Advanced Modes & Navigation

### (1) Inline CSV/TSV Mode
- Toggle via `:csv` / `:tsv` (or automatically on opening `.csv` / `.tsv` files) to dynamically calculate maximum column widths and align tables inline (auto-recalculated on edits and mode switches).
- **GUI ViVi 4-Style Table Grid View**: Renders a top column ruler synchronized with horizontal scrolling, theme-aware alternating zebra row backgrounds, horizontal/vertical cell grid lines (hiding raw commas), and right-aligned numeric / left-aligned text cells.
- Enclosing quotes (`"`, `'`) are transparently hidden during viewing, revealing raw text only on the active cursor line for editing.

### (2) Box-Drawing (Keisen) & Protected Edit
- **Toggle Mode**: `F5` or `:keisen`
- **Draw Borders**: `Ctrl + Arrow keys` or `Alt + Arrow keys`
  - Overhauled corner-joining algorithm eliminates dangling stubs, automatically forming clean, geometric corners (`┌`, `┐`, `└`, `┘`).
  - Drawing downwards past the buffer end automatically expands lines with newlines and padding.
- **Erase Borders**: `Shift + Arrow keys` (re-evaluates and repairs adjacent junctions).
- **Normal Cursor Navigation**: When Keisen mode is active, bare arrow keys and `h`/`j`/`k`/`l` move the cursor normally without drawing.
- **Protected Edit & Deletion**:
  - Typing inside boxes automatically contracts trailing spaces to preserve the right border (accounting for 1-column ASCII and 2-column wide characters).
  - Deleting text inside boxes—via `Backspace`/`Delete` in Insert mode or `x`/`X` in Normal mode—automatically inserts space before the right border to maintain dimensions.
- **Box Text Alignment**: `:align left`, `:align center`, `:align right`.

### (3) Multi-Window Splits (Nested Tree)
- **Horizontal Split**: `Ctrl-w s` or `:split` (`:sp`)
- **Vertical Split**: `Ctrl-w v` or `:vsplit` (`:vs`)
- **Vim-Compatible Nested Tree**: Window layouts are managed via a binary tree (`WindowTreeNode`). Splitting vertically after a horizontal split only divides the active pane rather than turning the whole screen into 3 columns.
- **Independent Scrolling & Cursor**: Each pane maintains its own independent scroll offsets (vertical & horizontal) and cursor coordinates without unwanted sync.
- **Geometric Focus Navigation**: Move focus via `Ctrl-w h/j/k/l` (Left, Down, Up, Right) based on true screen coordinates, or `Ctrl-w w` to cycle.
- **Close Window**: `Ctrl-w c` or `:close` (`:q`)
- **Maximize Active Window**: `Ctrl-w o` or `:only`

### (4) Symbol Outline Pane (`F2`, `F8`, `:outline`)
- Press `F2`, `F8`, or run `:outline` to toggle a 30-column code outline tree on the left pane.
- Focus automatically moves to the outline tree upon opening. Navigate with `j`/`k` and press `Enter` to jump immediately to the target line in the editor.
- Press `Tab` or `Esc` to return focus smoothly to the editor while keeping the outline pane open.
- Extracts Markdown headers (`#`), Rust symbols (`fn`, `struct`, `impl`), C/C++, and Python functions.

### (5) Search, Highlighting (`hlsearch`) & Romaji Search (Migemo / `g/`)
- **Romaji Search (Migemo)**:
  - In Normal mode, type `g/` (or run `:migemo <query>`) followed by Romanized text (e.g. `g/kensaku`) to search directly for Japanese Kanji/Kana matches without toggling your IME.
  - **Built-in SKK Dictionary**: Standard common Japanese vocabulary is embedded in the binary; works out of the box with zero external configuration.
  - The viewport automatically scrolls to bring matched lines into view.
- **Standard Search**: `/pattern` (forward), `?pattern` (backward), `*`/`#` (exact word match under cursor).
- **Accurate Head Landing**: Cursor always positions precisely on the very first character of the matched token.
- **Real-Time Highlighting (`hlsearch`)**: All in-viewport match occurrences are highlighted in bold black on yellow-orange.
- **Clearing Highlights**: Run `:noh`, `:nohl`, `:nohlsearch`, or double-press `Esc` (`Esc` twice in quick succession) in Normal mode to dismiss highlights.
- Navigate matches with `n` and `N`.

### (6) Clipboard History Dialog (`F6`, `:cbhist`)
- Press `F6` or execute `:cbhist` to open an interactive history list of past yanks and copies.
- Browse with `j`/`k` and press `Enter` to paste into the cursor position.

### (7) Batch Character Conversion (`conv`)
- Full-width $\to$ Half-width: `:hankaku`
- Half-width $\to$ Full-width: `:zenkaku`
- Hiragana $\to$ Katakana: `:katakana`
- Katakana $\to$ Hiragana: `:hiragana`
- Half-width Kana $\to$ Full-width: `:zenkata`
- Full-width Kana $\to$ Half-width: `:hankata`
- Case Conversion: `:toupper` / `:tolower`

### (8) Box Selection Math (`calc`)
- Select numbers in a visual block (`Ctrl-v`) and run `:calc` or `:sum` / `:total`.
- Automatically calculates Count, Sum, Average, and Standard Deviation, copying metrics to the clipboard.

### (9) ViVi-Exclusive Vi Command Extensions & Navigation
- **fFtT Full-width Character Matching**: Type ASCII alphanumeric or symbols in `f`, `F`, `t`, `T` to transparently match both ASCII and full-width Japanese characters (digits, brackets `（）`, punctuation `：！`). Repeat with `;` (forward) and `,` (reverse).
- **Word Search Under Cursor & Matching**:
  - `*` / `#`: Exact word match (`\bword\b`) forward / backward.
  - `g*` / `g#`: Partial word match without word boundaries forward / backward.
  - `g<` / `g=`: Prefix / suffix word match forward.
- **Numeric & Alpha Increment/Decrement & Toggle**:
  - `#+` / `##`: Increment number (`+1`) or advance letter (`a` $\to$ `b`).
  - `#-`: Decrement number (`-1`) or reverse letter (`b` $\to$ `a`).
  - `#!`: Toggle boolean identifier (`true` ⇄ `false`, `yes` ⇄ `no`, `on` ⇄ `off`).
- **Last Edit Coordinate Jump & Text Duplication**:
  - `@`: Instantly jump back to the exact coordinate of the last text modification.
  - `'@` / `` `@ ``: Jump to the line where the last edit occurred.
  - `=<char>`: Replicate characters from the line above up to `<char>`.
- **Marks**:
  - `ma` - `mz`: Set local buffer mark.
  - `mA` - `mZ`: Set global workspace mark preserving file path.
  - `'a` / `` `a ``: Jump to mark coordinate.
  - `:marks`: View list of active marks.
- **Tag Jump**:
  - `Ctrl-]` / `:tag <name>`: Jump to declaration/definition via `tags` file or AST outline analysis.
  - `Ctrl-t` / `Ctrl-[`: Pop tag stack and return to previous location.
  - `:tags`: Display list of tag jump history stack.

---

## 3. Signature ViVi Editing Assists & Macros

### (1) Text Alignment (`:align <target>`)
- **Commands**: `:align =`, `:align :`, `:align ,`, `:align //`
- Aligns multiple lines or visual selection vertically at the target separator character.

### (2) Renumbering (`:renumber [start] [step]`)
- **Commands**: `:renumber [start] [step]` or `:renum`
- Automatically renumbers numbered lists (`1.`, `2)`, `(1)`, `[1]`) with customizable starting index and step increment while preserving indent levels.

### (3) Batch Head/Tail String Insertion (`:insbeg`, `:insend`, `:begend`)
- **Insert at Head**: `:insbeg // ` (prepends string after indent, skipping blank lines)
- **Insert at Tail**: `:insend ;` (appends string to line ends)
- **Enclose Lines**: `:begend <li> </li>` (encloses lines in matching tags/brackets)

### (4) Dynamic Word Completion (dabbrev / `Ctrl-l`, `Ctrl-m`)
- In Insert mode, type a prefix and press `Ctrl-l` to cycle through in-buffer word candidates forward (`Ctrl-m` backward).

### (5) Static Abbreviation Expansion (abbrev / `Ctrl-;`, `Alt-;`, `F4`)
- In Insert mode, type a keyword (`fn`, `struct`, `hw`) and press `Ctrl-;` (or `Alt-;` / `F4`) to expand boilerplate snippets.
- Register custom keywords on the fly: `:abbrev <key> <value>`.

### (6) Dynamic Macro (Masui Repeat / `Alt-m`, `Ctrl-Alt-m`)
- Requires zero prior recording setup.
- Repeat any edit twice, then press `Alt-m`: the editor automatically infers recurring keystroke patterns (XX) and re-executes the edit.

### (7) Lexical Edit Prediction (LexEdit / `Ctrl-j`)
- Tracks word substitutions and renames.
- Press `Ctrl-j` on a matching variable to infer and apply the next edit automatically.

### (8) Zen-Coding (Emmet) Expansion (`Ctrl-,`, `Alt-,`, `:zen`)
- In Insert mode, type HTML abbreviations (`ul#nav>li*3>a`) and press `Ctrl-,` to expand into structured HTML tags.

### (9) Keyboard Macro Record & Playback (`Ctrl-Alt-r`, `Ctrl-Alt-p`, `F9`, `F10`)
- **Record**: Toggle recording with `F9` or `Ctrl-Alt-r`.
- **Replay**: Replay recorded sequence with `F10` or `Ctrl-Alt-p`.
- Fully compatible with standard Vi register macros (`qa` ... `q`, `@a`).

### (10) Expression Substitute (`:s/pattern/expression/e`, `:%s/pattern/expression/e`)
- **Command**: `:s/pattern/expression/e` or `:%s/pattern/expression/e`
- **Description**: Dynamically evaluates the replacement expression as arithmetic or script operations.
- **Examples**:
  - **Calculate Tax / Markup (+10%)**:
    `:%s/price: (\d+)/"price: " + int($1 * 1.1)/e`
  - **Sequential Renumbering**:
    `:%s/item/"item_" + $i/e` (replaces with `item_1`, `item_2`, ...)
  - **Line Number Prefixing**:
    `:%s/^/"Line " + $line + ": "/e`

### (11) External Process Piping, Reading, Filtering & Execution Dialog (`:!`, `:w !`, `:r !`, `:[range]!`, `:cmdexec`)
- **Execute External Shell Commands (`:!<cmd>`)**:
  - Run CLI commands directly (e.g. `:!cargo test`, `:!dir`) from the command line and view outputs.
  - When visual selection is active, running `:!` feeds the selected lines directly into the command's standard input (stdin).
- **Buffer Piping (`:w !<cmd>`)**:
  - Run `:w !python` or `:w !clip` to pipe the entire buffer or active selection into the stdin of an external process without modifying or saving the file to disk.
- **Read Command Output into Buffer (`:r !<cmd>`)**:
  - Execute `:r !dir /b` or `:r !date /t` to run an external command and directly insert its stdout below the current cursor line.
- **Line Range Filter Replacement (`:[range]!<cmd>` / `:'<,'>!<cmd>`)**:
  - Run `:%!sort` or visual selection `:'<,'>!sort` to pass target lines to external stdin and replace the range with process stdout.
- **External Command Execution Dialog (`:cmdexec`, `:cmd`)**:
  - Interactive modal dialog to execute commands, preview outputs, and insert/replace buffer content conveniently.

### (12) Trailing Whitespace Trimming (`:trim`)
- **Trim All Trailing Whitespace (`:trim` / `:%trim`)**:
  - Automatically identifies and strips trailing half-width spaces, tabs, and full-width spaces (`\u{3000}`) across the entire buffer.
  - Fully undoable via a single `u` keystroke.
- **Target Mode Arguments**:
  - `:trim half`: Strips half-width spaces and tabs only (preserves full-width spaces).
  - `:trim zenkaku`: Strips full-width spaces only.
- **Range Trimming**:
  - `:'<,'>trim`: Trims lines within the active visual selection.
  - `:10,30trim`: Trims lines within the specified line range.
- **Automatic Trimming on Save (`trim_on_save`)**:
  - `:set trim` (or `:set trim_on_save`): Automatically strips trailing whitespace prior to saving the buffer on `:w`.
  - `:set notrim` (or `:set notrim_on_save`): Disables automated trimming on save.

---

## 4. AI Integration (`:ai`)

- **Natural Language Transforms**: `:ai <instruction>` (refactors selected code or active block).
- **Commit Message Generation**: `:ai commit` (synthesizes conventional commit messages from `git diff`).
- **Architecture**: See [`docs/ja/AI_INTEGRATION_DESIGN.md`](../ja/AI_INTEGRATION_DESIGN.md).

---

## 5. Help Viewer (`F1`, `:help`)

- Press `F1` or execute `:help [topic]` (e.g. `:help keisen`, `:help calc`, `:help tools`) to read built-in manuals.
- Scroll with `j`/`k` and dismiss with `q` or `Esc`.

---

## 6. Tools & File Management User Guide (ViVi 3 / ViVi 4 Compatible)

### (1) Persistent Undo
- **Automatic Behavior**: Undo history is automatically saved to `.<filename>.undofile` upon write (`:w`) and restored when reopened, allowing edits to be undone across editor sessions.
- **Manual Commands**:
  - `:undofile save [path]`: Manually save current undo history.
  - `:undofile load [path]`: Manually restore undo history from file.

### (2) Differential Revision Backup & Lightweight Blame (DiffLog)
- **Automatic Behavior**: Every overwrite save appends a Unified Diff and timestamp to `.<filename>.difflog`.
- **Revision History**: Run `:difflog` to view timestamps and line delta counts for all saved revisions.
- **Past Revision Restore**: Run `:difflog restore <generation>` to restore buffer content to any previous revision.
- **Lightweight Blame**: Run `:blame` to inspect which revision/timestamp each line originated from.

### (3) Template Auto-Loading
- When opening a new non-existent file, automatically searches for `.template.<ext>` in the target and parent directories.
- Automatically expands macros like `%FileName%`, `%FileBase%`, `%Ext%`, `%Date%`, `%Time%`, `%UserName%`, and `%Cursor%`.

### (4) In-Code ToDo Extractor (`:todo`, `:undone`)
- **Commands**: `:todo [dir]` or `:undone [dir]`
- Scans current buffer or directory for tags like `TODO`, `FIXME`, `BUG`, `UNDONE`, `HACK`, `NOTE`, and `XXX`.
- Lists filenames, line numbers, and comments for quick navigation.

### (5) Code Folding (`z` commands)
Folds code blocks based on indentation hierarchy.
- **Keybindings**:
  - `zc`: Close fold under cursor.
  - `zo`: Open fold under cursor.
  - `za`: Toggle fold open/close.
  - `zM`: Close all folds across entire buffer.
  - `zR`: Open all folds across entire buffer.
  - `z<lvl>`: Fold blocks deeper than specified level (e.g., `z2`).
- **Ex Command**: `:fold <toggle|close|open|all|none>`

### (6) Fast Project Grep Search (`:grep`)
- **Command**: `:grep <pattern> [dir]`
- Fast recursive search combining single-open file reading with parallel worker search (16+ files). Automatically skips binaries and dot-prefixed hidden entries, and supports custom exclusion folders/wildcards via `[tools].grep_exclude_patterns` (default: `["target", "node_modules", "build", "dist"]`, supporting `*` / `?` and relative paths).
- **Navigation**:
  - `:cnext` or `:cn`: Jump to next match.
  - `:cprev` or `:cp`: Jump to previous match.

### (7) 2-Pane Directory Browser (Filer / `:filer`)
- **Command**: `:filer [path]`
- Dual independent directory panes.
- **Controls**:
  - `Tab`: Switch focus between left and right panes.
  - `j` / `k`: Move cursor.
  - `Enter`: Navigate directory (or `..` to go up) / open selected file.
  - `Space`: Multi-select items.
  - `c`: Copy selected items to opposite pane directory.
  - `m`: Move selected items to opposite pane directory.
  - `d`: Delete selected items.

### (8) Project Management & Batch Tags (`:maketags`)
- **Command**: `:maketags [dir]`
- Scans workspace files and generates ctags-compatible `tags` files for instant symbol navigation with `Ctrl-]`.

### (9) Print Preview & Standalone PDF Export (`:preview`, `:pdf`)
- **Print Preview**: Run `:preview [width]` or `:print [width]` (40–240 columns, default 80) for a paginated A4 preview modal with line numbers, headers, and footers. Scroll with `j`/`k` (1 line), `d`/`u` (10 lines), `g`/`G` (top/bottom), adjust width dynamically with `-`/`+` (`[`/`]`) or the GUI toolbar (`-10`/numeric input/`+10`/presets) with horizontal scroll, press `p` to export PDF, and exit with `Esc` or `q`.
- **Direct PDF Export**: Run `:pdf [path]` to export standard PDF 1.4 documents directly to disk using the current preview column width without any external tools or libraries.

---

## 7. Advanced Power Tools & Hardening (Phase 4.8)

### (1) Multi-Tab Buffer Management (Tab Bar UI)
Work with multiple files and buffers across dedicated tab pages. When two or more tabs are open, an interactive tab bar is automatically rendered along the top edge of the terminal.
- **Keybindings**:
  - `gt`: Switch to next tab (loops back from the last tab to the first).
  - `gT`: Switch to previous tab.
  - `[count]gt`: Jump directly to tab index (e.g., `2gt`).
- **Ex Commands**:
  - `:tabnew [file]` / `:tabe [file]`: Open a new tab page (optionally loading a file).
  - `:tabclose` / `:tabc`: Close current tab page.
  - `:tabnext` / `:tabprev`: Switch to next / previous tab.
  - `:tabonly` / `:tabo`: Close all tab pages except the current one.
  - `:q` / `:q!` / `:wq` / `:wq!` / `:x` / `:x!`: When multiple tabs are open, closes only the current tab; when on the last remaining tab, exits the application.
  - `:qa` / `:qall` / `:qa!` / `:qall!` / `:wqa` / `:wqall` / `:xa` / `:xall`: Closes all open tabs and exits the application.
- **Multi-File CLI Startup**:
  - Launching with multiple file arguments (`vivivi [OPTIONS] [FILE...]`) opens each specified file in its own tab and activates the first tab. Passing `-R` applies read-only mode to all opened tabs.

### (2) Visual Block Column Operations
Perform multi-line columnar editing on `Ctrl-v` block selections:
- `I<text>Esc`: Prepend text across all selected lines simultaneously.
- `A<text>Esc`: Append text to the end of all selected block lines.
- `c<text>Esc`: Replace rectangular block with entered text.
- `r<char>`: Fill entire block area with specified character.
- `d` / `x`: Delete block columns and shift trailing text leftward.

### (3) Configuration File, Themes & Preferences (`config.toml`)
Persist user preferences and key mappings in `%USERPROFILE%\.vivivi\config.toml` (or `~/.vivivi/config.toml`).
- **6 Core Setting Categories**:
  - `[general]`: Clipboard sync, backup intervals, etc.
  - `[appearance]`: Themes, line numbers, wrapping, minimap, particle drops, etc.
  - `[invisibles]`: Full-width space highlights, tab symbols, newline glyphs, etc.
  - `[editing]`: Tab stop width, soft tabs, keisen border protection, etc.
  - `[tools]`: External Grep engine, diff viewer, DiffLog backups, etc.
  - `[keymap]`: Custom key remapping definitions.
- **Preferences Dialog**:
  - Run `:preferences` (or `:pref`, `:settings`, `:dialog`, `Ctrl+,`) to open the interactive 2-pane GUI modal dialog or centered floating TUI preferences modal.
- **Color Theme Switching (`:colorscheme`)**:
  - Switch active themes dynamically via `:colorscheme <name>` (or `:colo <name>`) with 13 built-in presets (`tokyo-night`, `openvivi`, `vivi-classic`, `vivivi-dark`, `vivivi-light`, `zed-one-dark`, `zed-one-light`, `desert`, `gruvbox-dark`, `molokai`, `solarized-light`, `nord`, `catppuccin-mocha`). Query active theme with `:colo?`.
- **In-Memory Ephemeral Mutation & Persistence**:
  - Command-line `:set` and `:colorscheme` updates mutate only in-memory state during the session.
  - To save active settings permanently, run **`:mkvivivirc`** (or `:wconfig`).
  - To reload configuration from disk live, run **`:source`** (or `:so`).
- **Dynamic Reloading**: Run `:source` (or `:so`, `:config`) to reload settings from disk on the fly.
- **Runtime Options & Version Info**: `:set number` / `:se nu` / `:se nonu` (line numbers), `:set wrap` / `:se wrap` / `:se nowrap` (line wrapping), `:set relativenumber` / `:se rnu`, `:set tabstop=4` (`:se ts=4`), `:set clipboard=unnamed`, `:set minimap` / `:set nominimap`, `:set particles` / `:set noparticles`, `:set cursor_shape=<auto|block|beam|underline>`, `:set cursor_radius=<px>` (default `0.0` for sharp corners), etc. Query current values by appending `?` (e.g. `:se wrap?`, `:se cursor_shape?`). Run `:version` (`:ver`) to display crate version and build info.

### (4) Early Encoding Auto-Detection & Format Conversion
- **Ultra-Fast Early Detection**: Upon opening a file, BOM detection and exclusive signature bytes (Shift_JIS trails, EUC-JP kana, UTF-8 sequences) resolve character encoding on the very first character, while 3 consecutive identical endings resolve line format (CRLF / LF / CR) immediately. The active status appears in the bottom-right status bar (e.g. `[UTF-8/CRLF/...]`).
- `:e ++enc=<enc> [file]`: Reopen file forcing specified encoding (`utf-8`, `sjis`, `euc-jp`).
- `:set fenc=<enc>`: Set encoding format for subsequent saves (`:set fenc?` queries active encoding). Followed by `:w` to write.
- `:set ff=unix` / `:set ff=dos` / `:set ff=mac`: Convert line endings (LF, CRLF, CR) on save (`:set ff?` queries format). Followed by `:w` to write.

### (5) Crash Recovery & Auto-Save Swap Files (.swp)
- **Automatic Checkpoints**: Background swap dumps saved to `.<filename>.swp` every 20 keystrokes and upon returning to Normal mode (`Esc`).
- **Recovery Prompt**: Displays warning on launch if an uncleaned swap file is detected.
- **Commands**: `:recover` to restore unsaved buffer, `:swap` to inspect swap file metadata.

### (6) System Clipboard Integration
- `"+y` / `"*y`: Yank selection or lines directly to OS clipboard.
- `"+p` / `"*p`: Paste text directly from OS clipboard.
- `:set clipboard=unnamed`: Transparently sync default `y` and `p` operations with OS clipboard.

### (7) Syntax Highlighting Expansion (20 Languages)
- Expanded syntax highlighting to 20 languages: includes Go (`.go`), Ruby (`.rb`), TOML (`.toml`), PowerShell (`.ps1`), YAML (`.yaml`), XML (`.xml`), Windows Batch (`.bat`, `.cmd`), Hosts (`hosts`, `*.hosts`), and Cron (`crontab`, `*.cron`, `/etc/cron.d/*`). Status bar displays active language badges automatically (`:set ft=hosts` / `:set ft=cron` supported).

---

## 8. Native Desktop GUI (`vivivi-gui`) Operational Guide

`vivivi-gui` is the native desktop GUI frontend powered by `egui` / `eframe`. It shares 100% of the headless editor core, configuration (`config.toml`), and Vi keybindings with the terminal TUI edition.

### (1) Launching the Desktop GUI
```powershell
# Launch with an empty buffer
cargo run -p vivivi-gui

# Launch opening a target file
cargo run -p vivivi-gui -- path/to/file.rs

# Launch opening multiple files in separate tabs (first tab active; -R sets read-only on all tabs)
cargo run -p vivivi-gui -- file1.rs file2.rs
cargo run -p vivivi-gui -- -R file1.rs file2.rs
```

### (2) Workspace Layout, Mouse & IME Interactions
- **Top Menu Bar & Multi-Tab Bar**:
  - Access common operations via `File`, `Edit`, `View`, `Mode`, `Tools`, and `Help` menus (Save, Split/Vsplit, Character Conversions, Keisen Mode, CSV Mode, ToDo Extraction, PDF Export, Help viewer).
  - Click any tab in the tab bar to switch buffers, or click `+` to open a new tab page (`:tabnew`).
- **Collapsible Left Sidebar (`Files` / `Search` / `Outline` / `Git`)**:
  - `Files` tab: Browse directory contents in a Zed-style indented, collapsible tree. Background asynchronous loading ensures that cloud folders (OneDrive, Dropbox) or network shares never freeze the GUI, while an isolated scroll container prevents sidebar wheel bleed-through. Displays asynchronously computed recursive file counts on each folder (capped at `999+`, toggleable via `[appearance.gui].show_tree_file_count`), and provides a "Collapse All" button next to the Refresh button. Click `..` to move up, or click any file to open it immediately. Toggle sidebar via `Ctrl+e` or Ex commands `:tree`, `:explore`.
  - `Search` tab (`Ctrl+Shift+F`): Asynchronous parallel regex Grep search with a cancel button, safety limits, an exclude-patterns input field, and `LayoutJob` keyword highlighting in results. Clicking a match jumps to the line and syncs the query with editor `hlsearch` (and `n` / `N` navigation).
  - `Outline` tab: Displays extracted Markdown headings and code symbols (`fn`, `struct`, `impl`, etc.); click any symbol to jump directly to its line.
  - `Git` tab (read-only): Lists only modified, added, untracked, and deleted files, displaying the changed file count alongside total added/deleted line counts (`{count}件 +N -M`) in the second header row. Shows a red/green quick Diff preview (with 3 context lines) on click. Double-click a file or click a hunk header (`@@ line XX @@`) to jump straight to that line in the editor. No write-capable Git commands (stage / commit / revert) are exposed.
- **Project Visualizer Graph (`Visualize` / `:visualize`, `:graph`)**:
  - Activating View -> `Visualize (Project Graph)` or running `:visualize`, `:graph` switches the central editor canvas into an interactive 2D Force-Directed Graph.
  - Project files appear as nodes with radius reflecting file size and glow intensity encoding edit freshness. Dependency edges (`use`, `mod`, `#include`) pull related files together via simulated spring forces.
  - Nodes can be freely dragged; clicking any node opens the target file in the editor and returns to code view.
- **Central Split Editor Canvas & Right Minimap**:
  - Renders nested `:split` and `:vsplit` windows with isolated pane wheel scrolling. Clicking inside any split pane switches active window focus and positions the cursor at the clicked cell, dragging with the left button selects a range in Visual mode, and `Shift+Click` extends selection from the current cursor.
  - Clicking or dragging along the right-side Minimap jumps the viewport scroll directly to the line-proportional document position.
- **Inline Japanese IME Composition & Windows IME Auto-Control**:
  - In Insert, Replace, CommandLine (`:` / `/`), and Migemo (`g/`) modes, OS IME composition is automatically enabled.
  - Uncommitted preedit text is rendered inline at the cursor with a cyan underline, and the OS candidate window tracks the exact cursor coordinates every frame.
  - **Windows IME Auto-Off & Auto-Restore**: Leaving Insert or Replace mode to Normal mode always turns the Windows IME off automatically. When `appearance.gui.ime_auto_restore` is enabled (default: `true`; configurable via Preferences -> Tools / OpenViVi tab), re-entering Insert or Replace mode automatically restores the previous IME state.
- **Gravity-Drop Character Deletion Animation**:
  - Deleting characters (`x`, `dd`, `dw`, `Backspace`) spawns 2D physics glyphs that fall and fade out over 0.5 seconds (toggleable via `View` -> `💧 Drop Animation`). Once all particles fade out, rendering automatically returns to `0% CPU` reactive idle mode.
- **Flat Modern Design, Cursor Customization & I-Beam Pointer**:
  - Buttons, tabs, and dialog corners feature unified 2.0px rounding (`CornerRadius::same(2)`). Hovering over the central editor canvas dynamically activates the text input I-beam cursor (`CursorIcon::Text`). Editor cursor shape (`auto` / `block` / `beam` / `underline`) and corner radius (`0.0px` = square) are customizable via Preferences or `:set cursor_shape=` / `:set cursor_radius=`.
- **2-Pane Preferences Modal Dialog**:
  - Accessible via `Edit` -> `Preferences` (or `Ctrl+,`, `:preferences`), presenting a dimmed background overlay and input-blocking modal dialog.
  - Interactively tune 6 core categories with "Apply" (live preview) and "Save & Close" (persist to `%USERPROFILE%\.vivivi\config.toml`).
- **Window State Persistence & Multi-Monitor Safeguard**:
  - Automatically records window position, size, and maximized state to `%USERPROFILE%\.vivivi\cache\window_state.json` on shutdown. If secondary monitors are disconnected, virtual screen intersection logic safely centers the window on the primary screen.
- **Zen Mode (Distraction-Free Writing) & Ambient Color Noise (GUI Only / `F11`)**:
  - Press `F11` or select `View > Zen Mode` to hide the menu bar, tab bar, sidebar, status bar, and minimap so the editor expands across the full window width.
  - The floating top-right overlay includes a **Pomodoro Timer** (`25:00` work / `05:00` break cycles, start/pause/reset) and **Ambient Sound** (5 color noises, play/stop toggle, `0%–100%` volume slider). Audio automatically stops when exiting Zen mode.
  - **Choosing from the 5 Color Noises** (asset-free real-time synthesis with gentle low-pass softening, ultra-slow subtle drift, and light stereo crossfeed): **White** (masking speech/noise), **Pink** (all-rounder `1/f` for long sessions), **Brown** (deep low-frequency focus), **Grey** (equal-loudness balanced masking), and **Green** (calm mid-range around `500 Hz`). Hovering the sound selector or any dropdown item displays a tooltip describing that noise type. Around `20%–40%` volume works best for focused work.
  - **Sleep & Relaxation Tips**: Prefer low-stimulation **Pink → Brown → Green** at a quiet `15%–25%` volume. See `:help zen` (in Japanese) for full details.

---

## 9. Binary Mode, LSP, Tree-sitter & Self-Update (Phase 5 / 6)

### (1) Binary Mode (Hex Editor / `:hex`, `:binary`, `:text`)
- Run `:hex` or `:binary` to switch into a synchronized 3-column grid displaying address offsets, 16-byte hex dumps, and printable ASCII characters (`:text` returns to normal text editing).
- Press `Tab` to toggle focus between the Hex pane and ASCII pane. Type `0`-`9` / `a`-`f` in the Hex pane to overwrite high/low nibbles, or type characters in the ASCII pane for direct byte replacement.
- Supports `x` to delete a byte and `u` / `Ctrl-r` for Undo / Redo.

### (2) LSP (Language Server Protocol) Client Integration
- `:lsp start [cmd]`: Launches the language server for the active file in the background (e.g. `rust-analyzer`, `clangd`, `pyright-langserver`, `gopls`, `typescript-language-server`, `jdtls`, `solargraph`, `bash-language-server`, `taplo`).
- `K` or `:lsp hover`: Displays hover documentation and type signatures at the cursor position.
- `gd` or `:lsp def`: Jumps directly to the symbol definition (including cross-file definitions).
- `:lsp comp`: Requests LSP completion candidates at the cursor and displays them in the preview pane (edits automatically sync via `didChange`).
- `:lsp diag`: Toggles the real-time diagnostics (errors/warnings) panel.
- `:lsp stop`: Stops the running language server.

### (3) Tree-sitter AST Highlighting & Smart Selection
- Applies accurate multi-layered AST syntax highlighting and incremental diff parsing across **18 supported languages** (Rust, C/C++, Python, JS/TS, JSON, Markdown, SQL, PL/SQL, Java, HTML, Bash, Go, Ruby, TOML, PowerShell, YAML, XML, and Batch).
- **Smart Selection Expand / Shrink**: Press `Alt+Up` (or `Alt++`, `:smartselect expand`) to progressively expand visual selection along AST nodes (identifier ➔ expression ➔ statement ➔ block ➔ function), and `Alt+Down` (or `Alt+-`, `:smartselect shrink`) to shrink back.
- `:ast`: Opens a preview window inspecting the buffer's Tree-sitter S-expression AST.

### (4) Self-Update Engine (`moult-update`)
- `:checkupdate`: Queries GitHub Releases in the background (with `ETag` / `If-None-Match` 304 caching and automatic retries).
- `:update`: Downloads, enforces **mandatory SHA-256 checksum verification**, and stages the update archive.
- `:updatecancel`: Cancels an in-progress download (also available via the `✕` button in the GUI status bar and Settings dialog).
- `:updateskip`: Skips automatic notifications for the currently available version (can be cleared in Settings).
- `:updateweb` / `:updatenotes`: Opens the GitHub release page (release notes & manual download) in the default browser.
- `:restart` / `:restart!`: Performs an in-place binary swap (synchronizing both GUI and TUI binaries) and restarts immediately while **preserving all open tab file paths**. Unsaved buffers are protected with `E37` (use `:restart!` to force).
- **Settings Dialog (General Tab)**: Configure check interval (every launch / 24h / weekly), prerelease channel (`alpha`/`beta`/`rc`), and skipped version reset.
- **Enterprise Proxy TLS & Update Logs**: Uses the OS native certificate trust store (`platform-verifier`) and Windows system proxy auto-detection, and records update events to `%USERPROFILE%\.vivivi\logs\update.log` (`~/.vivivi/logs/update.log` on Unix, with 256 KiB 1-generation rotation).

### (5) LargeFile Lightweight Mode (`:largemode`, `:large`)
- **Automatic Activation**: Automatically engages when opening files exceeding **5 MB** or **50,000 lines**, displaying a **`[LargeFile]`** badge in both TUI and GUI status bars.
- **Background Throttling**: Automatically disables MiniMap rendering/scanning, Tree-sitter full parsing, LSP full sync, ChangeTracker gutter diffing, full-file outline scanning, and full-buffer crash dump copying—falling back to lightweight visible-line syntax highlighting.
- **Incremental CSV Column Widths**: Samples only the first 1,000 lines initially and expands column widths incrementally for edited and visible lines.
- **Manual Toggle**: Run `:largemode` (or `:large`) at any time to toggle manually.

### (6) Markdown Preview (`:mdpreview` / `:help`), Mermaid/SVG Diagrams & Image Viewer
- Both **TUI and GUI** previews (`:help [topic]` / `F1` and `:mdpreview` / `:mdp` / GUI `View -> Markdown Preview`) render Markdown in rich preview mode (headings, bordered/striped tables, code blocks, bold text, and inline code).
- Press **`m`** (or use the Preview / Raw Markdown toggle buttons in the GUI bar) to toggle between rendered preview and raw Markdown text.
- **Mermaid & SVG Diagram Rendering (GUI)**: Fenced ```` ```mermaid ```` and ```` ```svg ```` blocks render offline with pure Rust (`mermaid-rs-renderer` + `resvg`) matching the active theme palette. Each diagram provides a per-block Diagram/Code toggle, and **clicking a diagram (or its zoom button) opens a dedicated viewer modal supporting actual size (100%), fit-to-window, custom zoom (`+`/`-`/`0`/`f`), and scrolling** (`Esc`/`q` closes only the zoom modal).
- **SVG Preview & Lightweight Raster Image Viewer (GUI, `v1.15.0`)**: Opening `.svg`, `.png`, `.jpg`/`.jpeg`, `.gif`, `.webp`, `.bmp`, or `.ico` files displays them directly in the central pane with toolbar controls for zoom (fit, 100%, zoom in/out), background switching, SVG source edit toggle, and raster Hex view toggle (safety limits: 32 MiB / 8192 px raster, 4 MiB SVG, 16-entry LRU texture cache).

### (7) Aggregate Crash Dump (`vivicrsh.out` / `:crashdump`)
- On unexpected crashes, all open unsaved tabs are aggregated into `%USERPROFILE%\.vivivi\logs\vivicrsh.out` using the ViVi 4-compatible `■ <path or [無名]>` header plus tab-indented body format.
- Run `:crashdump` at any time to trigger a manual aggregate dump.

### (8) Top Column Ruler (`:set ruler`, `:set noruler`)
- Displays a horizontal-scroll-synchronized `----+----1----+----2...` column scale at the top of both TUI and GUI editor panes, highlighting the current cursor display column in yellow and showing the 1-based column number in the left gutter.
- Toggle via `:set ruler` / `:set noruler` (`:se ru` / `:se noru` / `:se ru!`), the GUI `View -> Column Ruler` menu item, or `appearance.ruler` in `config.toml`.

### (9) Read-Only Mode (`-R`, `:view`, `:set ro`)
- **Activation & Detection**: Enabled via CLI flag `-R` (`--readonly`), `:view [file]`, `:set ro`, or automatically when opening files with OS read-only permissions.
- **High-Visibility Indicators**: Displays a prominent top **`🔒 READ-ONLY`** banner (with a one-click `🔓 編集を許可` unlock button in GUI), a **`🔒 [RO]`** status bar badge, and a **`🔒`** prefix on tab titles.
- **Edit & Write Protection**: Blocks insertions, deletions, pastes, Undo/Redo, and standard `:w` while permitting navigation, search, and yanking/copying. Override with `:w!` / `:wq!` or unlock via `:set noro`.

### (10) Zed-Style Git Integration & File Tree Context Menu
- **Visual Foundation (Phase 1)**:
  - Color-codes entries in the sidebar Files tree and tab bar by Git status (Modified: yellow `M`, Untracked/Added: green `U`/`A`, Deleted/Conflicted: red, `.gitignore`: dimmed).
  - Renders real-time `HEAD`-relative Git diff vertical bars in the left editor gutter (Added: green, Modified: blue/cyan, Deleted: red marker) and displays the branch name with diff summary (e.g. `🔀 main (+12 -3)`) in both TUI and GUI status bars.
- **Hunk Navigation & Diff Preview (Phase 2)**:
  - Jump between diff hunks with `]c` / `[c` (or `:gitnext` / `:gitprev`).
  - Open the red/green highlighted Hunk Diff popup via `:gitdiff` / `:hunk`, clicking a gutter diff marker, or clicking the branch summary in the GUI status bar.
- **Hunk Revert & Lightweight Staging (Phase 3)**:
  - Run `:gitrevert` / `:hunkrevert` (or click `↩ Hunk 取消` in the popup) to revert only the target hunk back to `HEAD` (applied as an undoable buffer edit via `u`).
  - Run `:gitadd` (`:gitstage`), `:gitunstage`, or `:gitstatus` to stage/unstage the active file or inspect repository status.
- **GUI Files Tree Context Menu**:
  - Right-click any file row in the left `Files` panel to open `📑 Open in New Tab`, `📄 Open`, or `➕ Git Stage (git add)` (when inside a Git repository).

### (11) 3-Lane Overview Ruler Scrollbar & Minimap Overlays
- A persistent `14px` vertical scrollbar on the right edge of the GUI editor doubles as a **3-lane Overview Ruler** (supporting click/drag scrolling):
  - **Left Lane**: Git diff hunks (green: added, blue: modified, red: deleted) or unsaved local changes.
  - **Center Lane**: Active search hits (yellow) and Vi bookmarks/marks (cyan).
  - **Right Lane**: LSP diagnostics (red errors rendered on top, yellow warnings, blue info/hints).
- When the Minimap is visible, it also overlays Git diff bars + subtle row tints on its left edge and search/bookmark/LSP ticks on its right edge.

### (12) "Save As..." Dialog & 9 File Icon Themes
- **Save As Dialog**: Open via `File -> Save As...` or **`Ctrl+Shift+S`** to choose a destination path (with native OS browse button) together with **Character Encoding** (`UTF-8`, `UTF-8 (BOM)`, `Shift_JIS`, `EUC-JP`, `UTF-16LE`, `UTF-16BE`) and **Line Ending** (`LF`, `CRLF`, `CR`).
- **9 Switchable File Icon Themes**: Open Settings (`Ctrl+,` -> "2. Appearance") or edit `appearance.gui.icon_theme` in `config.toml` to switch live (with an inline preview) between `Emoji`, `Catppuccin`, `Tabler`, `Phosphor`, `Lucide`, `Material`, `Seti`, `Symbols`, and `VSCode` across both the sidebar Files tree and the tab bar.


