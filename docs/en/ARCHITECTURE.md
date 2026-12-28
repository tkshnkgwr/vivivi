# vivivi: System Architecture Design (ARCHITECTURE)

## 1. Project Purpose
This project is a modern, memory-safe, and high-performance reconstruction in **Rust** of the classic text editor "OpenViVi" (originally implemented in C++ / Qt).
It faithfully integrates signature features from commercial editions (ViVi 3 and ViVi 4)—such as inline CSV/TSV mode, box-drawing (keisen) mode, binary hex editor, and 2D project visualization—alongside modern capabilities including an LSP client, Tree-sitter AST highlighting, and lock-free self-updates.

---

## 2. Reference Resources
- **OpenViVi Source Code**: `%USERPROFILE%\Documents\参考元アプリ\openViVi`
  - Text buffer algorithms (`vivi/buffer/`)
  - Vi command engine (`vivi/vivi64/ViEngine.*`, `vivi/vivi64/TestViCommands.*`)
  - Box-drawing implementation (`vivi/vivi64/keisen.cpp`)
- **Commercial Editions (ViVi 3 & 4)**:
  - ViVi 3: `%USERPROFILE%\Documents\個人ツール\vivi3`
  - ViVi 4: `%USERPROFILE%\Documents\個人ツール\vivi4`
  - Help documentation (`vivihelp.CHM`): Decompiled into `docs/references/vivi4_help/` for specification lookups.

---

## 3. Multi-Crate Architecture (Cargo Workspace)
The editor core is abstracted into a headless session layer shared identically between the terminal TUI (`vivivi-app`) and the native desktop GUI (`vivivi-gui`) across a 6-crate workspace.

```mermaid
graph TD
    Gui["vivivi-gui (Desktop GUI: egui / eframe)"]
    App["vivivi-app (Headless Core Library & TUI Entrypoint)"]
    Core["vivivi-core (GapBuffer, UndoMgr, Cursor, Encodings)"]
    Vi["vivivi-vi (Vi State Machine, Command Parser, Registers, Ex)"]
    Modes["vivivi-modes (CSV, Keisen, Outline, Hex, LSP, Tree-sitter)"]
    Moult["moult-update (In-Place Self-Update Engine)"]

    Gui --> App
    Gui --> Vi
    Gui --> Modes
    Gui --> Core
    Gui --> Moult
    App --> Vi
    App --> Modes
    App --> Core
    App --> Moult
    Vi --> Core
    Vi --> Modes
    Modes --> Core
```

| Crate Name     | Responsibilities & Roles                                                                                                    | Dependencies                  |
| :------------- | :-------------------------------------------------------------------------------------------------------------------------- | :---------------------------- |
| `vivivi-core`  | GapBuffer, line manager, cursor, UndoMgr, persistent undo (undofile), early charset/newline detection, bracket match        | None                          |
| `vivivi-vi`    | Vi state machine, command parser, register history, motions, visual block, custom extensions, folding, ex commands          | `vivivi-core`, `vivivi-modes` |
| `vivivi-modes` | Editing assists & tooling: keisen, CSV, expr subst, DIFF, Git, template, ToDo, folding, grep, filer, PDF, Hex, LSP, AST     | `vivivi-core`                 |
| `moult-update` | GitHub Releases async query, SHA-256 verification, Windows in-place binary swap, synchronized GUI/TUI pair upgrade          | None (Standalone crate)       |
| `vivivi-app`   | Headless session core (`App`, `Tab`, `WindowTreeNode`), Ratatui TUI frontend, configuration & theme management              | Core / Vi / Modes / Moult     |
| `vivivi-gui`   | Native desktop GUI (`egui` / `eframe`), inline Japanese IME, minimap, gravity-drop animation, 2D force-directed graph       | All crates                    |

---

## 4. Crate Details & Module Hierarchy

### 4.1 `vivivi-core`
Provides fundamental data structures, transactional undo, and encoding I/O.
- `gap_buffer.rs`: $O(1)$ local edit GapBuffer with dynamic reallocation.
- `undo/`: Transactional undo manager and Persistent Undo (`.undofile`) serializer/deserializer.
- `buffer/`: `TextBuffer` integrating `GapBuffer` / `PieceTreeBuffer` and `UndoMgr` (`mod.rs`, `edit.rs`, `lines.rs`) with persistent undo hooks.
- `piece_tree.rs`: `PieceTreeBuffer` for full editing of Gigabyte-scale Lv.3 files (paired with `memmap2`).
- `encoding.rs`: BOM detection, UTF-8 / Shift_JIS / CP932 / EUC-JP / UTF-16LE/BE conversions, and early signature detection.
- `cursor.rs`: Buffer coordinate tracking (line, column, byte offset).
- `paren.rs`: Matching bracket search for `()`, `{}`, `[]`, `<>` skipping strings and comments.
- `swap.rs`: Crash recovery swap file (`.swp`) checkpointing and restoration.
- `line_mgr.rs`: Line metadata manager (bookmarks, folding, and line offset state).
- `mmap_buffer.rs`: Read-only memory-mapped buffer (`memmap2`) for ultra-large files (100MB–1GB+).
- `search.rs`: Text search options (case-insensitive, regex, whole-word) and match result models.

### 4.2 `vivivi-vi`
Handles Vi/Vim/ViVi modal state transitions, key sequence parsing, and ex commands.
- `mode.rs`: Mode definitions for Normal, Insert, Replace, Visual, VisualLine, VisualBlock, CommandLine.
- `command.rs` / `parser/`: Stateful command parser handling counts, registers, 2-key sequences, Fold actions (`zc`, `zo`, `za`, `zM`, `zR`, `z<lvl>`), and Git hunk navigation (`]c`, `[c`).
- `register.rs`: Unnamed, named, system clipboard, and rectangular (`BlockWise`) registers.
- `engine/`: Decomposed submodules (`mod.rs`, `motion.rs`, `operate.rs`, `visual.rs`, `text_object.rs`, `ex.rs`, `exec.rs`, `exec_edit.rs`, `helpers.rs`).

### 4.3 `vivivi-modes`
Houses editing assistance modes and tooling engines.
- `hex.rs`: Binary hex editor engine (`HexDocument`, `HexCursor`, nibble editing, Undo/Redo, byte search).
- `lsp/`: LSP v3.17 client (`protocol.rs` JSON-RPC 2.0 / Content-Length, `client.rs` background stdio transport, `manager.rs` diagnostics, hover, definition & completion orchestration).
- `treesitter/`: `tree-sitter` AST parsing (18 languages: Rust, C/C++, Python, JS/TS, JSON, Markdown, SQL, PL/SQL, Java, HTML, Bash, Go, Ruby, TOML, PowerShell, YAML, XML, Batch), line token extraction, smart selection expand/shrink (`AstSelectionRange`), automatic diff incremental parsing (`parse_incremental`).
- `trim.rs`: Zero-copy trailing whitespace trimming for ASCII spaces, tabs, and full-width spaces.
- `diff.rs` / `difflog.rs`: LCS Unified Diff generation and `.difflog` revision backups.
- `git.rs`: Zero-dependency `git` CLI async snapshot, `HEAD`-relative line diff, hunk navigation, and revert/stage engine.
- `archive.rs`: `.zip` archive listing and read-only tab viewing (with Shift-JIS filename decoding and security guards).
- `template.rs` / `todo.rs` / `folding.rs` / `grep.rs` / `filer.rs` / `project.rs` / `print.rs`.
- `migemo.rs` / `keisen/` / `outline.rs` / `csv.rs` / `expr_subst.rs` / `conv.rs` / `align.rs` / `renumber.rs` / `dabbrev.rs` / `abbrev.rs` / `dynamic_macro.rs` / `lex_edit.rs` / `zen_coding.rs` / `calc.rs` / `syntax/`.

### 4.4 `moult-update`
Standalone application-agnostic self-update crate.
- `check.rs`: GitHub Releases API query (with OS native trust-store TLS via `platform-verifier` and Windows system proxy auto-detection), TTL + ETag (`If-None-Match` / `304`) caching, retries, prerelease/skip evaluation, and `semver` comparison.
- `download.rs`: Cancellable streaming download, mandatory SHA-256 verification, Zip Slip protected extraction.
- `swap.rs` / `cleanup.rs`: Install-dir write permission probe, Windows lock-free `.old` rename & swap, argument/tab-preserving restart, and retryable `.old` & staging cleanup on startup.
- `log.rs`: Zero-dependency rotating file logger (256 KiB 1-generation `.old` rotation, wired to `%USERPROFILE%\.vivivi\logs\update.log`).

### 4.5 `vivivi-app`
Provides the headless session layer and terminal TUI frontend.
- `config/` (`mod.rs`, `types.rs`, `template.rs`) / `theme.rs` / `panic_log.rs`: 6-category TOML configuration, 7 built-in color themes, panic logs, and `vivicrsh.out` aggregate crash dump engine.
- `tui/app/`: Session state & LargeFile mode (`mod.rs`), multi-tab management (`tabs.rs`), window splitting (`windows.rs`), file I/O (`files.rs`), external file change detection (`file_watch.rs`), safety guards (`runtime_guards.rs`), external process piping (`process.rs`), Hex/LSP/Tree-sitter orchestration (`lsp_treesitter.rs`), Zed-style Git integration (`git.rs`), and editing helpers (`editing_ops.rs`, `dialogs_and_config.rs`, `update.rs`, `tools/`).
- `tui/event/`: Key dispatch (`mod.rs`, `modes.rs`), modals (`modals.rs`), Hex input (`hex.rs`), Windows shortcuts (`windows_keys.rs`), and Ex command execution (`ex/mod.rs`, `ex/settings/`, `ex/substitute.rs`, `ex/text.rs`, `ex/tools/` [`mod.rs`, `diff_and_grep.rs`, `lsp_and_ast.rs`, `views_and_meta.rs`]).
- `tui/ui/`: Modular TUI widgets & shared help Markdown parser (`editor.rs`, `help.rs`, `markdown.rs`, `hex_view.rs`, `lsp_view.rs`, `outline.rs`, `status.rs`, `settings.rs`, `cmd_exec.rs`).

### 4.6 `vivivi-gui`
Provides the native desktop GUI frontend powered by `egui` / `eframe`.
- `app/`: Main update loop (`mod.rs`), canvas renderer (`canvas/`: `mod.rs`, `editor_pane.rs`, `editor_pane_line.rs`, `editor_pane_pointer.rs`, `csv_grid.rs`, `cursor.rs`, `helpers.rs`, `hex.rs`, `image_view.rs`, `minimap.rs`, `scrollbar.rs` [3-lane Overview Ruler scrollbar]), input & IME protection & particles (`input/`: `mod.rs`, `event_handlers.rs`, `keymap.rs`), UI panels (`panels/`: `mod.rs`, `icon_renderer.rs` [9 vector icon themes], `ui_icons.rs`, `top_bar.rs`, `menu_dropdown.rs`, `sidebar.rs`, `sidebar_search.rs`, `sidebar_outline.rs`, `sidebar_git.rs` [read-only Git panel], `bottom_bar.rs`, `zen.rs`), modals (`modals/`: `mod.rs`, `diff_viewer.rs`, `git_hunk.rs`, `help_preview.rs`, `markdown_preview.rs`, `history_filer.rs`, `lsp_cmd.rs`, `save_as.rs`, `tips.rs`), 2-pane preferences dialog (`settings_dialog/`: `mod.rs`, `tabs_basic.rs`, `tabs_advanced.rs`), and asynchronous file tree (`async_tree.rs`).
- `image_viewer.rs`: SVG (`resvg` pipeline) and lightweight raster image (PNG / JPEG / GIF / WebP / BMP / ICO) decoding, safety limits, and LRU texture caching.
- `session.rs`: Workspace/session persistence and restore (tabs, splits, cursors, expanded tree).
- `ambient_audio.rs`: Procedural ambient sound synthesis (5 color noises: White, Pink, Brown, Grey, Green with gentle low-pass softening, ultra-slow subtle drift, and light stereo crossfeed) for Zen mode with lazy-initialized `cpal` output stream management.
- `mermaid.rs`: Pure-Rust Mermaid diagram SVG generation (`mermaid-rs-renderer`) and `resvg` rasterization with lazy font initialization, theme-aware LRU texture caching, and click-to-zoom viewer state.
- `visualize.rs`: 2D Force-Directed Graph for project dependency and freshness visualization.
- `particles.rs`: Gravity-drop character deletion physics and 0% CPU reactive idle control.
- `fonts.rs`: Automatic font discovery and registration prioritizing `PlemolJP` for monospace and proportional families.
- `ime_ctrl.rs`: Windows IME ON/OFF state control (auto-disable on Normal mode transition and optional restore on Insert/Replace).
- `shell_integration.rs`: UAC-free Windows Explorer integration ("Open with Vivivi" context menu and SendTo registration in user scope).
- `theme.rs`: Dynamic conversion from shared `vivivi-app` themes to `egui::Visuals` and unified rounded styling.
- `window_state.rs`: Window position, size, and maximize-state persistence with multi-monitor off-screen safety guards.

---

## 5. Design Decisions & Related Specifications
- **Zero-Bloat Core Tools**:
  - PDF generation, LCS diffing, persistent undo serialization, and JSON-RPC framing are implemented in clean Rust with minimal external dependencies.
- **Detailed Design Documents**:
  - For desktop GUI architecture and styling details, see [GUI_DESIGN.md](./GUI_DESIGN.md).
  - For configuration schema and theme specifications, see [SETTINGS_DESIGN.md](./SETTINGS_DESIGN.md).
