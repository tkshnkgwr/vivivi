# vivivi: Manual Acceptance Testing Checklist (MANUAL_TEST_GUIDE)

This document serves as the **Manual Acceptance Testing Checklist** for `vivivi` prior to releases (such as `v0.1.0-alpha`) and major refactoring cycles, guiding developers and testers through hands-on verification of UX, keybindings, and display rendering.

---

## 🚀 Setup & Launch

```powershell
# 1. Build release binaries (TUI & GUI)
cargo build --release --workspace

# 2. Launch (TUI / GUI)
.\target\release\vivivi.exe
.\target\release\vivivi-gui.exe
```

---

## 1. Startup, File I/O, and Status Display

| No. | Test Item               | Action / Key Sequence                            | Expected Result                                                  | Checked |
| :-- | :---------------------- | :----------------------------------------------- | :--------------------------------------------------------------- | :-----: |
| 1-1 | Untitled Launch         | Run without arguments (`vivivi.exe`)             | Opens an empty buffer with `[無題]` displayed on the status line |   [ ]   |
| 1-2 | Open Existing File      | Run with file argument (`vivivi.exe Cargo.toml`) | Correctly renders file contents with line numbers and filename   |   [ ]   |
| 1-3 | Encoding Auto-Detection | Open Shift_JIS or EUC-JP text file               | Japanese text renders clearly without encoding artifacts         |   [ ]   |
| 1-4 | Save File (`:w`)        | Edit text and run `:w <filename>`                | Buffer written to specified path; confirmation shown in status   |   [ ]   |
| 1-5 | Save and Quit (`:wq`)   | Edit text and run `:wq`                          | Buffer saved and editor gracefully exits back to the terminal    |   [ ]   |
| 1-6 | Unsaved Quit Guard      | Edit text and run `:q` without saving            | Blocks exit with warning: `E37: 前回の変更が保存されていません`  |   [ ]   |
| 1-7 | Force Quit (`:q!`)      | Run `:q!` on dirty buffer                        | Discards changes and exits immediately                           |   [ ]   |

---

## 2. Vi Basic Operations, Modes, and Cursor Shapes

| No. | Test Item              | Action / Key Sequence                                                   | Expected Result                                                | Checked |
| :-- | :--------------------- | :---------------------------------------------------------------------- | :------------------------------------------------------------- | :-----: |
| 2-1 | Motions                | In Normal mode, press `h`, `j`, `k`, `l`, `w`, `b`, `0`, `$`, `gg`, `G` | Smooth cursor motion without boundary crashes                  |   [ ]   |
| 2-2 | Insert Mode Entry/Exit | Type text after `i`, `a`, `I`, `A`, `o`, `O`, then press `Esc`          | Text inserted accurately; `Esc` returns to Normal mode         |   [ ]   |
| 2-3 | Cursor Shape Switching | Switch between Normal (`Esc`) $\to$ Insert (`i`) $\to$ Replace (`R`)    | Normal: █ (Block) / Insert: ▎ (Bar) / Replace:   (Underline)   |   [ ]   |
| 2-4 | Deletion               | Execute `x`, `dw`, `dd`                                                 | Characters/words/lines deleted and shifted cleanly             |   [ ]   |
| 2-5 | Yank and Put           | Press `yy` to copy line, then `p` or `P` to paste                       | Pastes line directly above or below cursor position            |   [ ]   |
| 2-6 | Undo and Redo          | Edit text, then press `u` to undo and `Ctrl-r` to redo                  | Restores previous states accurately per keystroke/typing burst |   [ ]   |
| 2-7 | Replace Mode (`R`)     | Press `R` in Normal mode, type over existing text                       | Overwrites existing characters; `Esc` exits to Normal mode     |   [ ]   |

---

## 3. Search, Navigation, and Highlighting

| No. | Test Item            | Action / Key Sequence                          | Expected Result                                               | Checked |
| :-- | :------------------- | :--------------------------------------------- | :------------------------------------------------------------ | :-----: |
| 3-1 | Slash Search         | Press `/`, enter search pattern, press `Enter` | Real-time inverted color highlight on all matches in viewport |   [ ]   |
| 3-2 | Search Navigation    | Press `n` (next) and `N` (previous)            | Jumps sequentially between search matches                     |   [ ]   |
| 3-3 | Clear Highlights     | Run `:noh` or `:nohlsearch`                    | Viewport search highlights cleared immediately                |   [ ]   |
| 3-4 | Word Under Cursor    | Press `*` or `g*` over a word                  | Immediately searches word and jumps to next match             |   [ ]   |
| 3-5 | Migemo Romaji Search | Press `g/`, type Romaji query (e.g. `kensaku`) | Incrementally matches and jumps to corresponding Kanji/Kana   |   [ ]   |

---

## 4. OpenViVi / Modern Visual Enhancements

| No. | Test Item                       | Action / Key Sequence                     | Expected Result                                                                                                                 | Checked |
| :-- | :------------------------------ | :---------------------------------------- | :------------------------------------------------------------------------------------------------------------------------------ | :-----: |
| 4-1 | Gutter Change Marker (Modified) | Edit a line (insert or delete characters) | Yellow indicator bar (`▌`) appears in the leftmost gutter                                                                       |   [ ]   |
| 4-2 | Gutter Change Marker (Saved)    | Save buffer via `:w` after editing        | Yellow indicator transitions to green bar (`▌`)                                                                                 |   [ ]   |
| 4-3 | Recent Files Dialog (`F7`)      | Press `F7` or run `:recent`               | Popup modal dialog lists recent files; select with `j`/`k` and `Enter`                                                          |   [ ]   |
| 4-4 | Show Invisible Characters       | Run `:set list`                           | Renders full-width space with 2-cell wine-red background highlight (preserving full character width), tab as `▸---`, EOL as `$` |   [ ]   |
| 4-5 | Hide Invisible Characters       | Run `:set nolist`                         | Reverts to standard blank rendering (background highlight removed)                                                              |   [ ]   |

---

## 5. ViVi Signature Editing Power Tools

| No. | Test Item                 | Action / Key Sequence                                 | Expected Result                                                          | Checked |
| :-- | :------------------------ | :---------------------------------------------------- | :----------------------------------------------------------------------- | :-----: |
| 5-1 | Keisen Box-Drawing Mode   | Press `Alt+k` or run `:keisen`, then press arrow keys | Draws line borders along arrow directions                                |   [ ]   |
| 5-2 | Auto Border Joining       | Cross lines or turn corners                           | Automatically transforms intersections into `┌`, `┐`, `┘`, `└`, `┼`, `┬` |   [ ]   |
| 5-3 | In-Box Text Alignment     | Inside box, run `:align center` or `:align left`      | Text centered or left-aligned within box margins                         |   [ ]   |
| 5-4 | Renumbering               | Select ordered list (1., 2.) and run `:renum 1 1`     | Automatically renumbers prefixes starting at 1 with step 1               |   [ ]   |
| 5-5 | Head/Tail Batch Insertion | Run `:insbeg // ` or `:insend ;`                      | Prepends or appends target string across range                           |   [ ]   |
| 5-6 | Character Conversion      | Run `:zenkaku`, `:hankaku`, `:hiragana`, `:katakana`  | Accurate bidirectional character case and script conversion              |   [ ]   |
| 5-7 | Zen-Coding (Emmet)        | Run `:zen ul>li*3`                                    | Expands to `<ul>\n  <li></li>\n  <li></li>\n  <li></li>\n</ul>`          |   [ ]   |
| 5-8 | Dynamic Completion        | Type word prefix and press `Ctrl-L`                   | Completes candidate word from buffer history                             |   [ ]   |

---

## 6. Window Splitting, Tools, and Workspaces

| No. | Test Item                                | Action / Key Sequence                              | Expected Result                                                             | Checked |
| :-- | :--------------------------------------- | :------------------------------------------------- | :-------------------------------------------------------------------------- | :-----: |
| 6-1 | Horizontal Split (`:sp`)                 | Run `:split` or `:sp`, scroll one window           | Splits horizontally; other window retains independent scroll position       |   [ ]   |
| 6-2 | Vertical Split (`:vs`)                   | Run `:vsplit` or `:vs`, scroll one window          | Splits vertically; other window retains independent scroll position         |   [ ]   |
| 6-3 | Close Window (`:close`)                  | In split view, run `:close` or `:c`                | Closes active window and expands remaining window                           |   [ ]   |
| 6-4 | Only Window (`:only`)                    | In multi-split view, run `:only`                   | Closes all other splits except the active window                            |   [ ]   |
| 6-5 | Outline View (`:outline`)                | In Markdown or Rust file, run `:outline`           | Sidebar tree lists headings/symbols for fast jumping                        |   [ ]   |
| 6-6 | Print Preview & PDF (`:preview`, `:pdf`) | Run `:preview` then `p`, or run `:pdf`             | Paginated modal opens; `p` or `:pdf` exports a valid PDF 1.4 file           |   [ ]   |
| 6-7 | 2-Pane Filer (`:filer`)                  | Run `:filer` and use `Tab`/`j`/`k`/`Enter`/`Space` | Dual-pane modal opens; `Tab` switches pane, `Enter` opens/enters, `q` exits |   [ ]   |
| 6-8 | Workspace Grep (`:grep`)                 | Run `:grep fn`                                     | Displays matches list; jump via `:cnext` and `:cprev`                       |   [ ]   |
| 6-9 | Help System (`F1`)                       | Press `F1` or run `:help`                          | Fullscreen modal help viewer displays topic docs (`j`/`k` scroll)           |   [ ]   |

---

## 7. Immediate Feedback Verification Items (Implemented)

| No.  | Test Item                               | Action / Key Sequence                        | Expected Result                                                   | Checked |
| :--- | :-------------------------------------- | :------------------------------------------- | :---------------------------------------------------------------- | :-----: |
| 7-1  | Keisen Protected Fullwidth Insert       | Type fullwidth char (e.g. 'あ') inside box   | Consumes 2-column trailing spaces; right border completely intact |   [ ]   |
| 7-2  | Keisen Protected Fullwidth Delete       | Delete fullwidth char via Backspace / Delete | Restores 2-column padding spaces; box width completely preserved  |   [ ]   |
| 7-3  | Search Highlight Retention (Single Esc) | Press `Esc` once in Normal mode after search | Highlight remains active (guards against accidental dismissal)    |   [ ]   |
| 7-4  | Search Highlight Dismissal (Double Esc) | Double-press `Esc` quickly within 500ms      | Search highlights cleared immediately with status notification    |   [ ]   |
| 7-5  | Nested Split Windows (Vim Behavior)     | Run `:vsplit` inside bottom window of split  | Top remains 1 pane, bottom divides into left/right (Vim layout)   |   [ ]   |
| 7-6  | Directional Window Focus Navigation     | Press `Ctrl-W h/j/k/l` across nested panes   | Seamlessly moves focus to adjacent left/down/up/right window      |   [ ]   |
| 7-7  | Keisen Protection with Normal 'x' Key   | Press `x` in Normal mode inside keisen box   | Character deleted and space padded; box boundary strictly kept    |   [ ]   |
| 7-8  | Outline Navigation (F2 / F8 / Tab)      | Open via `F2` or `F8`; press `j`/`k`/`Tab`   | Immediately selectable; `Tab`/`Esc` toggles editor/outline focus  |   [ ]   |
| 7-9  | Horizontal Scrolling over 80 Columns    | Move to end-of-line `$` on 80+ char line     | View smoothly scrolls horizontally; cursor tracks correctly       |   [ ]   |
| 7-10 | Romaji Japanese (Migemo) Search         | Run `g/` or `:migemo kensaku`                | Built-in dictionary directly matches Kanji candidates like 検索   |   [ ]   |

---

## 8. Phase 4.8 Verification Items (Advanced Power Tools & Hardening)

| No. | Test Item                                            | Action / Key Sequence                                     | Expected Result                                                                   | Checked |
| :-- | :--------------------------------------------------- | :-------------------------------------------------------- | :-------------------------------------------------------------------------------- | :-----: |
| 8-1 | Multi-Tab Management (`:tabnew`, `gt`)               | Create tab via `:tabnew`, switch with `gt`/`gT`           | Top tab bar is rendered; window split layouts remain independent per tab          |   [ ]   |
| 8-2 | Visual Block Column Ops (`Ctrl-v` + `I`/`A`/`c`/`r`) | Select column block via `Ctrl-v`, run `I// <Esc>` or `r*` | Batch inserts, replaces, or fills across all selected lines at column position    |   [ ]   |
| 8-3 | Config Persistence (`config.toml`, `:config`)        | Place settings in `~/.vivivi/config.toml`, run `:config`  | Reloads keymaps, tab width, and theme dynamically into running editor             |   [ ]   |
| 8-4 | Encoding & Line Ending Format (`:e ++enc=`)          | Run `:e ++enc=sjis` or `:set ff=unix`                     | Reopens buffer with specified encoding; converts LF/CRLF line endings on save     |   [ ]   |
| 8-5 | Crash Recovery & Swap Files (`.swp`, `:recover`)     | Terminate unsaved buffer and restart; run `:recover`      | Startup warning warns of existing swap; `:recover` restores unsaved changes       |   [ ]   |
| 8-6 | System Clipboard Sync (`"+y`, `"*p`)                 | Yank with `"+y`, paste in Notepad; `:set cb=unnamed`      | Transparent bidirectional synchronization between OS clipboard and registers      |   [ ]   |
| 8-7 | Syntax Expansion (Go, Ruby, TOML, PS, etc.)          | Open `.go`, `.rb`, `.toml`, `.ps1`, etc.                  | Status bar shows language badge; keywords, types, and comments syntax highlighted |   [ ]   |

---

## 9. Vi Standard Editing Enhancements (Phase 1 & Phase 2 Implemented)

| No.  | Test Item                                        | Action / Key Sequence                                      | Expected Result                                                               | Checked |
| :--- | :----------------------------------------------- | :--------------------------------------------------------- | :---------------------------------------------------------------------------- | :-----: |
| 9-1  | Text Objects Word (diw, daw, ciw)                | Run `diw`, `daw`, `ciw` on a target word                   | Deletes target word inner/around; ciw transitions to Insert mode              |   [ ]   |
| 9-2  | Text Objects Quotes (di", da", ci')              | Run `di"`, `da"`, `ci'` inside target quotes               | Deletes quote content inner only or around quotes                             |   [ ]   |
| 9-3  | Text Objects Brackets (di(, da(, di{)            | Run `di(`, `da(`, `di{` inside target brackets             | Deletes bracket content inner only or around bracket symbols                  |   [ ]   |
| 9-4  | Visual Selection Text Objects (v + i")           | Press `v` then `i"` or `a"` inside quotes                  | Expands visual selection anchor/pos to target object; allows y and d          |   [ ]   |
| 9-5  | Case Conversion (guw, gU$, guu, gUU, u, U)       | Run `guw`, `gU$`, `guu`, `gUU`, or press `u`/`U` in Visual | Target range or line is cleanly converted to lowercase or uppercase           |   [ ]   |
| 9-6  | Indentation Operators (>>, <<, >, <)             | Run `>>` or `<<` at line start; run `>` or `<` on visual   | Indents or unindents by 4 spaces across target lines                          |   [ ]   |
| 9-7  | Dot Repeat (x then ., ciw then ., >> then .)     | After `x`, `ciw`, or `>>`, press `.` at other lines        | Accurately repeats previous change with identical semantics                   |   [ ]   |
| 9-8  | Screen Scrolling Adjust (zz, zt, zb)             | Press `zz` (center), `zt` (top), or `zb` (bottom)          | Smoothly adjusts vertical screen viewport relative to cursor line             |   [ ]   |
| 9-9  | Paragraph Jump Motions ({, })                    | Press `{` or `}` in document with blank lines              | Accurately jumps cursor forward or backward across paragraph blank lines      |   [ ]   |
| 9-10 | Multi-Line Visual Yank & Paste (v + y -> p)      | Select multiple lines via `v`, yank with `y`, paste `p`    | Pastes clean multi-line text without line-wise formatting corruption          |   [ ]   |
| 9-11 | PDF Standalone Output Bug Fix (:pdf / preview p) | Press `p` inside `:preview` or run `:pdf`                  | Outputs only a single clean .pdf document without duplicate files             |   [ ]   |
| 9-12 | Filer d Key File Deletion Dialog                 | Highlight file inside `:filer` and press `d`               | Triggers file deletion confirmation modal without Vi operator conflict        |   [ ]   |
| 9-13 | Japanese (CJK) PDF Mojibake Resolution           | Run :pdf or press p in :preview on Japanese file           | Renders beautiful Japanese text without mojibake on exact 2:1 monospaced grid |   [ ]   |

---

## 10. GUI Desktop App (`vivivi-gui`), Settings Dialog & History Navigation

| No.  | Test Item                                       | Action / Key Sequence                                                        | Expected Result                                                                            | Checked |
| :--- | :---------------------------------------------- | :--------------------------------------------------------------------------- | :----------------------------------------------------------------------------------------- | :-----: |
| 10-1 | GUI Launch, Drag & Drop, and Window Persistence | Launch `vivivi-gui.exe`, drag & drop a file, resize/move window, and restart | Dropped file opens immediately; previous window position/size restores on next launch      |   [ ]   |
| 10-2 | GUI Mouse Selection, Copy & Context Menu        | Drag-select, `Shift+Click`, double/triple-click, `Ctrl+C`, and right-click   | Range/word/line selection works; OS clipboard copy/cut/paste behaves properly              |   [ ]   |
| 10-3 | GUI File Tree Sidebar & Outline View            | Expand folders / single-click in Files sidebar; press `F8` for Outline view  | Tree renders with vertical guides, independent scroll, and single-click open/jump          |   [ ]   |
| 10-4 | Settings Dialog (`:preferences`) & Theme Switch | Open `:preferences` (or `Ctrl+,`) in TUI/GUI and change theme/cursor options | Changes apply live; `:mkvivivirc` (or Save button) persists cleanly to `config.toml`       |   [ ]   |
| 10-5 | GUI Minimap, Split Wheel Scroll & Word Wrap     | Click minimap on long file, wheel-scroll split pane, and run `:set wrap`     | Minimap syncs viewport, hovered split pane scrolls independently, and wrap renders cleanly |   [ ]   |
| 10-6 | Command-Line & Search History Navigation        | Press `Up`/`Down` (`Ctrl+P`/`Ctrl+N`) while typing `:` or `/`; test prefix   | Recalls past entries, filters by typed prefix, and restores draft on downward return       |   [ ]   |

---

## 11. Advanced Editing, Analysis & Developer Tools (v0.9.13–v0.9.26)

| No.  | Test Item                                     | Action / Key Sequence                                                       | Expected Result                                                                    | Checked |
| :--- | :-------------------------------------------- | :-------------------------------------------------------------------------- | :--------------------------------------------------------------------------------- | :-----: |
| 11-1 | Binary / Hex Editor Mode (`:hex`)             | Run `:hex`, switch pane with `Tab`, edit hex bytes, and return via `:text`  | Dual Hex/ASCII panes work with byte editing and `[HEX]` status indicator           |   [ ]   |
| 11-2 | Line Sort (`:sort`) & Trailing Trim (`:trim`) | Run `:sort`, `:sort! iu`, `:2,4sort n`, `:trim`, `:trim zenkaku`            | Lines sort per range/flags and trailing half/full-width spaces trim cleanly        |   [ ]   |
| 11-3 | External Command Integration (`:cmd`, `:r !`) | Open `:cmd` dialog; test `:r !echo test` and `:%!sort`                      | External command output inserts into buffer or filters selected lines              |   [ ]   |
| 11-4 | Tree-sitter AST & Smart Selection             | Run `:ast` and `:smartselect` (`Alt+Up`/`Alt+Down`) on Rust/Python/JSON     | Displays S-expression AST preview and expands/shrinks syntax node selection        |   [ ]   |
| 11-5 | LSP Client Integration (`:lsp`)               | Run `:lsp start`, `:lsp hover` (`K`), `:lsp def`, `:lsp comp`/`diag`/`stop` | Hover info, go-to-definition, completion preview, diagnostics panel, and stop work |   [ ]   |
| 11-6 | Project Dependency Graph (`:graph`)           | Run `:graph` (or `:visualize`) inside workspace                             | Opens force-directed project graph view and closes safely                          |   [ ]   |
| 11-7 | GUI Inline CSV/TSV Grid View                  | Open `.csv`/`.tsv` (or run `:csv`/`:tsv`) in GUI and move cursor row        | Renders zebra stripes, grid lines, right-aligned numbers; active row edits raw CSV |   [ ]   |
| 11-8 | Self-Update (`moult-update`) & Version        | Run `:version` and `:checkupdate` (plus `:update` -> `:restart` if found)   | Displays version info and queries GitHub Releases cleanly without errors           |   [ ]   |

---

## 12. Robustness & Modern Features (v0.9.27–v1.0.0)

| No.  | Test Item                                    | Action / Key Sequence                                                                  | Expected Result                                                                         | Checked |
| :--- | :------------------------------------------- | :------------------------------------------------------------------------------------- | :-------------------------------------------------------------------------------------- | :-----: |
| 12-1 | Top Column Ruler & Toggle (`:set ruler`)     | Move horizontally in TUI/GUI and toggle `:set noruler` / `:set ruler`                  | Displays column number and highlighted ruler synced with scroll; toggles immediately    |   [ ]   |
| 12-2 | Read-Only Mode (`-R` / `:view`)              | Open via `vivivi -R <file>` or `:view`; test editing, `:w`, `:w!`, `:set noro`         | Shows `🔒 READ-ONLY` / `🔒 [RO]`; blocks edits and `:w` while allowing `:w!`            |   [ ]   |
| 12-3 | Open-Buffer Markdown Preview (`:mdp`)        | Run `:mdpreview` (`:mdp`) or GUI `View -> Markdown Preview` on `.md` buffer            | Renders formatted headings, tables, and code blocks; returns to editor on `Esc`/`q`     |   [ ]   |
| 12-4 | Help Markdown Preview & Raw Toggle           | Open help via `F1` and press `m` (or click GUI toggle button)                          | Toggles smoothly between formatted Markdown preview and raw Markdown source             |   [ ]   |
| 12-5 | Lv.2 LargeFile Mode (`:largemode`)           | Open >5MB / >50k-line file or toggle manually with `:largemode`                        | Shows `[LargeFile]` badge and suppresses heavy parsers for smooth scrolling/editing     |   [ ]   |
| 12-6 | Aggregate Crash Dump (`:crashdump`)          | Run `:crashdump` with unsaved changes; check `%USERPROFILE%\.vivivi\logs\vivicrsh.out` | Dumps all unsaved tabs with `■ <path>` headers and tab-indented lines                   |   [ ]   |
| 12-7 | TUI Startup Cursor, Bracketed Paste & Sync   | Check initial TUI cursor shape, multi-line terminal paste, and fast scroll             | Starts with block cursor, handles bracketed paste safely, and renders without flicker   |   [ ]   |
| 12-8 | Scoped Text Transform & Line Edits (v1.0.1+) | Select with `V`/`v` then run `:zenkaku` / `:insbeg // `; test `:2,5zenkaku`            | Applies conversion/insertion strictly to selection or line range (whole buffer if none) |   [ ]   |

---

## 13. GUI / TUI Parity, Print Preview & Quality Fixes (v1.0.2+)

| No.   | Test Item                                                 | Action / Key Sequence                                                                               | Expected Result                                                                                           | Checked |
| :---- | :-------------------------------------------------------- | :-------------------------------------------------------------------------------------------------- | :-------------------------------------------------------------------------------------------------------- | :-----: |
| 13-1  | Print Preview Controls & Width (`:preview`)               | Run `:preview` / `:preview 120`; press `j`/`k`/`d`/`u`/`g`/`G`/`p`/`-`/`+`/`q`/`Esc`                | All keys work in GUI; 40–240 column width controls update wrapping, horizontal scroll, and PDF output     |   [ ]   |
| 13-2  | GUI External Command Input (`:cmd`)                       | Open `:cmd` in GUI, click the command `TextEdit`, type a command, and press `Enter`                 | Focus is preserved without per-frame stealing; typing and `Enter` execution work properly                 |   [ ]   |
| 13-3  | GUI Hex Mode Input & Scroll (`:hex`)                      | Open `:hex` in GUI; press arrows once, `Tab`, scroll vertically, and press `Esc`                    | Arrows move 1B/16B (no double move); `Tab` toggles Hex/ASCII frames; scroll coordinates stay aligned      |   [ ]   |
| 13-4  | GUI 2-Pane Filer Controls (`:filer`)                      | Open `:filer` in GUI; test `Backspace`/`h`/`Left`/`Right`/`Space`/`c`/`d`/`x`/`Del`/click           | All keys and click/double-click work; `[✓]` selection marks show and scroll follows cursor                |   [ ]   |
| 13-5  | GUI History Modals & Function Key Toggle (`F1`/`F6`/`F7`) | Open/close via `F1`/`F6`/`F7`, double-click paste in `F6`, click/`Del` in `F7`                      | Function keys toggle modals; `F6` pastes; `F7` enforces E37 unsaved guard on click and deletes via `Del`  |   [ ]   |
| 13-6  | GUI Modal Bleed-Through & Outline Sync                    | Test keys/clicks during `:graph`/LSP hover/`:lsp diag`, `q` after `×`, `Tab` after `F8`             | Background buffer stays protected; closing hover via `×` clears flags; closing `F8` never locks editor    |   [ ]   |
| 13-7  | `:set` Runtime Sync & Theme Cancel Restore                | Run `:set nonu`/`ruler` then `Ctrl+,`; apply a theme change and cancel with `Esc`                   | Preferences dialog reflects current `:set` values; `Esc` cancel restores full `egui` theme visuals        |   [ ]   |
| 13-8  | Shortcut Priority & Unhandled Modifier Guard              | Press `Ctrl+,` (Zen-Coding) and `Ctrl+B` in Insert; press `Ctrl+E` inside modals                    | Insert `Ctrl+,` expands Zen-Coding; `Ctrl+B` inserts nothing; modal `Ctrl+E` is blocked                   |   [ ]   |
| 13-9  | Read-Only Guard & `Ctrl+X` Deduplication                  | Test `Ctrl+X`/context-menu paste under `:set ro`; cut Visual selection on number with `Ctrl+X`      | RO blocks cuts/pastes; editable Visual cut does not trigger extra Normal-mode `Ctrl+X` decrement          |   [ ]   |
| 13-10 | Config Option Wiring & TUI `:set bg`                      | Toggle `expand_tab`, `match_paren`, `ruler`, `invisibles.tab`, `keymap.preset`; TUI `:set bg=light` | Runtime behavior matches config and keymap preset UI; TUI `:set bg` updates theme immediately             |   [ ]   |
| 13-11 | Folded-Line Click & Cursor Coordinates (`:fold`/`zc`)     | Collapse block with `zc`; click below fold in GUI `nowrap` and check TUI physical cursor            | GUI click lands on true logical line; TUI physical cursor matches visible screen row                      |   [ ]   |
| 13-12 | GUI Command-Line Cursor & IME Position                    | Enter `:` or `g/` in GUI and activate Japanese IME                                                  | Vertical cursor renders at prompt end and OS IME candidate window anchors at command line                 |   [ ]   |
| 13-13 | Invisible Chars (`:set list`) Tab Alignment               | Enable `:set list` on tabbed lines; check syntax, search, brackets, Visual, and cursor              | Highlights, matches, selections, and cursor align accurately past `▸---` tab expansions                   |   [ ]   |
| 13-14 | GUI CSV Selection/Click & `:set nonu` Ruler               | Click/Visual-select cells on inactive CSV rows; check `:set nonu` + `:set ruler`                    | Cell click resolves column accurately; selection highlights cells; gutter column number stops overlapping |   [ ]   |
| 13-15 | TUI Word Wrap Indentation & Cursor (`:set wrap`)          | Enable `:set wrap` + `:set nu` in TUI on long lines and move cursor across wrapped rows             | Continuation rows indent cleanly past line-number gutter; physical cursor stays on actual glyph           |   [ ]   |
| 13-16 | Status Bar Parity, LargeFile Minimap & Help MD Scroll     | Check Hex/LSP/`[REC]` status badges, LargeFile minimap, and wheel+`j`/`k` in MD help                | GUI shows Hex/LSP/lang/`%`; TUI shows `[REC]`; LargeFile skips minimap; MD help scroll stays stable       |   [ ]   |

---

## 14. GUI Input/Rendering Fixes, Windows IME Auto-Control & Multi-Tab Startup

| No.   | Test Item                                               | Action / Key Sequence                                                                                         | Expected Result                                                                                                         | Checked |
| :---- | :------------------------------------------------------ | :------------------------------------------------------------------------------------------------------------ | :---------------------------------------------------------------------------------------------------------------------- | :-----: |
| 14-1  | IME Composition Key-Through Guard                       | In GUI Insert mode with Japanese IME composing, press `Backspace`, `Enter`, `Esc`, and arrow keys             | Keys are handled strictly by the IME without leaking into or corrupting the underlying buffer                           |   [ ]   |
| 14-2  | IME Commit Double-Input & Newline Guard                 | Confirm a Japanese IME conversion with `Enter` in GUI Insert mode                                             | Committed string is inserted exactly once with no duplicate characters and no unintended extra newline                  |   [ ]   |
| 14-3  | `Esc` Protection in Settings & `:cmd` Dialogs           | Open Preferences (`Ctrl+,`) or `:cmd` in GUI and press `Esc`                                                  | Only the active dialog closes; `Esc` does not bleed through to cancel selections or alter buffer mode                   |   [ ]   |
| 14-4  | IME Preedit Horizontal Scroll Tracking                  | With `:set nowrap`, type a long Japanese IME preedit past the right viewport edge in GUI                      | Horizontal scroll smoothly tracks the active preedit tail so uncommitted text stays visible                             |   [ ]   |
| 14-5  | Strict Monospace Per-Cell Rendering (CSV / Hex / Ruler) | Inspect CSV columns, `:hex` 3-column grid, and top column ruler with mixed ASCII and full-width glyphs in GUI | Every glyph aligns strictly to monospace cell boundaries without cumulative horizontal drift                            |   [ ]   |
| 14-6  | Soft-Wrap Vertical Scroll Alignment                     | Enable `:set wrap` in GUI on long wrapped lines; scroll with mouse wheel and move cursor across wrapped rows  | Vertical scroll offset and cursor position remain aligned across soft-wrapped visual lines                              |   [ ]   |
| 14-7  | Folded-Line & `list_chars` Click Resolution             | Enable `:set list` and collapse folds (`zc`); click lines below folds and past expanded tab markers in GUI    | Click coordinates resolve accurately to the true logical line and character column                                      |   [ ]   |
| 14-8  | Frame Input Ordering & LSP Repaint Scheduling           | Type rapidly in GUI while an LSP server returns diagnostics/completions asynchronously                        | Key events are processed in deterministic frame order and LSP updates schedule repaints without stalling idle sleep     |   [ ]   |
| 14-9  | Windows IME Auto-Off on Normal Mode Return              | Turn Japanese IME ON in Insert/Replace mode on Windows, then press `Esc` to return to Normal mode             | Windows IME is automatically turned OFF so Normal-mode Vi commands work immediately                                     |   [ ]   |
| 14-10 | Windows IME Auto-Restore on Insert/Replace Re-Entry     | With `appearance.gui.ime_auto_restore = true`, return to Normal from IME-ON Insert, then press `i` or `R`     | Previous IME ON state is automatically restored when re-entering Insert/Replace mode                                    |   [ ]   |
| 14-11 | GUI Settings Checkbox (`ime_auto_restore`)              | Open Preferences (`Ctrl+,`) -> Tools / OpenViVi tab, toggle IME auto-restore, click Apply / Save & Close      | Setting updates live, persists to `config.toml` under `[appearance.gui]`, and disables/enables auto-restore accordingly |   [ ]   |
| 14-12 | Multi-Tab `:q` vs `:qa` / `:wqa` Separation             | Open 2+ tabs; run `:q` / `:wq` / `:x` on one tab, then test `:qa` / `:qall` / `:qa!` / `:wqa` / `:xa`         | `:q`/`:wq`/`:x` closes only the current tab (exiting on the last tab); `:qa`/`:wqa`/`:xa` closes all tabs and exits     |   [ ]   |
| 14-13 | Multi-File CLI Startup (`-R` Support)                   | Launch `vivivi file1.txt file2.txt` and `vivivi-gui -R file1.txt file2.txt` from the command line             | Each file opens in its own tab with the first tab active; `-R` applies read-only mode to all opened tabs                |   [ ]   |

---

## 15. Files Context Menu, Auto-Update Hardening & Zed-Style Git Integration

| No.   | Test Item                                     | Action / Key Sequence                                                                                | Expected Result                                                                                            | Checked |
| :---- | :-------------------------------------------- | :--------------------------------------------------------------------------------------------------- | :--------------------------------------------------------------------------------------------------------- | :-----: |
| 15-1  | GUI Files Tree Right-Click "Open in New Tab"  | Right-click another file row in the left Files tree and choose "Open in New Tab"                     | Opens the target file in a new tab while preserving the current tab                                        |   [ ]   |
| 15-2  | Auto-Update Unsaved Guard & Error Feedback    | Run `:restart` (or GUI `[Restart]`) with unsaved changes; run manual `:checkupdate`                  | Unsaved edits are protected with `E37` (`:restart!` overrides); manual check status/errors display in UI   |   [ ]   |
| 15-3  | Auto-Update Settings, Cancel & Skip           | Adjust interval/prerelease in Settings General tab; test `:updatecancel`, `:updateskip`, `:updateweb`| Settings sync live; download cancellation, version skipping, and browser release-page launch work cleanly  |   [ ]   |
| 15-4  | Zed-Style Git Integration (Phase 1: Visuals)  | Open and edit a file inside a Git repo; inspect sidebar, tab bar, status bar, and left gutter        | Tree/tab coloring with `M`/`U` badges, branch + `+A -D` summary, and green/blue/red gutter bars render     |   [ ]   |
| 15-5  | Zed-Style Git Integration (Phase 2: Hunks)    | Jump hunks with `]c` / `[c`; click a gutter diff bar or run `:gitdiff` / `:hunk`                     | Cursor jumps between hunks and displays the red/green highlighted Hunk Diff popup (GUI & TUI)              |   [ ]   |
| 15-6  | Zed-Style Git Integration (Phase 3: Actions)  | Run `:gitrevert` (or popup Revert button) and `:gitadd` (or Files tree right-click Stage)            | Only the active hunk reverts to `HEAD` (undoable via `u`); target file is staged via `git add`             |   [ ]   |
| 15-7  | 3-Lane Overview Ruler & Minimap Overlays      | Open a file with Git diffs, `/` search hits, `ma` mark, and LSP diagnostics; click scrollbar         | Left (Git), center (search/mark), and right (LSP) lanes render cleanly and click/drag scrolling works      |   [ ]   |
| 15-8  | Save As Dialog (Encoding & Newline Change)    | Open `File -> Save As...` (or `Ctrl+Shift+S`), pick `Shift_JIS` + `CRLF`, and save to a new path     | File is written with the chosen encoding/newline and the status bar updates immediately                    |   [ ]   |
| 15-9  | 9 File Icon Themes Live Switching             | Open `Ctrl+,` -> "2. Appearance" and switch icon theme (`Catppuccin`, `Tabler`, `Phosphor`, etc.)    | Inline preview, sidebar tree, and tab bar icons update immediately and persist across restarts             |   [ ]   |
| 15-10 | `:mdp` / `:help` Bottom Scroll & Window Size  | Open `:mdp` / `:help` on a long Markdown file and scroll to the bottom via `G` and mouse wheel       | Modal opens centered with generous height and scrolls all the way to the very last line without clipping   |   [ ]   |
| 15-11 | Auto-Update TLS & `update.log` Logging        | Run `:checkupdate` and inspect `%USERPROFILE%\.vivivi\logs\update.log`                               | Succeeds behind corporate proxies via OS trust store and appends timestamped check logs                    |   [ ]   |
| 15-12 | GUI Markdown Preview Mermaid & Click-to-Zoom  | Open `:mdp` on `README.md`; toggle Diagram/Code, click diagram to zoom, toggle Actual/Fit, press Esc | Renders themed Japanese-safe diagrams offline; click opens actual-size zoom modal; `Esc` closes zoom only  |   [ ]   |

---

## 16. Grep Enhancements, File Tree, Git Panel & Zen Tooltips

| No.   | Test Item                                     | Action / Key Sequence                                                                                     | Expected Result                                                                                                  | Checked |
| :---- | :-------------------------------------------- | :-------------------------------------------------------------------------------------------------------- | :--------------------------------------------------------------------------------------------------------------- | :-----: |
| 16-1  | Grep Search Keyword Highlighting              | Run a search in the sidebar `Search` tab; inspect result rows and jump to a match                         | Matched spans highlight cleanly (indent/long-line adjusted) and sync with editor `hlsearch` and `n`/`N` motion   |   [ ]   |
| 16-2  | Grep Parallel Search Performance              | Search a directory with 16+ text files mixed with binary files                                            | Completes quickly using single-open reads and parallel workers; skips binaries and sorts by path/line/col        |   [ ]   |
| 16-3  | Grep Exclude Folders & Patterns               | Configure excludes (e.g., `*.min.js`, `sub/skip`, multibyte paths) in Settings -> Tools and sidebar field | Matching folders/files are excluded from results without panicking on multibyte UTF-8 paths                      |   [ ]   |
| 16-4  | Zen Mode Noise Description Tooltips           | Enter Zen Mode (`F11`) and hover the sound selector ComboBox and all 5 noise dropdown items               | Displays a descriptive Japanese tooltip for each noise type (White, Pink, Brown, Grey, Green)                    |   [ ]   |
| 16-5  | File Tree Recursive Folder File Counts        | Inspect folder badges in `Files` tab and toggle `show_tree_file_count` in Settings -> Appearance          | Displays async recursive counts (capped at `999+`); turning it OFF hides badges and stops background counting    |   [ ]   |
| 16-6  | File Tree "Collapse All" Button               | Expand nested folders, then click the "Collapse All" button next to Refresh in the header                 | Collapses all expanded folders in one click, leaving only top-level entries visible                              |   [ ]   |
| 16-7  | Git Panel Total Added / Deleted Line Counts   | Open the sidebar `Git` tab in a repo with edits, untracked files/dirs at normal and narrow (160px) widths | Second header row displays `{count}件 +N -M`; narrow widths never clip the refresh button or line count totals    |   [ ]   |

