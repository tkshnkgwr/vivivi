# vivivi: Development Roadmap & TODOs (TODO)

> [!NOTE]
> This document focuses on **Active TODOs** and **On Hold / Future Ideas**.
> For detailed release history, see [CHANGELOG.md](./CHANGELOG.md). For architecture and feature overview, see [ARCHITECTURE.md](./ARCHITECTURE.md).

---

## 1. Active TODOs

### ✨ Features

- [ ] **AI API-Powered Translation & Summarization (Tooltip, Markdown Preview & Save)**
  - **Backend Architecture (Pluggable Providers via Existing `ureq`)**:
    - Standardize on **AI APIs (Gemini API / OpenAI-compatible API)** while supporting **local LLMs (Ollama / LM Studio)** through the same interface
    - Configure `endpoint`, `model`, and `api_key_env` (environment variable reference only; no raw keys) in `config.toml`, running requests asynchronously on background threads
    - Support chunked processing for large documents and clearly indicate the active target (local vs. cloud)
  - **Phase 1 (Selection Translation Tooltip)**:
    - Trigger translation from Visual / VisualLine selection via shortcut (e.g., `Alt+T`) or context menu, displaying results in a floating tooltip reusing the LSP hover popup mechanism (copy button, dismiss on `Esc` or cursor move)
  - **Phase 2 (Full-Document Translation / Summarization & Save)**:
    - Run `:translate` / `:summarize` (or via `Tools` menu) and render results in the Markdown preview modal with **Save to file (`s`)** and **Open in new tab (`t`)** actions
  - **Phase 3 (UX Enhancements)**:
    - Streaming output, target language toggle (JA ⇄ EN), and context menu integration

- [ ] **Archive Viewer: Phase 2 (Additional Formats & Extraction)**
  - *(Note: Phase 1 `.zip` listing, read-only tab viewing, Shift-JIS filename decoding, and security guards are already implemented.)*
  - Local extraction for selected entries or full archives
  - `.tar` / `.tar.gz` / `.tgz` / `.gz` format support
  - Nested archive browsing

- [ ] **Integrated Terminal Pane (Under Consideration)**
  - **Evaluation**: Weigh startup speed, binary size, and maintenance cost of Windows ConPTY (`portable-pty`) + VT100 emulation against external terminals and `:!` command execution
  - **Proposed Design**: Collapsible bottom panel (e.g., toggle with `` Ctrl+` ``) with **lazy shell initialization on first open** so normal editor startup speed remains unaffected
  - [ ] **Step 1 (MVP)**: Single terminal (`pwsh`) lazy launch, interactive I/O, resize handling, and clean process shutdown
  - [ ] **Step 2 (Usability)**: Scrollback buffer, mouse text selection & copy/paste, and Japanese IME input refinement
  - [ ] **Step 3 (Extensions)**: Multiple terminal tabs, shell selector (`pwsh` / `cmd`, etc.), and clickable URL navigation

- [ ] **Unified Fuzzy Search for Command Palette**
  - Unify GUI `Ctrl+Shift+P`, Ex commands, recent commands, files, and settings under a fast fuzzy search palette.

- [ ] **Lightweight Git Operations in Sidebar (Stage / Unstage / Discard / Quick Commit)**
  - Extend the existing read-only Git sidebar panel (with inline Diff preview) to support staging/unstaging, discarding changes (checkout), and simple commit message entry.

### 🛠️ Quality & Refactoring

- [ ] **Incremental Refactoring of Large Files & Long Functions (Waves 1–3 Completed)**
  - *(Note: 11 files across GUI core, Vi engine, TUI, and core buffer/config/tools have been split: as of Wave 3 completion, production files >600 lines reduced 24→18 and functions ≥150 lines reduced 57→50. Including subsequent features, current counts as of 2026-12-28 are 23 production files >600 lines and 53 functions >150 lines.)*
  - Continue gradually splitting remaining large files and long functions starting from frequently touched areas.

### 📦 Distribution & Platforms

- [ ] **Windows Package Managers Support (Scoop / Winget) (Medium priority)**
  - **Scoop**: Create custom bucket (`scoop-bucket`) and `vivivi.json` manifest for portable, non-admin distribution
  - **Winget**: Submit package manifest to `microsoft/winget-pkgs` using `wingetcreate`
  - Establish release automation workflow tied to GitHub Releases portable zip assets
- [ ] **macOS Support (Low priority)**
  - Validate and ensure compatibility for TUI / GUI, keybindings, fonts, and IME under macOS
- [ ] **Linux Support (Low priority)**
  - Validate and ensure compatibility for TUI / GUI under Linux (X11 / Wayland)

---

## 2. On Hold / Future Ideas

Ideas currently deferred based on binary lightweightness, practical alternatives, or priority.

| Category        | Feature                                          | Summary & Reason for Deferral                                                                                |
| :-------------- | :----------------------------------------------- | :----------------------------------------------------------------------------------------------------------- |
| Automation      | Scripting Engine (Modern ViViScript)             | Rhai / Lua integration and built-in API layer; deferred to prioritize a lightweight single-binary design     |
| Automation      | Headless Invocation for AI Agents                | Expose encoding detection, PDF export, CSV alignment, etc. via CLI subcommands or MCP server                 |
| Automation      | Companion Tools Integration (MyNKF/MyMsg/MyTree) | Batch encoding conversion, always-on-top popup notifications/timers, and enhanced directory tree integration |
| Dev & Languages | Background `cargo check` / Diagnostics           | Deferred to preserve fast startup and avoid `target/` lock contention (use manual `:! cargo check` instead)  |
| UI/UX           | High-Res & Syntax-Colored MiniMap                | Current lightweight single-color line rendering is sufficient (future: offscreen texture cache approach)     |

---

## 3. Completed Milestones Summary

Summary of major completed milestones from `v0.0.1-alpha` through `v1.15.1` (see [CHANGELOG.md](./CHANGELOG.md) for details).

| Phase / Version             | Major Completed Highlights                                                                                                                                                                                                                                     |
| :-------------------------- | :------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Foundation–P3 (v0.1–v0.3)   | Multi-crate workspace, `GapBuffer` / `UndoMgr` / `TextBuffer`, core Vi engine, Keisen & CSV modes, TUI frontend                                                                                                                                                |
| Phase 4.1–4.5 (v0.4–v0.6)   | Split windows, Visual Block, Outline, Keisen protected edit, align, renumber, expr `:s`, BOX calc, dabbrev/dmacro/LexEdit/Zen-Coding, Migemo, fFtT, tags, Help, Grep, Diff, DiffLog, Persistent Undo, ToDo, Folding, 2-pane Filer, PDF export                    |
| Phase 4.6–4.8 (v0.7–v0.9)   | Gutter change markers, Recent/Favorites, Invisibles, Nested window tree, Multi-tab, `config.toml`, Early encoding detection/conversion, `.swp` recovery, OS clipboard, 20-language syntax highlighting                                                          |
| Beta QA (v0.9.9–v0.9.12)    | Manual test fixes, Vi extensions (text objects, `.`, `>>`/`<<`), CJK CIDFont PDF, external TOML themes, Windows key coexistence, panic logs, test sandboxing                                                                                                   |
| Phase 5 (v1.0–v1.5)         | Desktop GUI (`vivivi-gui`), Minimap, Gravity drop animation, Async file tree, Hex editor, Project visualizer, Tree-sitter (18 languages), LSP client, Large File Lv.2/Lv.2.5, RO mode, Markdown preview, `moult-update`, CI release                            |
| Enhancements (v1.6–v1.8)    | Windows Explorer integration, Zed-style Git integration, Mermaid rendering & print SVG embedding, ZIP archive viewer, Zen Mode (Pomodoro + 5 color noises), Sidebar Grep, TSV mode, Japanese GUI menu, Side-by-Side Diff, Zed themes                           |
| Growth & Opt (v1.9–v1.12)   | Gigabyte File Lv.3 (`PieceTreeBuffer` + `memmap2` full editing), Sidebar Git Panel (read-only with quick Diff preview), auto-update UX improvements, bug fixes & quality refinements                                                                           |
| Usability & QA (v1.13)      | External file change detection & auto-reload (with confirmation banner), workspace/session persistence & restore (tabs, splits, cursors, expanded tree), dark mode contrast fix for restart badge & colored icon buttons, incremental refactoring (Waves 1–3)  |
| Search & UI (v1.14)         | Grep keyword highlighting & `hlsearch` sync, single-open & parallel search, configurable exclude patterns, Zen noise tooltips, recursive tree file counts (`999+`), Collapse All button, Git panel total `+N -M` line counts, parallelized CI release           |
| UI Icons & Images (v1.14.1–v1.15.0) | Unified monochrome line-art GUI icons & Sidebar/Minimap icon toggles (v1.14.1), SVG preview & lightweight raster image viewer (PNG/JPEG/GIF/WebP/BMP/ICO), inline Markdown ```` ```svg ```` blocks & LRU cache (v1.15.0)                                        |
