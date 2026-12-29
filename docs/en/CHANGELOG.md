# vivivi: Changelog

All notable changes to this project will be documented in this file. The format is based on [Keep a Changelog](https://keepachangelog.com/), and this project adheres to [Semantic Versioning](https://semver.org/).

---

## [1.17.0] - 2026-12-29

### Added
- **Full Bilingual (Japanese / English) UI Localization Across GUI, TUI, Preferences & Core Messages (`vivivi-app`, `vivivi-gui`)**:
  - Introduced a shared i18n helper (`i18n.rs`) in `vivivi-app` and added English localization for all 13 built-in theme descriptions, OnePointTips, cursor shape / icon theme labels, and ambient audio presets.
  - Replaced mixed Japanese+English labels across GUI Preferences, sidebars, modals, buttons, TUI screens, and major backend status/Ex responses so Japanese mode shows Japanese only and English mode shows English only (zero Japanese text).
  - Added live draft language preview in the GUI Preferences dialog so switching to English immediately updates the entire dialog before saving, and added a Display Language toggle to the TUI Preferences modal.

### Fixed
- **Sidebar Git Changed Files Scroll Snap-Back (`vivivi-gui`)**:
  - Fixed a type mismatch in `egui` temporary state lookup (`get_temp` vs. `insert_temp`) that caused `scroll_to_me` to trigger every frame and snap the changed-files list back to the selected row on mouse wheel scrolling, with a regression test.
- **GUI Two-Pane Filer (`:filer`) Window Growth on Cursor Movement (`vivivi-gui`)**:
  - Fixed pane width/height calculation to accurately subtract `item_spacing.x`, center separator width, and each `Frame`'s `inner_margin` and `stroke` thickness, and assigned a stable window ID, with a regression test.

---

## [1.16.0] - 2026-12-29

### Added
- **6 Classic Vim Built-In Color Themes (13 Presets Total, `vivivi-app`)**:
  - Added `desert`, `gruvbox-dark` (alias `gruvbox`), `molokai`, `solarized-light`, `nord`, and `catppuccin-mocha` (alias `catppuccin`) to the built-in presets with automatic deployment to `%USERPROFILE%\.vivivi\themes\` and instant switching via `:colo`, menu bar, and Preferences.
  - Added backward-compatible `description` (`#[serde(default)]`) to `ThemeMeta`, displaying `[Dark]`/`[Light]` labels, hover tooltips, and a 5-color swatch + description bar in the GUI Preferences dialog, as well as theme descriptions in the TUI Preferences modal.
- **Subcategories & Expanded Guides in Preferences Dialog (`vivivi-gui`)**:
  - Kept the fixed `920×640` dialog dimensions while introducing 11 indented subcategories (`SettingsSubCategory`) in the left navigation pane so every page fits without scrolling.
  - Added dedicated subcategories under Tools for **Migemo Romaji Japanese Search** (including external SKK dictionary `SKK-JISYO.L`/`.M` placement, auto-detection, and encoding notes) and **Intelligent Editing Assistants & Macros** (Dabbrev, Dynamic Macro, LexEdit, Abbreviation, and Zen-Coding).
- **Horizontal Scrollbar in `:se nowrap` / CSV Mode (`vivivi-gui`)**:
  - Added a `14px` bottom horizontal scrollbar when line wrapping is disabled, supporting click/drag, horizontal wheel, `Shift`+wheel, and wheel-over-bar scrolling.
  - Preserved manual horizontal scroll positions across frames so users can inspect long lines even when the cursor rests on a shorter line.

### Changed
- **Two-Pane Filer (`:filer`) TUI & GUI Usability Enhancements (`vivivi-modes`, `vivivi-app`, `vivivi-gui`)**:
  - Added `scroll_offset` and `adjust_scroll()` to `FilerPane` so the TUI Filer matches the GUI Filer's minimal viewport-stable scrolling behavior.
  - Added a center vertical separator and framed pane cards with distinct active/inactive styling to the GUI Filer so the left/right boundary is clearly visible.
- **Bilingual Documentation & Online Help Sync**:
  - Updated `docs/{ja,en}/{SETTINGS_DESIGN,SPECIFICATION,USER_GUIDE}.md`, `docs/{ja,en}/settings/themes_spec.md`, and `doc/help/{index,theme}.md` to reflect all 13 built-in themes.

### Fixed
- **Mouse Wheel Upward Scroll Snap-Back Under `:se wrap` (`vivivi-gui`)**:
  - Unified visual-row and fold calculation between `apply_editor_mouse_wheel` and the soft-wrap canvas adjustment so upward scrolling near the bottom of wrapped documents no longer snaps back on the next frame, with an E2E regression test.

---

## [1.15.1] - 2026-12-28

### Fixed
- **Safety Hardening for Terminal Guard & Boundary Clamping (`vivivi-app`, `vivivi-gui`)**:
  - Moved `TerminalGuard` initialization immediately after `enable_raw_mode()?` so raw mode is reliably restored if subsequent terminal setup fails (`crates/vivivi-app/src/tui/mod.rs`).
  - Replaced unchecked `as u16` truncation in TUI outline scrolling with `saturating_sub` / `saturating_add` and `u16::try_from(...).unwrap_or(u16::MAX)` (`crates/vivivi-app/src/tui/ui/outline.rs`).
  - Added explicit finite-value fallback and `clamp(1.0, f32::from(u16::MAX))` when computing GUI logical editor rectangles (`crates/vivivi-gui/src/app/canvas/mod.rs`).
- **Tag Checkout on Manual Release Dispatch (CI)**:
  - Added `ref: ${{ github.event_name == 'workflow_dispatch' && inputs.tag || github.ref }}` to both `actions/checkout@v4` steps in `.github/workflows/release.yml` so manual reruns against older tags check out the requested tag.

### Changed
- **Workspace Metadata Unification & Full Bilingual Docs Sync**:
  - Added `repository.workspace = true` across `vivivi-core`, `vivivi-vi`, `vivivi-modes`, `vivivi-app`, and `vivivi-gui` `Cargo.toml` manifests.
  - Synchronized `README.md`, `README_JA.md`, and `docs/{ja,en}/` (reorganized `docs/en/SETTINGS_DESIGN.md` into the hub-and-spoke layout, updated built-in theme count to 7, documented `v1.15.0` image viewer specs and `TEST_REPORT.md` 926 passed results, and fixed Markdown layout/table alignment).

---

## [1.15.0] - 2026-12-25

### Added
- **SVG Preview & Limited Raster Image Viewer (`vivivi-gui`)**:
  - Added SVG previewing backed by the existing `resvg` pipeline and a lightweight raster image viewer powered by `image` (`default-features = false`, limited to `png`, `jpeg`, `gif`, `webp`, `bmp`, and `ico`) in `src/image_viewer.rs` and `src/app/canvas/image_view.rs`.
  - Added a line-icon toolbar with resolution/file-size readout, Fit / Actual 100% / custom zoom (`-` / `+`), and Checker / Dark / Light backdrop toggles for transparent images.
  - SVG files open in preview mode by default with "Edit Source" / "Back to Preview" switching that immediately re-renders unsaved buffer edits; raster files include a "Hex View" toggle to switch to `:hex`.
  - Added safety guards (32 MiB / 8192px max for raster, 4 MiB max for SVG, 16-entry LRU texture cache), format-detection fallback on mismatched extensions, and file size + mtime cache keys for automatic reload on external changes.
- **Inline `svg` Code Blocks in Markdown Preview (`vivivi-gui`)**:
  - Added `MermaidCache::get_or_render_svg()` to render fenced ```` ```svg ```` blocks inline with Diagram / Code toggling.

---

## [1.14.1] - 2026-12-25

### Changed
- **Unified GUI Emoji Icons to Monochrome Line Icons (`vivivi-gui`)**:
  - Added 18 line icons (`ArrowUp`, `Download`, `SkipForward`, `Minus`, `Package`, `Star`, `SwapHorizontal`, `Maximize`, `Diagram`, `Cloud`, `Link`, `Copy`, `Scissors`, `SelectAll`, `Play`, `Pause`, `Lightbulb`, `Sparkles`) plus `StatusIconTone` / `split_status_message_icon()` in `ui_icons.rs`, converting leading emojis in status messages (such as `:checkupdate` checking and up-to-date notices) to line icons in the GUI while keeping TUI-compatible strings intact.
  - Replaced emoji icons with monochrome line icons across update badges, Preferences, the sidebar (context menus, warnings, parent directory, cloud/symlink rows), Diff Viewer, Recent/2-Pane Filer, Markdown Preview, OnePointTips, editor context menu, external-change banner, Zen mode controls, and Visualize guide overlay.
- **Icon-Only Top Bar Sidebar / Minimap Toggle Buttons (`vivivi-gui`)**:
  - Extended `ui_icon_selectable()` to support empty labels (`""`) and removed text labels from the top-bar Sidebar and Minimap toggle buttons, displaying centered icons with hover tooltips.

---

## [1.14.0] - 2026-12-25

### Added
- **Grep Search Keyword Highlighting & Editor `hlsearch` Sync (`vivivi-vi`, `vivivi-gui`)**:
  - Added `LayoutJob`-based match highlighting in sidebar `Search` results with leading-whitespace offset adjustment (`trim()`) and long-line windowing.
  - Added `ViEngine::set_last_search_pattern()` so clicking a search match syncs the query (preserving `grep_ignore_case` via `(?i)`) with editor `hlsearch` and `n` / `N` navigation.
- **Configurable Exclude Folders & Patterns for Grep (`vivivi-modes`, `vivivi-app`, `vivivi-gui`)**:
  - Added `[tools].grep_exclude_patterns` (default: `["target", "node_modules", "build", "dist"]`, supporting `*` / `?` wildcards and relative paths), an exclude input field in the sidebar `Search` tab, and editing support under Preferences -> Tools.
- **Zen Mode Noise Description Tooltips (`vivivi-gui`)**:
  - Added `AmbientSoundKind::description_ja()` and attached hover tooltips to the ambient sound `ComboBox` and all 5 noise presets (White, Pink, Brown, Grey, Green).
- **File Tree Recursive Folder File Counts & "Collapse All" Button (`vivivi-app`, `vivivi-gui`)**:
  - Added async recursive folder file counting with caching and an immediate 999-file cap (`999+`), toggleable via `[appearance.gui].show_tree_file_count` (default `true`).
  - Added a "Collapse All" icon button (`UiIcon::CollapseAll` / `collapse_all()`) next to the Refresh button in the `Files` tab header.
- **Total Added / Deleted Line Counts in Git Panel (`vivivi-modes`, `vivivi-gui`)**:
  - Added `parse_git_numstat()` and bounded recursive line counting for untracked files/directories, displaying `{count}件 +N -M` on a second header row resilient down to the minimum 160px sidebar width.

### Changed
- **Grep Search Performance Optimization (`vivivi-modes`)**:
  - Combined double file opens (`is_binary_file()` + `fs::read_to_string()`) into a single `fs::read()` with leading-1 KiB NUL byte detection, and enabled parallel worker search via `std::thread::scope` for 16+ files.
- **Parallelized CI Release Workflow (`.github/workflows/release.yml`)**:
  - Split `verify` (fmt / clippy / test / doctest / doc) and `build-release` (Windows x86_64 build & packaging) into parallel jobs, publishing the GitHub Release in `publish-release` once both succeed.

### Fixed
- **Audit Fixes for Boundary Conditions, Rendering & Sync (`vivivi-modes`, `vivivi-gui`)**:
  - Fixed a UTF-8 boundary slicing panic in `matches_exclude_pattern` on multibyte paths by switching to byte-slice comparison (plus normalizing leading `./` and `/`).
  - Ensured deterministic parallel Grep ordering (`target_files.sort()`) and fixed false-positive `truncated = true` when match count equals `max_matches` exactly.
  - Fixed missing repaints during async folder file counting (`is_counting_files()` + `request_repaint_after(50ms)`) and clipped folder labels so they never overlap right-aligned badges.
  - Fixed highlight end offsets for matches spanning leading whitespace, and stopped Settings Cancel from overwriting sidebar-edited `grep_exclude_filter`.

---

## [1.13.0] - 2026-12-23

### Added
- **External File Change Detection & Auto-Reload (`vivivi-app`, `vivivi-gui`)**:
  - Lightweight `mtime` + file size (`FileDiskStamp`) tracking to detect external edits and deletions.
  - Clean buffers auto-reload while preserving cursor/scroll/split state; dirty buffers display a confirmation banner (Reload / Ignore) to prevent data loss.
- **Workspace / Session Persistence & Restore (`vivivi-gui`)**:
  - Saves and restores tabs, split layouts, cursor/scroll positions, sidebar visibility/width, and expanded folders per workspace (controlled by `[general].restore_session = true` in `config.toml`).

### Changed
- **Incremental Refactoring of Large Files & Long Functions (Waves 1–3)**:
  - Split 11 core files across GUI, Vi engine, TUI, and core buffer/config/tools (production files >600 lines: `24→18`, functions ≥150 lines: `57→50`).

### Fixed
- **Untracked Parent Directory Git Status Inheritance (`vivivi-modes`)**:
  - Inherit `Untracked` status from parent directories reported as `?? dir/` by `git status --porcelain=v1 -z` so nested files display the proper color in the file tree.
- **Dark Mode Contrast Fix for Restart Badge & Colored Icon Buttons (`vivivi-gui`)**:
  - Fixed `ui_icon_button_colored` passing `ui.visuals().text_color()` instead of `fg_override` to `layout_no_wrap`, improving readability on accent-colored badges and banners.

---

## [1.12.0] - 2026-12-22

### Added
- **Sidebar Git Panel (Read-only) (`vivivi-gui`)**:
  - Extended the left sidebar to 4 tabs (`Files` / `Search` / `Outline` / `Git`) and added `sidebar_git.rs`.
  - Designed strictly as **read-only** (no stage / commit / revert commands): the upper pane lists modified, added, untracked, deleted, renamed, and conflicted files (with branch name, change count, and refresh button), and the lower pane displays a quick Diff preview for the selected file (3 context lines with red/green highlights and clickable hunk headers to jump to that line).
  - Includes binary detection (first 8 KiB), >2 MiB size guard, 200-line cap for untracked/deleted files, and diff caching keyed by `(file, status, generation)`.
  - Works alongside the existing editor left-gutter diff bars (green: added, blue: modified, red: deleted).
- **Documentation, Built-in Help & OnePointTips Sync**:
  - Updated `docs/{ja,en}/TODO.md`, `ARCHITECTURE.md`, `SPECIFICATION.md`, `USER_GUIDE.md`, and `doc/help/{index,tools}.md` documenting the read-only Git panel.
  - Added a OnePointTip for the sidebar Git panel in `crates/vivivi-app/src/tips.rs` (total 29 tips).

---

## [1.11.0] - 2026-12-22

### Added
- **Clickable Help TOC Links & Embedded Fallback for All Topics (`vivivi-app`, `vivivi-gui`)**:
  - Made Markdown links in the GUI help viewer clickable to navigate directly to target help topics (external URLs open in the default browser), and added a "Contents" button in the toolbar to return to `index.md`.
  - Embedded all 22 `doc/help/*.md` files via `include_str!` (`App::embedded_help_doc`) so topics such as `:help zen` remain available even after binary-only self-updates or standalone launches.
- **Expanded OnePointTips (`vivivi-app`, `vivivi-gui`)**:
  - Added 8 new tips (total 28) covering sidebar Grep search, command/search history, Zen mode, Git hunks, side-by-side Diff viewer, `.zip` browsing, recent/favorite files, and `Ctrl+G`/`Ctrl+L`.
  - Enriched all 28 tip descriptions with concrete examples and related `:help` references, enlarged the modal (`600×360`), and made the body scrollable.
- **Updated Built-in Help Documentation (`doc/help/`)**:
  - Updated `index.md`, `basic.md`, `tools.md`, and `zen.md` for async Grep, side-by-side Diff, Git hunks, `.zip` browsing, large-file editing, and Zen mode default volume (20%).

### Fixed
- **Prevented UI Freeze During Grep Search (`vivivi-modes`, `vivivi-gui`)**:
  - Moved Grep execution to a cancellable background thread with safety limits, symlink/cloud-placeholder guards, and virtual scrolling. Defaulted the target folder to the current root folder and the extension filter to `md,txt`.
- **Fixed Flickering in History, Filer, and Outline Lists (`vivivi-gui`)**:
  - Applied `auto_shrink([false, false])` to scroll areas and invoked `scroll_to_me` only when the selected row changes in clipboard history (F6), recent files (F7), the 2-pane filer, and the Outline tab.
- **Applied Paper Layout Settings to Print Preview (`vivivi-app`, `vivivi-gui`)**:
  - Reflected paper size (A4 / B5 / Letter), orientation (Portrait / Landscape), and margin (Narrow / Normal / Wide) changes immediately in print preview column/line counts.

---

## [1.10.2] - 2026-12-21

### Added
- **Normal Mode `Ctrl+G` / `Ctrl+L` (`vivivi-app`)**:
  - `Ctrl+G`: Displays the current file name, total line count, byte size, and cursor position (percentage, line, column) on the status line.
  - `Ctrl+L`: Redraws the screen and shows a confirmation message on the status line.

---

## [1.10.1] - 2026-12-21

### Changed
- **Version Bump & CI Formatting Fix**:
  - Ran `cargo fmt --all` to resolve the GitHub Actions CI `Format check` failures in `mod.rs`, `bottom_bar.rs`, and `ui_icons.rs`.

---

## [1.10.0] - 2026-12-21

### Added
- **Unified Monochrome Line Icons Across GUI (`vivivi-gui`)**:
  - Added `Save`, `Zap`, `Close`, `Sync`, `GitBranch`, `Lock`, `Unlock`, `FileText`, `Trash`, `Plus`, `Printer`, and `Clipboard` to `UiIcon`, along with `ui_icon_button_colored`.
  - Unified icons for the Settings footer buttons (Save & Close / Apply / Cancel), Files refresh and retry buttons, bottom status bar Git branch / `[RO]` / updater badges, read-only banner, primary and secondary modals (Save As, Git Hunk Diff, Help, Preview, OnePointTips, History/Delete confirmation), and context menus.

### Changed
- **Top Bar Sidebar / Minimap Toggle Labels**: Removed the `"(Off)"` text suffix when inactive, switching strictly by active/inactive visual state while keeping labels fixed.

### Fixed
- **Sidebar Search Tab Input Focus Loss**: Excluded `SidebarTab::Search` from the per-frame `surrender_focus` guard during normal editing so text input works reliably.
- **TUI Settings Dialog Help Text**: Corrected the documented command for opening the settings dialog from `:preferences / :set` to `:preferences / :settings`.

---

## [1.9.0] - 2026-12-21

### Added
- **Large File Support Lv.3 (`PieceTreeBuffer` + `memmap2` Full Editing & Streaming Save)**:
  - Added `PieceTreeBuffer` to `vivivi-core` and integrated it transparently into `TextBuffer` with lazy loading, editing, and full Undo/Redo support.
  - Files exceeding 100 MB now open in editable `[LargeFile/PieceTree]` mode with safe streaming save via temporary files (avoiding Windows file-locking issues).
- **Monochrome Line Icon Unification (`vivivi-gui`)**:
  - Introduced `ui_icons.rs` and unified icons across the sidebar, top bar (Sidebar / Minimap), Zen mode (stopwatch / speaker), and Settings dialog (while preserving icon-theme previews).
- **Persistent Command & Search History (`history.toml`)**:
  - Automatically saves and restores Ex command (`:`) and search (`/`・`?`) histories in `history.toml`, navigable with Up/Down keys across restarts.

### Changed
- **Top Bar Layout Adjustments**: Vertically centered menu items and Sidebar / Minimap controls, keeping transparent borders and spacing to prevent neighboring items from shifting on hover/selection.
- **Zen Mode Adjustments**: Set the default ambient noise volume to `20%` and switched play/stop controls to icon-only buttons.
- **TODO.md Cleanup (JA/EN)**: Removed 4 obsolete items (multi-cursor editing, COM automation/IPC external control, C/C++-specific features, and document encryption).

---

## [1.8.0] - 2026-12-18 (updated 2026-12-21)

### Added
- **QuMaEditor-Style Zen Mode + Pomodoro Timer + Ambient Color Noise (GUI Only / `F11`)**:
  - Added Zen mode (`crates/vivivi-gui/src/app/panels/zen.rs`), temporarily hiding surrounding chrome (menu bar, tab bar, sidebar, status bar, minimap) so the editor expands across the full window width.
  - Added a floating top-right overlay with a Pomodoro timer (`25:00` work / `05:00` break, start/pause/reset/cycle counter) and ambient sound controls.
  - Implemented asset-free procedural synthesis (`crates/vivivi-gui/src/ambient_audio.rs`, lazy `cpal` stream) supporting 5 color noises (White, Pink, Brown, Grey, Green) with gentle high-frequency roll-off, ultra-slow subtle drift, light stereo crossfeed, play/stop toggle, and 0%–100% volume control.
  - Added `:help zen` (`doc/help/zen.md`) documenting characteristics, work use cases, and sleep-aid tips for each noise type.
- **Side-by-Side Document Diff Viewer**:
  - Added `Tools > Compare Documents (Diff)...` modal (`crates/vivivi-gui/src/app/modals/diff_viewer.rs`) with left/right swap, open-tab selection, and auto-detected encoding file loading.
- **Sidebar Grep Search Tab & Jump-to-File (`Ctrl+Shift+F`)**:
  - Added regex Grep search with directory/extension filters and case-sensitivity toggle, plus click-to-open navigation to the matched line/column.
- **Japanese GUI Menu Localization (Japanese Default / Language Toggle in Settings)**, **Zed-Style Color Themes (`zed-one-dark` / `zed-one-light`)**, **TSV Mode Support (`[TSV]` badge / `:tsv`)**, and **Sidebar Folder Context Menu ("Open Folder as Root")**.

### Fixed & Hardened
- **2026-12-21 Bug Fixes & Code Health Improvements**:
  - Added clear status notifications when expanding or navigating into Windows protected junction folders in the sidebar Files tree.
  - Unified TSV status text to `[TSV]` and made GUI Edit menu CSV/TSV checkmarks mutually exclusive by delimiter.
  - Fixed 2-pane filer (`:filer`) to fall back to the current working directory on unnamed buffers or bare relative filenames.
  - Prevented editor input capture while egui text widgets (such as the sidebar Grep input) hold keyboard focus.
  - Fixed Save As dialog `Esc`/IME handling, async tree timeout state resets, Pomodoro `NaN`/overflow guards, ambient audio stream error sync & cached filter coefficients, split `input.rs` into `input/{mod,keymap}.rs`, and centralized `zip` / `mermaid-rs-renderer` in `[workspace.dependencies]`.

---

## [1.7.2] - 2026-12-17

### Fixed
- **Status Bar Error Highlight False Positives**: Fixed normal file-open messages turning red when file paths contained keywords like `E` by sharing a common TUI/GUI error-detection helper.

---

## [1.7.1] - 2026-12-16

### Added & Fixed
- **Auto & Manual File Tree Refresh (Preserving Expanded Folders)**: Added silent background refresh on window refocus, saves, and external command runs while preserving expanded tree state.
- **Panic Log Leap-Day Calculation Fix**: Fixed date calculation edge case in `crates/vivivi-app/src/panic_log.rs`.

---

## [1.7.0] - 2026-12-15

### Added
- **Inline Mermaid SVG Embedding in Markdown Print / PDF Output (`vivivi-app`)**:
  - Integrated `mermaid-rs-renderer` into `print_engine.rs` so fenced ```` ```mermaid ```` / `~~~mermaid` blocks in Markdown documents are embedded as print-friendly light-theme inline `<svg>` diagrams in `:print` and `:pdf` HTML output (with `page-break-inside: avoid`, responsive max-width scaling, and safe raw-code fallback on empty/invalid blocks).
- **ZIP Archive Entry Listing & Read-Only Viewer (Phase 1: `vivivi-modes` / `vivivi-app` / `vivivi-gui`)**:
  - Added `crates/vivivi-modes/src/archive.rs` reusing the existing workspace `zip` and `encoding_rs` crates.
  - Automatically detects `.zip` files by extension + magic bytes and opens a Vim `zip.vim`-style read-only listing buffer (type, size, timestamp, path). Pressing `Enter` (TUI/GUI) or double-clicking (GUI) extracts the selected entry in memory into a new read-only tab (`archive.zip::path/to/file`) with automatic encoding detection and syntax highlighting based on the inner file extension.
  - Supports Shift-JIS (CP932) Japanese filenames in legacy Windows ZIPs, ZIP-bomb guards (50 MiB / 10,000 entry limits), path-traversal sanitization, and graceful error reporting for encrypted/corrupted archives.

### Fixed
- **Windows Git Diff / Hunk Navigation & GUI Refresh Fixes**:
  - Fixed `vivivi_modes::git::repo_relative_slash_path()` lowercasing paths on Windows, which caused `git show HEAD:<path>` to fail on mixed-case file/directory names (now matches repo root case-insensitively while preserving actual on-disk casing).
  - Synced active window `cursor` and `scroll` in `jump_to_git_hunk_index()` and `revert_git_hunk()`.
  - Requested periodic GUI repaint (`ctx.request_repaint_after`) while background Git refreshes are pending (`is_git_refresh_pending()`), ensuring diffs appear immediately after navigating folders and opening files from the sidebar.

---

## [1.6.0] - 2026-12-15

### Added
- **Mermaid Diagram Rendering in Markdown Preview (Zed Approach: `mermaid-rs-renderer` + `resvg` in `vivivi-gui`)**:
  - Renders fenced ```` ```mermaid ```` blocks offline in milliseconds (up to 23 diagram types) inside `:mdpreview` (`:mdp`) and `:help` without Node.js or external browsers.
  - Lazily initializes the font database on first diagram render (reusing existing `PlemolJP` / `BIZ UD Gothic` font discovery for Japanese labels), automatically adapts to active light/dark `GuiPalette` themes, caches textures via LRU keyed by `(code hash, palette, DPI)` with a 4096px max-side safety guard, and safely falls back to raw code on syntax errors (`crates/vivivi-gui/src/mermaid.rs`).
  - Supports auto-fit display, per-block Diagram/Code toggle, and a **click-to-zoom / actual-size (100%) viewer modal** with fit/actual/custom zoom, scrolling, and isolated `Esc` close.
- **CI Workflow & Release Verification Hardening**:
  - Added `.github/workflows/ci.yml` for PR / `main` push checks (`fmt`, `clippy`, `test`, `doctest`, `rustdoc -D warnings`) and added tag-vs-`Cargo.toml` version verification plus Rustdoc verification to `.github/workflows/release.yml`.

### Fixed & Hardened
- **TUI Terminal Safety & Startup File Loading**:
  - Fixed `usize` underflow panic on zero-width terminal resize in `tui/ui/mod.rs`.
  - Added RAII `TerminalGuard` in `tui/mod.rs` to guarantee terminal restoration on early error exits.
  - Unified startup first-file loading through `open_file_with_encoding` (ensuring LargeFile/mmap guards and error notifications) and deferred `.old` binary cleanup past `--help` / `--version`.
- **Parser & Updater Hardening**:
  - Hardened `expr_subst.rs` (`advance()` bounds safety, `NaN`/`inf` filtering, max parenthesis recursion depth of 128).
  - Added RAII temp archive cleanup on failed downloads and Zip Bomb limits (512 MiB / 4096 entries) in `moult-update`.

### Refactored & Docs
- **GUI Module & Large Test Splitting**:
  - Split `top_bar.rs` (`menu_dropdown.rs`), `help_preview.rs` (`markdown_preview.rs`), `minimap.rs` (`scrollbar.rs`), and `gui_settings_and_sidebar.rs` (`gui_overview_and_git.rs`).
- **Bilingual Docs, Bundled Help & LF Normalization**:
  - Synced `DEVELOPMENT.md`, `ARCHITECTURE.md`, `USER_GUIDE.md`, `MANUAL_TEST_GUIDE.md`, `TESTING.md`, and `doc/help/index.md`, and normalized 50 CRLF worktree files to LF.

---

## [1.5.0] - 2026-12-15

### Added
- **3-Lane Overview Ruler Vertical Scrollbar & Minimap Diff/Diagnostic Overlays**:
  - Added a persistent `14px` vertical scrollbar (Overview Ruler) along the right edge of the editor with 3 non-overlapping lanes: left (Git diff / unsaved changes), center (search hits in yellow & Vi bookmarks in cyan), and right (LSP errors in red / warnings in yellow / info in blue).
  - Overlaid Git diff bars + subtle row tints on the left edge of the Minimap and search/bookmark/LSP ticks on the right edge, backed by a revision-keyed search-hit cache.
- **"Save As..." Modal Dialog with Encoding & Newline Selection**:
  - Added `File -> Save As...` and `Ctrl+Shift+S` modal with native OS file browser, full `CharEncoding` dropdown (`UTF-8`, `UTF-8 (BOM)`, `Shift_JIS`, `EUC-JP`, `UTF-16LE`, `UTF-16BE`), and `NewlineType` selector (`LF`, `CRLF`, `CR`), backed by rollback-safe `App::save_file_as`.
- **9 Switchable File Icon Themes (Zero External Dependencies)**:
  - Added `appearance.gui.icon_theme` (`config.toml`) and a live-preview selector in Settings ("2. Appearance") supporting 9 vector/emoji themes (`Emoji`, `Catppuccin`, `Tabler`, `Phosphor`, `Lucide`, `Material`, `Seti`, `Symbols`, `VSCode`) across the sidebar Files tree and tab bar.
- **Auto-Update Rotating File Logger (`update.log`, 256 KiB 1-Generation Rotation)**:
  - Added a dependency-free rotating logger in `moult-update` wired to `%USERPROFILE%\.vivivi\logs\update.log` (`~/.vivivi/logs/update.log` on Unix) recording update checks, cache/304 hits, downloads, SHA-256 verification, swaps, restarts, and `.old` cleanups.

### Fixed
- **Auto-Update TLS Verification Behind Corporate Proxies / SSL Inspection**:
  - Enabled `ureq` features `platform-verifier` (OS native trust store) and `win-system-proxy` in `moult-update`, resolving `invalid peer certificate: UnknownIssuer` errors.
- **`:mdp` / `:help` / `:preview` Bottom-Scroll Truncation & Larger Default Window Height**:
  - Synchronized scroll limits against measured `ScrollArea` content height (`help_max_scroll`), constrained `ScrollArea` to available height with bottom padding, centered modal default positions, and expanded default vertical height caps (`960px` for `:help`/`:mdp`, `880px` for `:preview`).

---

## [1.4.0] - 2026-12-14

### Added
- **GUI Left Sidebar "Files" Right-Click Context Menu**:
  - Added file-row context menu actions: "📑 Open in New Tab", "📄 Open", and "➕ Git Stage (`git add`)" when inside a Git repository.
- **Production-Ready Auto-Update (`moult-update`) Hardening**:
  - **Security & Reliability**: Enforced mandatory SHA-256 verification by default (fail-closed), guaranteed `UpdateStatus::Failed` transitions on download failures, added install-dir write permission checks (`MoultError::PermissionDenied`), retryable `.old` cleanup, `%TEMP%\moult_staging` cleanup, and dynamic platform asset filtering.
  - **Unsaved Protection & Session Preservation**: Guarded `:restart` and GUI `[Restart]` with `E37` when any tab (including Hex mode) has unsaved edits (`:restart!` overrides), and forwarded all currently open tab file paths across restarts.
  - **Networking & UX**: Added `ETag` / `If-None-Match` (`304 Not Modified`) caching, transient retries, download cancellation (`:updatecancel` / GUI `✕`), version skipping (`:updateskip`), browser release-page launch (`:updateweb`), check interval & prerelease settings (`config.toml` & Settings UI), manual check/error feedback, and local mock HTTP server E2E tests.
- **Zed-Style Git Integration (Phases 1–3)**:
  - **Phase 1 (Visual Foundation)**: Implemented zero-dependency async `git` CLI engine (`vivivi_modes::git` / `vivivi_app::tui::app::git`), color-coded sidebar Files tree & tab bar with badges (`M`/`U`/`A`/`R`/`!`), GUI/TUI left gutter diff bars (green/blue/red), and status bar branch + diff summary (`🔀 branch (+A -D)`).
  - **Phase 2 (Hunk Navigation & Preview)**: Added `]c` / `[c` (`:gitnext` / `:gitprev`) hunk jumping and red/green highlighted Hunk Diff popups via gutter click or `:gitdiff` / `:hunk` (GUI & TUI).
  - **Phase 3 (Lightweight Git Actions)**: Added undoable per-hunk revert to `HEAD` (`:gitrevert` / `:hunkrevert`) and file staging/unstaging (`:gitadd` / `:gitstage` / `:gitunstage` / `:gitstatus`).

---

## [1.3.1] - 2026-12-10

### Fixed
- **Initial File Tree Directory on "Open with" Launch**:
  - Fixed an issue where opening a file directly via Windows Explorer's "Open with" menu initialized the sidebar file tree in the process working directory (e.g., `Windows\system32`) instead of the opened file's parent directory (added `ViviviGuiApp::resolve_initial_dir` and integration tests).

---

## [1.3.0] - 2026-12-10

### Added
- **Windows Explorer Integration (`shell_integration.rs`) & Settings UI Toggles**:
  - Added UAC-free (per-user `HKCU` / `SendTo`) Windows Explorer integration toggles under the Settings dialog's "1. General" tab.
  - **File Context Menu & "Open with" (Hybrid)**: Registers/unregisters "Open with Vivivi" and Windows 11 "Open with" (`Applications\vivivi-gui.exe` + `OpenWithList`) for `SystemFileAssociations\text` and 34 core text/development extensions.
  - **Folder Context Menu & CLI Folder Launch**: Supports opening folders from Explorer context menus directly as the sidebar workspace directory.
  - **"Send to" (SendTo) Menu**: Creates/removes `%APPDATA%\Microsoft\Windows\SendTo\Vivivi.lnk` for batch multi-file opening across tabs.

### Changed
- **Documentation & Bilingual Sync**:
  - Added a top-level Specification Lineage Summary table and per-subsection lineage labels across all 75 sub-specifications in `docs/{ja,en}/SPECIFICATION.md`, unifying `ViVi3` / `ViVi4` naming.
  - Standardized note prefix formatting (`※ `) in the GUI Settings dialog.

---

## [1.2.0] - 2026-12-10

### Added
- **Extension-Aware Emoji Icons in GUI File Tree & Tab Bar**:
  - Leveraging `egui 0.38`'s `system_fonts` fallback, displays file-name and extension-specific emoji icons (e.g., `Cargo.toml`, `README`, `.rs`, `.py`, `.ts`, `.md`, `.json`, `.csv`) across the sidebar file tree and top tab bar.

### Changed
- **Full Workspace Dependency Modernization**:
  - Migrated `eframe` / `egui` from `0.31` to `0.38` (explicit `glow` backend, new `App::ui`, `Panel`, `MenuBar`, `IMEOutput`, and `DroppedFileHandle` APIs).
  - Updated `ratatui` (`0.30`), `crossterm` (`0.29`), `tree-sitter` (`0.27`), `toml` (`1.2`), `rfd` (`0.18`), `criterion` (`0.8`), `ureq` (`3.6` with explicit global timeouts), `zip` (`9.9`), and `sha2` (`0.11`).

### Fixed
- **TUI Outline Border Misalignment on Variation-Selector Emoji**:
  - Sanitized `U+FE0F` / `U+FE0E` variation selectors in TUI outline titles to prevent 1-cell border misalignment caused by width discrepancies between `unicode-width` and terminal emulators.
- **GUI Settings Category Icon Alignment**:
  - Unified the "2. Appearance" icon from monochrome `☼` to color emoji `🎨` so all category labels align vertically.
- **Code & Doc Hygiene**:
  - Fixed `cargo doc` broken intra-doc link warnings (`PrintOptions`) and cleaned up redundant `#[allow(unused_variables)]` attributes in GUI integration tests.

---

## [1.1.2] - 2026-12-08

### Fixed
- **Comprehensive End-to-End Audit Fixes (`MANUAL_TEST_GUIDE.md`) & E2E Regression Suite**:
  - **Crash, Data-Loss & Input-Lock Fixes**:
    - Fixed a divide-by-zero panic in GUI `:set wrap` + IME preedit caused by swapped arguments in `count_line_visual_rows_with_preedit`, and fixed 0/1-based fold line index mismatch.
    - Fixed unnamed buffer `:wq` silently quitting without saving (now blocks with `E32`).
    - Fixed false `E37` on `:qa` after saving in multi-tab workflows via `sync_active_tab_state()`.
    - Enabled entering command line via `:` from Hex mode (`:text` / `:w` / `:q`), preserved `is_modified` and undo history when returning to text mode, and enforced Read-Only guards.
    - Fixed invisible-modal input lock on empty LSP hover responses and prevented Vi command execution on Normal-mode `Ctrl+V` paste under the `windows` keymap preset.
  - **Vi Engine, Editing, Clipboard & Ex Command Fixes**:
    - Prevented Visual-mode command hijacking while the parser is waiting for arguments (`r<ch>`, `vi<`, named registers, `f`/`t`).
    - Fixed line-wise `yy`/`p`/`P` joining without newline at EOF, last-line `dd` leaving an empty line, `x` deleting newlines on empty lines, and dot-repeat `current_insert_cmd` state leak.
    - Fixed `get_clipboard_text()` missing OS `.fetch()` and normalized Windows CRLF on clipboard/shell command input.
    - Restored `Alt+Up/Down` drawing in Keisen mode, fixed multi-cell `:align` border corruption, guarded `Shift+Arrow` in CommandLine mode, fixed `:trim?`/`:2,4trim zenkaku`/`:r!cmd` parsing, `:config` forcing Keisen mode ON, `:recover` dirty flag, TUI ruler 1-col offset, `invisibles.tab` sync, and missing Read-Only guards (`:sort`/`:trim`/`:r!`/`:%!`/`F6` paste).
  - **GUI UX & Formatting**:
    - Fixed window size growth across restarts (`inner_rect` persistence), unsaved-buffer protection on sidebar/graph open, Outline click focus release, `:filer` delete-confirmation `Esc` handling, same-frame IME `Preedit("")`+`Esc` guard, 1-frame state sync lag, Markdown help wheel sync, and `F7` delete index clamping.
    - Unified workspace formatting via `cargo fmt --all` and added 7 E2E regression tests (`gui_manual_audit_e2e.rs`).

---

## [1.1.1] - 2026-12-08

### Fixed
- **GUI `View -> Color Theme` Submenu Positioning & Selection (`vivivi-gui`)**:
  - Rendered `Color Theme ▶` as a custom right-aligned submenu and included its bounds in outside-click detection so selecting a theme reliably applies it.
- **Visual-Block Bulk Insert (`Ctrl-V` / `Ctrl-Q` + `I` / `A`) Multi-Line Application (`vivivi-vi`)**:
  - Fixed a bug where `<Esc>` transitioned `self.mode` to `ViMode::Normal` in `feed_char` before `execute`, causing `finish_block_insert` to be skipped and only editing the first line.
- **2-Pane Filer (`:filer`) Delete Confirmation Dialog (`vivivi-app`, `vivivi-gui`)**:
  - Added a confirmation dialog (`y`/`Enter` to confirm, `n`/`Esc` to cancel, plus GUI confirmation window) when pressing `d` / `Delete` / `x` instead of deleting immediately.
- **`:cnext` / `:cprev` Jump Preview Closing & Scroll Sync (`vivivi-app`)**:
  - Automatically closed the Grep preview modal and synced viewport scroll and active window state to the jumped match line.

---

## [1.1.0] - 2026-12-08

### Added
- **GUI Menu Bar `Alt`-Key Navigation & Native Open File/Folder Dialogs (`vivivi-gui`)**:
  - Implemented Windows-style `Alt` tap menu bar focus, access keys (`Alt+F/E/V/W/T/H`), and keyboard navigation with arrow keys (or `h/j/k/l`), `Enter`, and `Esc`.
  - Integrated `rfd` for OS-native `File -> Open File... (:e)` and `File -> Open Folder...` dialogs.
- **OnePointTips Operational Hints Dialog (`vivivi-app`, `vivivi-gui`)**:
  - Added 20 built-in tips (`tips.rs`), `:tips` / `:onepoint` Ex commands, `Help -> OnePointTips...` menu item, and startup display persistence (`appearance.gui.show_tips_on_startup`).
- **Full-Featured Print Preview, Japanese PDF Export & OS Print Dialog (`vivivi-app`, `vivivi-gui`)**:
  - Added `print_engine.rs` supporting paper size (`A4`/`B5`/`Letter`), orientation (Portrait/Landscape), margin presets, headers/footers, line numbers, and color syntax-highlighted print HTML.
  - Added headless Edge/Chrome Japanese font-embedded PDF export (with built-in PDF fallback), OS native print dialog launcher, and `File -> Print Preview...`.
- **`memmap2` Fast Read-Only Viewer Mode for 100MB–1GB+ Files — Lv.2.5 (`vivivi-core`, `vivivi-app`)**:
  - Added `MappedFileBuffer` (`mmap_buffer.rs`) to automatically open files ≥ 100 MB without full memory loading, using OS memory-mapped files, newline byte-offset indexing, and on-demand line decoding (`[LargeFile/mmap]`, Read-Only).

### Fixed
- **GUI Menu Cursor, Width & Outside-Click Deadlock Fixes (`vivivi-gui`)**:
  - Unified mouse cursor to arrow (`Default`) while dropdown/context menus are open over the editor canvas.
  - Fixed menu popup width via `ui.set_width` and resolved a nested `egui::Context` `RwLock` deadlock when clicking outside an open dropdown.
- **64KB-Boundary UTF-8 Detection Fix (`vivivi-core`)**:
  - Fixed `detect_encoding()` misclassifying valid >64KB UTF-8 files as Shift_JIS when the 64KB sampling boundary splits a multi-byte character (`Utf8Error::error_len().is_none()`).

---

## [1.0.3] - 2026-12-04

### Changed / Refactored
- **Modular Refactoring & Maintainability Improvements (`vivivi-gui`, `vivivi-app`, `vivivi-modes`)**:
  - Split GUI modal rendering (`modals.rs`) into 4 focused submodules (`modals/{mod.rs, help_preview.rs, history_filer.rs, lsp_cmd.rs}`).
  - Refactored GUI editor pane rendering (`canvas/editor_pane.rs`) with parameter/state structs (`PaneRenderParams`, `PaneGeometry`, `PaneRenderState`, `LineScratchBuffers`, `LineCellRenderContext`) and focused helpers, eliminating all `#[allow(clippy::too_many_arguments)]` across `canvas/` (`csv_grid.rs`, `cursor.rs`, `minimap.rs`) and the entire workspace.
  - Split GUI public API integration tests (`gui_api.rs`) into 3 focused test suites (`gui_api.rs`, `gui_settings_and_sidebar.rs`, `gui_modals_and_parity.rs`), retaining all 39 tests.
  - Split TUI tool Ex command handlers (`ex/tools.rs`) into 4 submodules (`tools/{mod.rs, lsp_and_ast.rs, diff_and_grep.rs, views_and_meta.rs}`).
  - Split the Tree-sitter engine (`treesitter.rs`) into `treesitter/{mod.rs, highlight.rs}` with full public API compatibility.
- **Safety, RustDoc Completeness & Line-Ending Policy (`vivivi-app`, `vivivi-gui`, `vivivi-modes`)**:
  - Eliminated `.unwrap()` / `.expect()` on static regex compilation in `renumber.rs` and `todo.rs` using `LazyLock<Option<Regex>>`.
  - Fixed all 3 `cargo doc` unresolved-link warnings and added missing `///` public RustDocs (`theme.rs`, `keisen/mod.rs`, `window_state.rs`) and `//!` module headers across 11 files (reaching 100.0% public item doc coverage).
  - Added `.gitattributes` to enforce LF line endings (with CRLF reserved for `*.bat`, `*.cmd`, and `*.ps1`).

---

## [1.0.2] - 2026-12-04

### Added / Fixed
- **Print Preview Key Handling & Configurable Column Width (`vivivi-app`, `vivivi-gui`)**:
  - Fixed GUI print preview modal so `p`/`P` (PDF export), `j`/`k`/`d`/`u`/`g`/`G` scrolling, and bidirectional `ScrollArea` synchronization work consistently.
  - Added configurable preview width (40–240 columns) via `:preview [width]` / `:print [width]`, `-`/`+` keys, and GUI toolbar controls (`-10`/`+10`/numeric input/presets), with horizontal scrolling and matching PDF export pagination.
- **GUI/TUI Parity, Modal Isolation, Input & Rendering Fixes (`vivivi-app`, `vivivi-gui`, `vivivi-modes`)**:
  - Fixed per-frame `surrender_focus` blocking input in `:cmd` (`show_cmd_exec_dialog`) and preview width inputs.
  - Removed duplicate key handling and fixed double Y-offset calculation in GUI Hex Editor, adding dual Hex/ASCII cursor frames and auto-scrolling.
  - Completed GUI 2-Pane Filer key forwarding, click/double-click actions, `[✓]` selection marks, scroll-to-cursor, clipboard paste actions, E37 unsaved protection in Recent modal, and `F1`/`F6`/`F7` toggle closing.
  - Isolated `:graph`, LSP hover, and `:lsp diag` modals against input bleed-through, and synced GUI sidebar state with `show_outline`/`outline_focus`.
  - Synced `:set` runtime changes before opening Preferences, restored `egui` theme visuals on `Esc`/`Ctrl+,` cancel, prioritized Insert-mode `Ctrl+,` for Zen-Coding, enforced Read-Only guards and `Ctrl+X` deduplication, blocked unhandled `Ctrl`/`Alt` character insertion, and wired `expand_tab`, `match_paren`, `appearance.ruler`, `invisibles.tab`, and `keymap.preset` UI.
  - Fixed folded-line click/cursor offsets, GUI command-line/Migemo cursor and IME candidate positioning, `:set list` tab-expansion column mapping, GUI CSV cell click/selection and `:set nonu` ruler overlap, TUI `:set wrap` continuation indentation, status bar parity (TUI `[REC]` and GUI Hex/LSP/language/progress details), and large-file minimap skipping.

---

## [1.0.1] - 2026-12-03

### Fixed / Added
- **Range Selection Fix & Ex Line-Range Prefix Support for Text Commands (`vivivi-app`)**:
  - Fixed a bug where entering Command-Line mode (`:`) from Visual selection (`v` / `V` / `Ctrl-v` / `Ctrl-q` / GUI mouse drag) lost the selection state and fell back to the entire buffer (`App::last_visual_mode` tracking and `get_target_line_range()` fix).
  - Implemented `convert_text_in_range()` for character conversions (`:zenkaku`, `:hankaku`, `:hiragana`, `:katakana`, `:hankata`, `:zenkata`, `:toupper`, `:tolower`), supporting character-wise (`v`), block-wise (`Ctrl-v`/`Ctrl-q`), and line-wise (`V`) visual selections.
  - Added unified Vim-style Ex line-range prefix parsing (`:2,5zenkaku`, `:10,20insbeg // `, `:.,$insend ;`, `:'<,'>zenkaku`, `:%zenkaku`, `:2,5align =`, `:2,5renumber`, etc.).
  - Fixed trailing whitespace stripping in `:insbeg` / `:insend` (e.g., `:insbeg // `, `:insbeg - ` now preserves trailing spaces).
  - Added Read-Only mode protection guards to text conversion, `:insbeg`/`:insend`/`:begend`, `:align`, and `:renumber`.

---

## [1.0.0] - 2026-12-03

### 🎉 Official Stable Release (v1.0.0)
- **Graduation from Beta to Official Stable Release (`v1.0.0`)**:
  - Marks general availability with full integration of OpenViVi / ViVi 3 & 4 core capabilities (GapBuffer, persistent Undo, Keisen protected box-drawing, GUI table-grid CSV/TSV, Migemo Japanese search, BOX calculation, Hex binary editor, 2-pane filer, `vivicrsh.out` aggregate crash dump, Read-Only mode, top column ruler) and modern extensions (18-language Tree-sitter AST, LSP client, Lv.2 LargeFile mode, TUI/GUI Markdown preview, and `moult-update` self-update).
- **GitHub Actions Automated Release Pipeline (`.github/workflows/release.yml`)**:
  - Triggered on `v*` tag pushes (or manual `workflow_dispatch`), runs `cargo fmt --check`, `cargo clippy -- -D warnings`, and full workspace tests, builds release binaries (`vivivi.exe` & `vivivi-gui.exe`), packages `vivivi-<ver>-windows-x86_64.zip` with offline help and `.sha256` checksum, and publishes directly to GitHub Releases.
  - Seamlessly integrates with `moult-update` (`:checkupdate` / `:update` / `:restart`) for in-app self-updates.

---

## [0.9.28-beta] - 2026-12-03

### Added / Changed / Fixed
- **Top Column Ruler Across TUI & GUI (`vivivi-app`, `vivivi-gui`)**:
  - Added a horizontal-scroll-synchronized `----+----1----+----2...` column ruler at the top of normal and CSV editor panes in both TUI and GUI, highlighting the active cursor display column and showing the 1-based column number in the left gutter.
  - Added `appearance.ruler` (default `true`) in `config.toml`, `:set ruler` / `:set noruler` (`:se ru` / `:se noru` / `:se ru!` / `:se ru?`), and GUI `View -> Column Ruler`.
- **Read-Only Mode (`-R` / `:view` / `:set ro`) (`vivivi-app`, `vivivi-gui`)**:
  - Added CLI `-R` / `--readonly` flag, `:view [file]` / `:set ro` / `:set noro` commands, and automatic detection of OS read-only file permissions.
  - Added high-visibility `🔒 READ-ONLY` top banners (with a one-click `🔓 編集を許可` unlock button in GUI), `🔒 [RO]` status bar badges, and `🔒` tab title prefixes.
  - Guarded insertions, deletions, pastes, Undo/Redo, and standard `:w` while permitting navigation, search, and yanking (override via `:w!` / `:wq!`).
- **Quick Markdown Preview for Open Buffers (`:mdpreview` / `:mdp`) (`vivivi-app`, `vivivi-gui`)**:
  - Reused the shared TUI/GUI help Markdown preview renderer to preview open Markdown buffers via `:mdpreview` / `:mdp` and GUI `View -> Markdown Preview`.
- **Bilingual Docs & Offline Help Sync (`docs/`, `doc/help/`)**:
  - Synchronized `USER_GUIDE.md`, `SETTINGS_DESIGN.md`, `TODO.md`, and `doc/help/basic.md`.

---

## [0.9.27-beta] - 2026-12-03

### Added / Changed / Fixed
- **Lv.2 LargeFile Lightweight Mode (`vivivi-app`, `vivivi-modes`, `vivivi-gui`)**:
  - Automatically engages above 5 MB or 50,000 lines and displays a `[LargeFile]` badge in TUI and GUI status bars (manual toggle via `:largemode` / `:large`).
  - Automatically throttles MiniMap scanning/rendering, Tree-sitter full parsing, LSP full sync, ChangeTracker gutter tracking, full-file outline parsing, and full-buffer crash dump snapshots, falling back to lightweight visible-line highlighting.
  - Switches CSV/TSV width calculation to initial 1,000-line sampling plus incremental updates for edited/visible lines (`update_widths_for_lines`).
- **Aggregate Crash Dump (`vivicrsh.out` format) (`vivivi-app`, `vivivi-gui`)**:
  - Automatically dumps all open unsaved tabs into `%USERPROFILE%\.vivivi\logs\vivicrsh.out` using ViVi 4-compatible `■ <path or [無名]>` headers and tab-indented lines on crash (with manual `:crashdump` command and `parse_crash_dump` parser).
- **Help Viewer Markdown Preview & Raw Toggle (`vivivi-app`, `vivivi-gui`)**:
  - Added a dependency-free shared Markdown parser (`markdown.rs`) powering formatted preview in both TUI (styled headings, Unicode bordered tables, code frames) and GUI (headings, striped tables, code blocks, toolbar toggle), switchable with raw Markdown via the `m` key.
- **Visual Block (`Ctrl+V` / `Ctrl+Q`) & TUI Startup Cursor / Bracketed Paste Fixes (`vivivi-gui`, `vivivi-app`)**:
  - Fixed GUI `Ctrl+V` double-toggle bug when `Event::Paste` and `Event::Key(Ctrl+V)` arrive in the same frame.
  - Added Vim-compatible `Ctrl+Q` alias for `VisualBlock`, enabled `EnableBracketedPaste` in TUI to prevent unintended command execution on terminal paste, and deferred initial `SetCursorStyle` sync until after the first draw to fix startup I-beam cursor behavior.
- **Skill Localization & Bilingual Docs Sync (`.agents/skills/`, `docs/`, `doc/help/`)**:
  - Localized workspace skill descriptions to Japanese and synchronized `ARCHITECTURE.md`, `SPECIFICATION.md`, `USER_GUIDE.md`, `TODO.md`, and `doc/help/`.

---

## [0.9.26-beta] - 2026-12-01

### Added / Changed / Fixed
- **ViVi 4-Style Inline CSV/TSV Table Grid View in GUI (`vivivi-gui`, `vivivi-modes`, `vivivi-app`)**:
  - Added grid column layout helpers (`column_layouts`, `grid_cells_for_line`) and numeric cell detection (`is_numeric_cell`) to `vivivi-modes::csv`.
  - Added `csv_grid.rs` to the GUI editor canvas to render a top column ruler, alternating zebra row backgrounds (theme-aware light/dark palettes), horizontal and vertical cell grid lines (hiding raw commas), and right-aligned numeric / left-aligned text cells on inactive rows while keeping raw-text editing on the active cursor line.
  - Fixed delimiter selection and automatic column-width recalculation on file open, `:csv` / `:tsv` toggle, and buffer edits (`refresh_csv_widths` / `sync_csv_widths_if_dirty`).

---

## [0.9.25-beta] - 2026-11-27

### Added / Changed / Fixed
- **Enhanced GUI Mouse Selection, Copy/Cut Handling, and Context Menu (`vivivi-gui`)**:
  - Handled `egui::Event::Copy` / `Event::Cut` for OS clipboard copy/cut via `Ctrl+C` / `Ctrl+X`, and prevented accidental app termination when pressing `Ctrl+C` without selection.
  - Added right-click context menu (Copy / Cut / Paste / Select All), double-click word selection, triple-click line selection, and auto-scrolling while dragging past top/bottom window edges.
  - Combined modal text lines (Help, Preview, LSP Hover) into single selectable `Label` blocks for multi-line drag selection and copying.
- **Flat Search Highlight Rendering (`vivivi-gui`)**:
  - Removed per-character corner rounding (`2.0` -> `0.0`) on search match highlights in the GUI editor canvas.

---

## [0.9.24-beta] - 2026-11-26

### Added / Changed / Fixed
- **TUI Synchronized Output & Idle Redraw Skipping (`vivivi-app`)**:
  - Added `BeginSynchronizedUpdate` / `EndSynchronizedUpdate` (DEC mode 2026) around `terminal.draw` (including panic cleanup and shutdown restore) to eliminate upper-screen flicker while scrolling.
  - Added `needs_redraw` tracking to skip redundant idle redraws every 50ms and batch up to 8 consecutive queued key events per frame.
- **GUI Mouse Drag & Shift+Click Text Selection (`vivivi-gui`)**:
  - Implemented left-button drag selection (`ViMode::Visual` tracking), single-click selection clear, and `Shift+Click` range extension on the editor canvas, along with integration test `test_gui_mouse_drag_and_shift_click_selection`.
- **Bilingual Documentation Sync (`docs/`, `README*.md`)**:
  - Synchronized `USER_GUIDE.md`, `README.md`, `README_JA.md`, and `CHANGELOG.md` with the latest behavior and version.

---

## [0.9.23-beta] - 2026-11-26

### Added / Changed / Fixed
- **Tree-sitter AST Highlighting Expansion (18 Languages) & Incremental Diff Parsing (`vivivi-modes`, `vivivi-app`)**:
  - Expanded Tree-sitter grammar support from Rust-only to **18 languages** (Rust, C/C++, Python, JS/TS, JSON, Markdown, SQL, PL/SQL, Java, HTML, Bash, Go, Ruby, TOML, PowerShell, YAML, XML, and Windows Batch).
  - Implemented `TreeSitterEngine::parse_incremental()` to automatically compute byte/point diffs against the previous buffer snapshot, invoke `edit()`, and re-parse incrementally in `sync_treesitter_if_dirty()` / `update_treesitter()`.
- **Hosts & Cron File Syntax Highlighting (`vivivi-modes`, `vivivi-app`)**:
  - Added `SyntaxLang::Hosts` (`hosts`, `*.hosts`) and `SyntaxLang::Cron` (`crontab`, `crontab.*`, `*.cron`, `*.crontab`, `/etc/cron.d/*`) with dedicated tokenizers, status bar badges, and `:set ft=hosts` / `:set ft=cron` support (20 languages total).
- **Full LSP Client Integration (`vivivi-modes`, `vivivi-app`, `vivivi-gui`)**:
  - Wired automatic `textDocument/didChange` synchronization (`sync_lsp_if_dirty`), `:lsp comp` (TUI) and `Tools -> LSP Completion` (GUI) preview listings, cross-file `textDocument/definition` jumps via `file_uri_to_path`, and expanded `languageId` / auto-start server mappings (`jdtls`, `solargraph`, `bash-language-server`, `vscode-*-language-server`, `yaml-language-server`, `taplo`, etc.).
- **Multi-Language Outline Parsing & `:set ft=` Aliases (`vivivi-modes`, `vivivi-app`)**:
  - Added dedicated outline parsers for `Go`, `Ruby`, `SQL/PL/SQL`, `PowerShell`, `Bash`, `TOML`, `YAML`, and `HTML`.
  - Added missing `:set ft=` aliases (`java`, `plsql`, etc.) and wired immediate `reinit_treesitter()` on filetype switch.
- **Bilingual Documentation Sync (`docs/`)**:
  - Updated `TODO.md`, `USER_GUIDE.md`, `SPECIFICATION.md`, and `ARCHITECTURE.md` and resolved outdated/inconsistent entries.

---

## [0.9.22-beta] - 2026-11-20

### Added / Changed / Fixed
- **Full Project Inspection, Hardening, Settings Parity & Documentation Sync (`vivivi-vi`, `vivivi-modes`, `moult-update`, `vivivi-app`, `vivivi-gui`, `docs/`, `doc/help/`)**:
  - **Panic & Overflow Elimination**: Applied saturating arithmetic (`saturating_mul` / `saturating_add`) to `CommandParser` numeric count buffering and `renumber_lines` step accumulation; replaced `LspClient::spawn` stdio `.expect()` with `io::Result` propagation, refactored `FilerPane::refresh` parent lookup to `if let Some(parent)`, and hardened `Mutex::lock()` calls against thread poisoning via `unwrap_or_else(|e| e.into_inner())`.
  - **CLI Flag Support & GUI/TUI Settings Parity**: Added `--version` (`-V`, `-v`) and `--help` (`-h`) CLI flag handling to `vivivi` and `vivivi-gui`; synchronized `active_theme` inside `App::apply_config`, synced `ignorecase` / `smartcase` runtime flags in TUI settings modal, added `trim_on_save` checkbox to GUI & TUI settings dialogs, and corrected the Zen-Coding shortcut label.
  - **Bilingual Documentation & Offline Help Sync**: Synchronized `SPECIFICATION.md`, `USER_GUIDE.md`, `TODO.md`, `TEST_REPORT.md`, and `doc/help/{clipboard,vivi_cmd}.md` with the 6-category config schema, `920x640` dialog dimensions, section numbering, and vertical table alignment.
- **GUI Minimap, Split Scroll & Sidebar Scroll Isolation (`vivivi-gui`)**:
  - Fixed Minimap last-line rendering, height-proportional viewport sync, and click/drag scroll accuracy.
  - Improved split window rendering and per-pane independent mouse wheel scrolling (`last_editor_rect` / hover routing).
  - Isolated left sidebar (Files / Outline) wheel events inside its own `ScrollArea` so scrolling no longer bleeds into the editor canvas.
- **`:version` / `:ver` Command & GUI Cursor Shape / Corner Radius Customization (`vivivi-app`, `vivivi-gui`)**:
  - Added `:version` / `:ver` Ex command displaying crate version and runtime configuration info.
  - Added `CursorShape` (`auto` / `block` / `beam` / `underline`) and `cursor_corner_radius` (default `0.0px` square corners), exposed via Preferences UI and `:set cursor_shape=` / `:set cursor_radius=`.
- **Large Module Split Refactoring (`vivivi-gui`, `vivivi-app`)**:
  - Decomposed 6 large files into cohesive submodules: `canvas/`, `panels/`, `settings_dialog/`, `ex/settings/`, `tui/event/{modals.rs, hex.rs}`, and `tui/app/` helpers.
- **Documentation & RustDoc Synchronization (`docs/`, `README*.md`, `doc/help/`, `crates/`)**:
  - Synchronized `docs/{ja,en}/`, `doc/help/`, `README.md` / `README_JA.md`, and RustDoc comments with the modularized codebase and measured test results.

---

## [0.9.21-beta] - 2026-11-13

### Added / Improved
- **Zed-Style Hierarchical Sidebar Tree & Single-Click Actions (`vivivi-gui`)**:
  - Extended `AsyncFileTree` with per-directory expand/collapse state and asynchronous child scanning, rendering hierarchical trees with vertical indent guides.
  - Unified Files and Outline sidebars with full-width row hit-testing, hover row highlight, row-wide `PointingHand` cursor, and single-click open/jump.
- **GUI Preferences Dialog Layout & No-Wrap Polish (`vivivi-gui`)**:
  - Expanded dialog dimensions (`920x640`) and left category pane (`236px`), enforced single-line rendering (`TextWrapMode::Extend`) on categories, setting labels, and keymap key columns, and aligned Appearance group frame widths.
- **GUI / TUI Parity Fixes & Stability (`vivivi-app`, `vivivi-gui`, `vivivi-modes`, `vivivi-vi`)**:
  - Added shared panic log auto-persistence hook (`%USERPROFILE%\.vivivi\logs\`) across GUI and TUI.
  - Added GUI `:cmd` / `:cmdexec` modal, GUI soft word-wrap rendering (`:set wrap`), `:outline` / `F8` sidebar synchronization, and 2x wider help viewer.
  - Fixed Tree-sitter AST highlight offset drift and non-leaf comment/literal coverage, `:s` replacement count reporting, and implemented `:sort`.
- **Workspace Maintenance & Verification Tuning**:
  - Updated compatible crate dependencies and configured `-j 4` default parallelism in `rust-verification`.

---

## [0.9.20-beta] - 2026-11-12

### Fixed
- **LCS Diff Gutter Tracking & GUI Warning Cleanup (`vivivi-modes`, `vivivi-app`, `vivivi-gui`)**:
  - Replaced index-based `ChangeTracker` with cached LCS diff slices (`diff_slices`) so inserting/deleting lines no longer marks subsequent shifted lines as modified; resolved `Stroke::new` build warnings.

---

## [0.9.19-beta] - 2026-11-11

### Added / Fixed
- **GUI Menu Refresh, SmartCase Search Sync & Modal/Render Fixes (`vivivi-gui`, `vivivi-vi`)**:
  - Aligned menu shortcuts, wired SmartCase/IgnoreCase with `:set`, prevented help modal scroll bleed-through, and fixed per-frame theme/hover/minimap sync bugs.

---

## [0.9.18-beta] - 2026-11-11

### Added / Improved
- **Command-Line (`:`) and Search (`/` / `?`) History Navigation (`vivivi-vi`, `vivivi-app`, `vivivi-gui`)**:
  - Implemented independent history buffers (`ex_history` and `search_history`, up to 100 deduplicated entries each) in `CommandParser`.
  - Added `Up` / `Down` arrow key (and `Ctrl+P` / `Ctrl+N`) navigation to recall previously entered Ex commands and search patterns.
  - Added Vim-style prefix-filtered history recall (e.g., typing `:set` then pressing `Up` cycles matching `:set ...` commands) and automatic restoration of the in-progress draft when navigating back to the bottom.
  - Added automatic `egui` widget focus surrender in `vivivi-gui` when dialogs are closed so arrow keys are never intercepted by widget focus cycling.

---

## [0.9.17-beta] - 2026-11-11

### Added / Improved
- **Full GUI (`vivivi-gui`) Parity for Phase 5 / 6 Features**:
  - Connected `poll_lsp()` inside `ViviviGuiApp::update()` for real-time asynchronous LSP notifications and responses in the desktop GUI.
  - Integrated Tree-sitter AST multi-layer syntax highlighting into the GUI editor canvas (`canvas.rs`).
  - Added a dedicated `Tools` menu (Hex Mode, LSP Start/Stop/Hover/Goto Definition/Diagnostics, Tree-sitter Smart Select Expand/Shrink/AST View, Line Trim) and `[HEX]` / `[LSP E:x W:y]` status bar badges.
  - Added floating `LSP Hover (K)` window and click-to-jump `LSP Diagnostics (:lsp diag)` window.
- **Zero RustDoc Warnings & Expanded Doc-Tests (`# Examples`)**:
  - Resolved all intra-doc link warnings in `vivivi-app`, achieving zero warnings on `cargo doc --workspace --no-deps`.
  - Added executable `# Examples` doc-tests across `vivivi-modes` (`hex`, `treesitter`, `lsp`) and `moult-update`.
- **Strict Test Separation & Expanded Integration Tests**:
  - Extracted public API tests of `moult-update` into `crates/moult-update/tests/update_api.rs`.
  - Added GUI integration tests for Hex Editor, LSP, and Tree-sitter in `crates/vivivi-gui/tests/gui_api.rs`.
- **Comprehensive Offline Help (`doc/help/*`) & Documentation Overhaul**:
  - Updated built-in `:help` topics (`index.md`, `tools.md`, `syntax.md`, `basic.md`) with all Phase 5 / 6 features.
  - Fixed escaped-pipe (`\|`) cell splitting in `scripts/align_table.py` and re-aligned all Markdown tables across the repository.
  - Updated `benches/README.md`, `ARCHITECTURE.md`, `TODO.md`, `TEST_REPORT.md`, and `FOOTPRINTS.md` for the 6-crate workspace and fixed broken relative links.

---

## [0.9.16-beta] - 2026-11-11

### Added / Improved
- **Executable Feature Examples (`examples/`, Phase 5)**:
  - `examples/gap_buffer_demo.rs`: Real-time visualization of `GapBuffer` physical memory layout and gap movement.
  - `examples/keisen_combine.rs`: Standalone Unicode box-drawing intersection and corner auto-joining tool.
  - `examples/inline_csv_align.rs`: Inline RFC 4180 CSV/TSV columnar alignment CLI tool.
  - `examples/dabbrev_runner.rs`: Dynamic word completion (`dabbrev`) verification runner.
- **Binary / Hex Editor Mode (`vivivi-modes::hex`, ViVi 3 / ViVi 4 Compatible)**:
  - Synchronized 3-column grid rendering address offsets, 16-byte hex dumps, and printable ASCII strings.
  - Integrated `:hex`, `:binary`, `:text` Ex commands, `Tab` pane switching, high/low nibble editing, direct ASCII replacement, Undo/Redo, and byte search across both TUI and GUI.
- **LSP (Language Server Protocol) Client Integration (`vivivi-modes::lsp`, Phase 6)**:
  - Implemented LSP v3.17 JSON-RPC 2.0 / `Content-Length` asynchronous stdio client.
  - Integrated external language servers (`rust-analyzer`, `clangd`, `pylsp`), real-time diagnostics (`:lsp diag`), hover popups (`K` / `:lsp hover`), and go-to-definition (`gd` / `:lsp def`) across TUI and GUI.
- **Tree-sitter AST Highlighting & Smart Selection (`vivivi-modes::treesitter`, Phase 5)**:
  - Integrated `tree-sitter` (0.24) and `tree-sitter-rust` (0.23) with incremental parsing (`edit` API).
  - Layered AST syntax highlighting in both TUI (`editor.rs`) and GUI (`canvas.rs`).
  - Added syntax node-based smart selection expand/shrink (`Alt+Up` / `Alt+Down`, `:smartselect [expand|shrink]`) and S-expression AST preview (`:ast`).

---

## [0.9.15-beta] - 2026-11-09

### Added / Improved
- **Official Application Icon Selection, Deployment & Native Embedding (`assets/icons/`)**:
  - **Visual Identity**: Established official "Neo-Triple V (Dynamic Asymmetric Neon)" icon with Tokyo Night colors (cyan `#7dcfff`, purple `#bb9af7`, orange `#ff9e64`).
  - **Multi-Resolution Assets**: Deployed 1024x1024 master `icon.png`, 8 standalone PNG resolutions (16–512px), multi-size Windows container `icon.ico` (16–256px), and zero-copy raw RGBA binary `icon_256.rgba`.
  - **Native Desktop GUI Branding (`crates/vivivi-gui`)**: Embedded raw RGBA via `include_bytes!` and applied via `egui::ViewportBuilder::with_icon` for titlebar and taskbar branding.
  - **Windows PE Executable Embedding (`crates/vivivi-gui/build.rs`, `winres`)**: Embedded `icon.ico` into Windows `.exe` PE resource tables for Explorer thumbnail and shortcut display.
- **Standalone Self-Update & Swap Engine `moult-update` (`crates/moult-update/`, Phase 5)**:
  - **Application-Agnostic Crate**: Designed as a standalone library completely free of `vivivi` domain dependencies, directly reusable across any custom Rust applications.
  - **Lightweight Networking & Caching**: Tokio-free synchronous `ureq` running inside background worker threads with 0ms UI impact; GitHub Releases API query with 24-hour rate-limit TTL caching and `semver` comparisons.
  - **Streaming Verification & Extraction**: Streaming SHA-256 integrity verification with Zip Slip path-traversal prevention.
  - **Windows In-Place Rename & Swap**: Bypasses Windows file locks via atomic rename to `.old` ➔ canonical placement ➔ subprocess spawning ➔ clean process termination.
  - **Complete Mock Suite**: Full in-memory/local filesystem mock generator (`MockReleaseBuilder`) and automated tests covering query, download, swap, and cleanup cycles.
- **Full GUI & TUI Integration with Synchronized Pair Binary Updates**:
  - **Startup Old Binary Cleanup (`cleanup_old_binaries`)**: Silently purges legacy `*.old` executables at application startup.
  - **Synchronized Pair Binary Upgrades**: Simultaneously swaps both `vivivi-gui.exe` and `vivivi.exe` from the unified zip bundle to eliminate frontend version drift.
  - **TUI Frontend (`vivivi-app`)**: Background launch query, non-intrusive statusline notification badges (`[⬆ v... Available]`, `[🔄 ...%]`, `[✨ ... Ready]`), and `:checkupdate`, `:update`, `:restart` Ex commands.
  - **GUI Frontend (`vivivi-gui`)**: Interactive statusline pills, menu bar Help actions, and Settings dialog General tab update center.

---

## [0.9.14-beta] - 2026-11-06

### Added / Improved
- **Sidebar File Explorer Async Cloud Resilience (`async_tree.rs`, ViVi 4 / Modern Extension)**:
  - **Worker Thread Async Directory Scanning**: Leveraged `std::thread::Builder` and `std::sync::mpsc` channels to ensure zero GUI thread blocking even during high-latency OneDrive / SMB network I/O.
  - **2.0s Timeout Monitoring & Resilient UI**: Automatically transitions to `Timeout` state upon delays, presenting spinners, warning badges, retry buttons, and parent directory navigation.
  - **Safe Windows Reparse Point / Cloud-on-Demand Detection**: Utilizes `symlink_metadata` to identify cloud placeholder files (☁ icon) without triggering forced downloads.
  - **Keybindings & Ex Commands**: Added `Ctrl+e` toggle shortcut and `:tree`, `:Explore` Ex commands.
- **Project Visualizer Force-Directed Graph (`visualize.rs`, ViVi 4 Parity)**:
  - **2D Force-Directed Simulation**: Implemented Coulomb repulsion, Hooke spring attraction, central gravity, and velocity damping (0.85).
  - **Visual Attribute Encoding**: Encodes logarithmic file size radius (14px–36px), modification freshness glow (cyan for <1h, gold for <24h, blue for <1w), and extension-based border colors.
  - **Power-Saving Hybrid Control**: Puts physics calculation to sleep upon kinetic energy convergence, maintaining 0% idle CPU usage.
  - **Interaction & One-Click Open**: Supports node dragging/pinning, canvas pan/zoom, and one-click file open to immediately transition back to editor mode.
  - **Command & Menu Integration**: Added `:visualize`, `:graph` Ex commands and "View" -> "Visualize (Project Graph)" menu option.

---

## [0.9.13-beta] - 2026-11-06

### Added / Improved
- **Benchmarking Suite Infrastructure (`benches/core_bench.rs`, `benches/modes_bench.rs`)**:
  - **Criterion.rs Statistical Profiling**: Introduced `criterion = "0.5"` to scientifically measure and verify extreme performance and data structure characteristics.
  - **Empirical GapBuffer O(1) Speedup Verification**: Benchmarking 1,000 continuous insertions at the center of a 100k-character document confirmed OpenViVi's `GapBuffer` (~362 µs) is **~8.3x faster** than standard `String` (~3.00 ms), outputting HTML & SVG statistical reports to `target/criterion/`.
  - **Comprehensive Scenario Suite**: Added benchmarks for `UndoMgr` 1,000 operations, encoding detection, 1,000-line CSV column auto-alignment, Migemo Japanese romaji search, Unicode box-drawing cross-join, and whitespace trimming.
- **Trailing Whitespace Trimming (`:trim`, ViVi 4 Parity)**:
  - **Dedicated Trimming Module (`trim.rs`)**: Zero-copy stripping of half-width spaces (`' '`), tabs (`'\t'`), and full-width spaces (`'\u{3000}'`).
  - **Versatile Ex Commands**: Implemented `:trim`, `:%trim`, `:'<,'>trim`, `:[range]trim`, with character target flags (`half`, `zenkaku`).
  - **Trim On Save Integration**: Added `config.editing.trim_on_save` setting and `:set trim` / `:set notrim` commands to automatically clean trailing whitespace upon `:w` serialization.
  - **Atomic Transactional Undo**: All line edits are recorded in a single `UndoMgr` block, reversible immediately via a single `u` keystroke.
- **External Process Piping, Reading, Filtering & Execution Dialog (`cmdExecDlg`, ViVi 4 Parity)**:
  - **Read Command Output into Buffer (`:r !<cmd>`, `:read !<cmd>`)**: Spawns external processes and directly inserts stdout below the cursor line with full Undo support.
  - **Line Range Filter Replacement (`:[range]!<cmd>`, `:'<,'>!<cmd>`)**: Feeds designated lines to process stdin and atomically replaces the range with stdout.
  - **Interactive Execution Dialog (`cmdExecDlg` / `:cmdexec`, `:cmd`)**: Built a centered TUI floating modal with `Tab`-based mode switching ("1. Run only", "2. Insert into buffer", "3. Filter range") and live output preview.
- **Test Robustness & Memory Safety Objectives**:
  - **Prevent Windows Clipboard API Concurrency Crash**: Resolved `STATUS_HEAP_CORRUPTION: 0xc0000374` by introducing an in-memory `MockClipboard` automatically injected during test execution.
  - **Eliminate `Box::leak` Memory Leak**: Converted `zenkaku_space` to `Cow<'static, str>`, fully removing `Box::leak` from the codebase.
  - **Sandbox User Configuration in Automated Tests**: Isolated real `%USERPROFILE%\.vivivi` file I/O during tests.
  - **Ensure TUI Settings Modal Rollback on Cancel**: Guaranteed complete configuration rollback when dismissing TUI preferences with `Esc` or `q`.

---

## [0.9.12-beta] - 2026-11-02

### Added / Improved
- **GUI Preferences Dialog Ergonomics & Layout Overhaul (`settings_dialog.rs`, `input.rs`, `canvas.rs`)**:
  - **Compact & Vertical Proportions**: Optimized dialog dimensions to `580x620` (max width `660px`), eliminating screen overflow and replacing horizontal stretch with clean top-to-bottom layout.
  - **Modal Dimming & Complete Editor Input Blocking**: Added semi-transparent dark backdrop overlay and input blocker intercepting 100% of background keystrokes (`j`/`k` motions, etc.) and mouse clicks while dialog is open.
  - **Reliable Cancel Restoration**: Fixed Cancel button and top-right close "×" button to reliably restore pre-modal backup settings upon dismissal.
  - **Hover Pointer Hand Cursor**: Enabled `.on_hover_cursor(PointingHand)` across left sidebar categories and dialog action buttons; automatically suppresses editor canvas I-beam cursor during modal display.
  - **Streamlined Category Layout**: Replaced redundant search input with clean, direct list matching the 6 core setting categories.
- **TUI Settings Modal Strict Vertical Alignment (`settings.rs`)**:
  - **Left Pane Number (`1.`–`6.`), Icon, and Label Alignment**: Placed category numbers flush left, guaranteeing consistent 2nd-column alignment regardless of terminal font or environment.
  - **Single-Width Symbol Icons (`eaw=N`)**: Replaced full-width emoji with clean half-width glyphs (`2:☼` appearance/theme, `5:⚒` tools) to prevent column jitter across varied terminals.
  - **Right Pane Column Vertical Alignment**: Formatted labels to 30 columns and active values to 22 columns with updated padding logic, aligning values and descriptions strictly in vertical columns.
- **Documentation**:
  - Added `cargo install` (local source & direct GitHub) instructions to `README.md` and `README_JA.md`.

---

## [0.9.11-beta] - 2026-11-01

### Added / Improved
- **Phase 5 (Phase 1–3) Parity Features & Seamless UX Integration**:
  - **Coexistence of Windows-Style Editing and Modal Vi Commands (`windows_keys.rs`)**:
    - `Shift + Arrow keys (←/→/↑/↓)`: Begins visual selection anchoring at cursor and intuitively expands/shrinks selection across modes.
    - `Ctrl+C`: Copies (yanks) visual selection to system clipboard and safely returns to Normal mode.
    - `Ctrl+X`: Cuts visual selection to system clipboard.
    - `Ctrl+V`: Pastes clipboard content in Insert mode and Windows preset.
    - `Ctrl+A`: Selects entire buffer in Visual Line mode.
    - `Ctrl+Z` / `Ctrl+Y`: Undo and Redo across Insert and Normal modes.
    - `Ctrl+S`: Instant buffer write (`:w`).
  - **Selected Text Execution & External Process Piping (`process.rs`, `tools.rs`)**:
    - `App::execute_selected_text()` / `App::pipe_selected_text()`: Execute selected buffer text directly via OS shell (`cmd /C` or `sh -c`), or pipe text to external process via stdin and capture stdout.
    - Ex commands `:!` (execute command, feed selection as stdin when active) and `:w !<cmd>` (pipe buffer or visual selection to external command).
  - **Dynamic Theme Synchronization to Terminal TUI (`editor.rs`, `status.rs`, `tab_bar.rs`)**:
    - Coupled `active_theme` into `App` core; `:colorscheme` commands and preferences modal instantly synchronize syntax colors, statusline, tab bar, and visual selection in TUI.
  - **Flat Design, I-Beam Hover Cursor & Reactive Repaint (`canvas.rs`, `theme.rs`, `panels.rs`)**:
    - Editor canvas hover switches cursor to I-beam (`CursorIcon::Text`).
    - Unified button, tab, and dialog corner rounding to `2.0px` (`CornerRadius::same(2)`), enforcing modern flat styling with sub-1px borders.
    - Preserved 1.4x line-height padding with strictly reactive repainting on input/event (0% idle CPU).
  - **Dedicated Theme Documentation (`doc/help/theme.md`, `doc/help/index.md`)**:
    - Added comprehensive offline help covering 5 standard themes, TOML schema, `:colorscheme` syntax, and configuration integration.
  - **Offline Help System Overhaul (`doc/help/*.md`)**:
    - Updated `config.md` (6-category TOML schema, dialogs, `:preferences`, `:mkvivivirc`, `:source`, ephemeral mutation rule).
    - Updated `basic.md` (Windows-style keys, `Ctrl+,` preferences trigger).
    - Updated `tools.md` (external process execution and piping `:!`, `:w !`).
    - Updated `visual.md` (minimap and gravity-drop deletion animation).
    - Updated `index.md` (quick reference command tables with strict vertical alignment).
- **TUI Settings Modal (Ratatui Floating Modal & Vi Navigation) (`settings.rs`, `event/mod.rs`)**:
  - **Centered 2-Column Floating Window**: 76% × 76% centered box with full wide-character boundary clearing (`clear_modal_area`) to prevent ghosting. Left column (24 cols) houses categories; right column displays options.
  - **Full Vi Key Navigation**:
    - `j` / `k` / `↓` / `↑`: Move between categories or items.
    - `h` / `l` / `Tab`: Switch focus between category list and item list.
    - `Space` / `Enter`: Toggle options or cycle values (encoding, newline, line numbers, wrap, tab width, invisibles, theme, keisen protection) with live editor update.
    - `s`: Save in-memory settings to `%USERPROFILE%\.vivivi\config.toml` and close.
    - `Esc` / `q`: Dismiss modal.
  - **Ex Command Integration**: Open via `:preferences`, `:pref`, `:settings`, or `:dialog`.
- **GUI Preferences Dialog (2-Pane Modal Dialog) (`settings_dialog.rs`)**:
  - Left pane features 6 core categories (General, Appearance, Invisibles, Editing, Tools, Keymap); right pane hosts granular interactive controls.
  - Provides "Apply" (live preview), "Reset to Defaults", "Cancel" (restore backup), and "Save & Close" (persist to `%USERPROFILE%\.vivivi\config.toml`).
  - Multi-trigger activation via menu bar (Edit → Preferences), shortcut (`Ctrl+,`), and Ex commands (`:preferences`).
- **Comprehensive Ex Commands for Configuration & Appearance (`settings.rs`)**:
  - **Theme Control (`:colorscheme <name>` / `:colo <name>`)**: Dynamic theme switching, query current theme with `?`, and E185 error handling for unknown themes adhering to in-memory ephemeral mutation rule.
  - **One-Touch Persistence (`:mkvivivirc [path]` / `:wconfig [path]`)**: Writes active in-memory settings to `%USERPROFILE%\.vivivi\config.toml` or target path.
  - **Live Reload & Script Execution (`:source [path]` / `:so [path]`)**: Reloads TOML configuration from disk or executes line-by-line Ex command scripts.
  - **Appearance Options (`:set`)**: `:set minimap` / `:set nominimap`, `:set particles` / `:set noparticles`, `:set bg=dark|light`, `:set listchars=...`, and `:set all`.
  - **GUI Real-Time Sync**: Bi-directional sync ensuring Ex command updates immediately reflect in `vivivi-gui` styles and panels.

### Fixed / Improved
- **Minimap Linear Sampling & Drag-to-Scroll Overhaul (`canvas.rs`)**:
  - Replaced floor division with float linear interpolation for accurate line sampling from first to last line across full minimap height.
  - Bi-directionally synchronized viewport rectangle with buffer scroll geometry.
  - Implemented smooth real-time drag-to-scroll tracking on left mouse button hold.
- **External Theme TOML Separation & Bundled Presets (`theme.rs`)**:
  - Defined `Theme` / `ThemeColor` structures with TrueColor 24-bit RGB schema.
  - Shipped 5 standard presets: *Tokyo Night*, *OpenViVi*, *ViVi Classic*, *vivivi Dark*, *vivivi Light*.
  - Auto-deploys to `%USERPROFILE%\.vivivi\themes\` and supports GUI menu switching.
- **6-Category Configuration Architecture & Auto-Bootstrap (`config.rs`)**:
  - Overhauled `AppConfig` matching `config_spec.md` (`general`, `appearance`, `invisibles`, `editing`, `tools`, `keymap`).
  - Automatically initializes `%USERPROFILE%\.vivivi\`, `cache/`, `themes/`, and annotated `config.toml` on first launch.
  - Preserved backward compatibility for legacy sections (`[editor]`, `[gutter]`, `[invisible]`).
- **GUI Window State Persistence & Off-Screen Safeguard (`window_state.rs`)**:
  - Tracks and persists window position, size, and maximized state to `%USERPROFILE%\.vivivi\cache\window_state.json`.
  - Employs Windows API virtual screen intersection checks to restore windows safely to primary monitor if disconnected or >80% off-screen.
- **Compiler Warnings & Clippy Lint Elimination**:
  - Fixed `Stroke::new` float literal fallback in `canvas.rs` (`2.0_f32`).
  - Updated `text_object.rs` slice chunks to `as_chunks::<2>().0` for zero Clippy lints.
  - Formatted entire workspace with `cargo fmt`.
- **Settings Architecture Documentation**:
  - Restructured `SETTINGS_DESIGN.md` into hub navigation and documented 4 specification areas under `docs/ja/settings/`.
  - Mapped historical ViVi 3 / 4 properties to modern settings.

---

## [0.9.10-beta] - 2026-10-30

### Added / Improved
- **Large-File Performance & Boundary Optimization**:
  - Added line boundary index caching (`line_starts`) in `TextBuffer` for $O(1)$ line offset lookups.
  - Optimized `ChangeTracker` initialization with batch `all_lines` query for instant startup on large files (30MB+).
  - Refined EUC-JP 2-byte boundary detection to prevent misclassification against Shift_JIS.
- **GUI Usability**:
  - Supported OS Drag & Drop file opening with visual overlay feedback.
  - Adjusted hover cursors on tab bar and file tree to pointer/arrow.
- **Settings Design**:
  - Authored initial settings architectural design document (`SETTINGS_DESIGN.md`).

---

### Fixed / Improved
- **Comprehensive Workspace Bug Fixes, Robustness & Edge-Case Safeguards (34+ issues resolved)**:
  - **Core & Vi Engine Hardening**:
    - `vivivi-core`: Prevented buffer modified-flag freezing when editing immediately after saving, guaranteeing correct `is_modified` state transitions.
    - `undo`: Overhauled undofile path serialization with safe hex-encoding, fully supporting complex Windows/Unix paths and drive letters.
    - `encoding`: Fixed UTF-16 first-character truncation and improved line-ending detection for mixed CRLF/LF files.
    - `paren`: Strengthened nested parenthesis scan bounds checking.
    - `vi/text_object`: Enhanced boundary detection for quote text-objects (e.g. `ci"`) when multiple quotes reside on the same line.
    - `vi/ex`: Hardened Ex substitute command (`:s`) with atomic line-by-line application and accurate replacement counts across multi-line ranges.
    - `vi/motion`: Corrected word motions (`w`, `b`, `e`) boundary clamping on blank lines and line extremities.
  - **Modes Extended Editing Suite Hardening (22 fixes)**:
    - **CJK & Full-Width Handling**:
      - `line_edit`: Eliminated `split_at` UTF-8 byte boundary panic during auto-indent with full-width spaces.
      - `invisible`: Corrected tab-stop column calculation in invisible character rendering to respect full-width character display width (2 columns).
      - `keisen`: Resolved column alignment drift when boxed text contains full-width characters and prevented improper endpoint straightening.
      - `todo`: Fixed column calculation in full-width comment lines to count UTF-8 characters accurately.
      - `conv`: Added bidirectional conversion between Japanese wave dash (`〜` U+301C) and half-width tilde (`~`).
      - `dabbrev`: Excluded CJK punctuation marks (「」、。) from dynamic abbreviation word tokens.
    - **Safety, Zero-Division & OOM Safeguards**:
      - `diff`: Implemented common prefix/suffix pre-stripping for near-instant diff calculation and imposed a 1,000,000-cell safety limit against OOM.
      - `folding` / `invisible`: Added zero-division guards when `tab_width == 0`.
      - `print`: Prevented infinite page pagination loops and memory exhaustion when `lines_per_page <= 4`.
      - `filer`: Safeguarded against overwriting files when attempting to copy to identical paths, and added `EXDEV` copy-and-delete fallback for cross-device file moves.
    - **Formatting & Syntax Precision**:
      - `align`: Prevented split of comparison operators (`==`, `!=`, `<=`, `>=`, `=>`) and scope operators (`::`) with interior alignment spaces.
      - `csv`: Supported RFC 4180 standard `""` quote escapes and prevented cell mis-tokenization caused by English apostrophes (`'`).
      - `calc`: Prevented erroneous digit concatenation for spaceless comma-separated numbers in BOX calculations.
      - `renumber`: Preserved nested sub-list hierarchy when renumbering lists.
      - `difflog`: Overhauled patch-added line tracking in mini-blame for accurate commit generation tracking.
      - `expr_subst`: Retained `$0`, `$1` capture variable replacement via `re.captures_iter`.
      - `syntax`: Fixed numeric literal detection to avoid capturing method chains (e.g. `123.to_string()`).
      - `project`: Enhanced tags generation to recognize modifiers such as `async fn` and `pub(crate) fn`.
      - `template`: Removed multiple `%Cursor%` placeholders cleanly and sanitized macro identifiers.
  - **TUI Frontend Usability & Bug Fixes (12 fixes)**:
    - **Unsaved Changes Protection**: Enforced unsaved modifications guard across `:e`, filer, history, grep, `:tabclose`, `:tabonly`, `:q`, and `:qa`.
    - **Tab Management**: Prevented inadvertent editor termination when closing windows in multi-tab sessions via `:close`.
    - **Keybindings**: Fully supported `Ctrl+[` as an Esc replacement across all modes and modals; enabled `Ctrl+u`, `Ctrl+w`, and `Ctrl+h` in command-line input.
    - **Display & Scrolling**: Fixed cursor positioning when `:set nonumber` is active, adjusted Migemo search cursor width, prevented full-width character clipping on horizontal scroll, added scroll tracking to history/clipboard modals, synchronized jump navigation to center view, supported escaped slashes (`\/`) in substitution, and prevented statusline wrapping glitch on narrow terminals.
  - **GUI Frontend Optimization & Bug Fixes (11 fixes)**:
    - **Rendering Performance**: Integrated syntax token line cache, reused zero-allocation draw buffers, optimized smart font loading for PlemolJP, and enabled `opt-level=3` for external crates.
    - **UX & Robustness**: Accurate mouse-click character index resolution handling full-width characters and horizontal scrolling, added `Ctrl+[` to Esc mapping, protected inactive tabs and OS window close events with unsaved prompt (E37), blocked keyboard pass-through during modal dialogs, sanitized blank file paths, synchronized minimap/outline click viewports, clamped out-of-screen IME candidate rects, restored number keys (0-9) and `Ctrl+6` shortcuts, and reduced particle heap allocations.

---

## [0.9.7-beta] - 2026-10-27

### Changed
- **Project License Transition (GPL-3.0-or-later)**:
  - Transitioned the project license from MIT License to GNU General Public License v3.0 or later (GPL-3.0-or-later).
  - Updated `LICENSE` with the full text of GNU GPL v3.
  - Updated `Cargo.toml` package license metadata and documentation (`README.md`, `README_JA.md`) license notices and badges.

---

## [0.9.6-beta] - 2026-10-26

### Refactored
- **Modular Refactoring of Monolithic Source Files**:
  - Deconstructed large source files exceeding or nearing the 1,000-line modular design threshold into single-responsibility submodules while retaining 100% backward API compatibility:
    1. **`vivivi-gui` Main App Deconstruction (`crates/vivivi-gui/src/app/`)**:
       - Split the monolithic `app.rs` (2,074 lines) into 5 focused modules: `mod.rs` (struct definition & `eframe::App` trait impl), `input.rs` (event handling & particle emission), `panels.rs` (top menu/tabs, sidebar, bottom statusbar), `canvas.rs` (central editor split grid, custom painter, IME preedit underline, OS IME rect notification, minimap), and `modals.rs` (floating modal windows).
    2. **`vivivi-app` Tooling Deconstruction (`crates/vivivi-app/src/tui/app/tools/`)**:
       - Split `tools.rs` (1,000 lines) into `mod.rs` (outline parsing, text conversion, box calculation, clipboard history, Migemo search, help viewer) and `macros.rs` (text align, renumbering, insert beg/end, dabbrev, abbrev, Zen-Coding, Dynamic Macro, LexEdit, keyboard macro recording).
    3. **`vivivi-vi` Parser State Machine Deconstruction (`crates/vivivi-vi/src/parser/`)**:
       - Split `parser.rs` (983 lines) into `mod.rs` (state enum definition, command line & multi-stroke transitions) and `idle.rs` (Visual mode key handling, idle single-key dispatch, motion parsing).

---

## [0.9.5-beta] - 2026-10-26

### Added / Improved
- **Full Native Desktop GUI Implementation (`vivivi-gui` Crate / Steps 0–4 Completed)**:
  - **Step 0 (Decoupling `vivivi-app` into a Shared Headless Library)**:
    - Added `[lib]` target (`src/lib.rs`, `src/types.rs`) to `vivivi-app`, exposing `App`, `Tab`, `WindowTreeNode`, `EditorConfig`, `handle_key_event`, and `execute_ex_command` to both TUI and GUI frontends.
    - Introduced frontend-agnostic `LogicalRect` and `AppKeyEvent` types and expanded Ex command aliases (`:undo` / `:u`, `:redo`, `:vsp`).
  - **Step 1 (Tokyo Night Visual Theme & PlemolJP Priority Font Loader / `theme.rs`, `fonts.rs`)**:
    - Configured 3-tier contrast dark palette (`#1A1B26` editor canvas, `#16161E` side panels, `#292E42` statusline), eliminated harsh widget strokes (`Stroke::NONE`), and applied `4px` corner rounding.
    - Implemented multi-stage font loader prioritizing `PlemolJP` from `./fonts/`, `%LOCALAPPDATA%\Microsoft\Windows\Fonts`, or `C:\Windows\Fonts`, falling back to `BIZ UD Gothic` and `Consolas`.
  - **Step 2 (4-Pane Skeletal Layout & Viewport-Culled Minimap / `app.rs`)**:
    - Built top menu bar & multi-tab bar, collapsible left sidebar (File Explorer with `..` parent traversal & directory navigation / Symbol Outline toggle), 2-row bottom status bar & ex command line, and central nested split editor canvas (`WindowTreeNode`) with right-side minimap.
  - **Step 3 (Shared `App` Core Coupling & Inline Japanese IME Integration / `app.rs`)**:
    - Bypassed `egui::TextEdit` entirely; captured `Event::Key`, `Event::Text`, and `Event::Ime(Preedit/Commit)` via `ctx.input` and dispatched directly to the shared `App` core, guarding IME composition keys (`Backspace`, `Enter`, etc.) while preedit is active.
    - Rendered monospaced character grid via `ui.painter()` supporting line numbers, gutter change markers (yellow unsaved / green saved), code folding, CSV alignment, invisible characters & full-width space highlight, matching parentheses, visual selection, search highlight, and underlined inline IME preedit preview.
    - Rendered mode-aware cursors (Block for Normal/Visual, I-beam for Insert, Underline for Replace) and emitted `ctx.output_mut(|o| o.ime = ...)` cursor rects to the OS IME every frame.
    - Integrated floating `egui::Window` modals for `:help` (`F1`), `:preview`, `F6` (clipboard history), `:recent` (`F7`), and `:filer`.
  - **Step 4 (Gravity-Drop Deletion Animation & 0% CPU Hybrid Loop / `particles.rs`)**:
    - Implemented `ParticleManager` and `extract_deleted_line_segment` to spawn falling 2D physics glyphs (`720.0 px/s²` gravity, 0.5s alpha fade-out) whenever characters or lines are deleted (`x`, `dd`, `dw`, `Backspace`).
    - Requested `ctx.request_repaint()` strictly while particles are active, immediately returning to `egui` reactive idle mode (`0% CPU` on input wait) once all particles expire.
- **Ultra-Fast Early Encoding & Line Ending Auto-Detection (`vivivi-core::encoding`)**:
  - Overhauled the detection engine to immediately return upon discovering exclusive signature bytes rather than scanning entire large buffers.
  - **BOM Early Return**: Instantly identifies UTF-8 BOM (`EF BB BF`), UTF-16LE (`FF FE`), and UTF-16BE (`FE FF`) from the leading bytes.
  - **UTF-8 Validity Check**: Leverages SIMD-accelerated `std::str::from_utf8`. Valid UTF-8 text with multi-byte characters immediately resolves to UTF-8.
  - **Shift_JIS Deterministic Early Return (1st Character Match)**:
    - 1st byte in `0x81..=0x9F` (hiragana `0x82`, katakana `0x83`, JIS level 1 kanji): Immediately resolves to Shift_JIS as this range does not exist in standard EUC-JP or lead UTF-8.
    - 2nd byte in `0x40..=0x7E` (e.g. katakana "Te" `83 65` or 0x5C-containing characters like "Hyou" `95 5C`): Strictly impossible in EUC-JP/UTF-8 multi-byte trails, instantly resolving to Shift_JIS.
  - **EUC-JP Deterministic Early Return**: Identifies EUC-JP hiragana (`0xA4` + `0xA1..=0xF3`) and katakana (`0xA5` + `0xA1..=0xF6`) on first appearance.
  - **Line Ending 3-Line Early Return**: Immediately resolves newline format when 3 consecutive identical line endings (CRLF, LF, CR) appear, skipping unnecessary buffer scanning.
- **Comprehensive Encoding & Line Ending Test Suite (`tests/encoding_api.rs`)**:
  - Added dedicated test cases covering Shift_JIS katakana/hiragana/0x5C characters (`表構十申能`), EUC-JP, UTF-8 with emoji, quick newline resolution, ASCII-only files, and mixed line endings.
  - Implemented 12-way roundtrip tests across all combinations (UTF-8, UTF-8 BOM, Shift_JIS, EUC-JP $\times$ LF, CRLF, CR) verifying 100% fidelity upon save and reload.

---

## [0.9.2-beta] - 2026-10-19

### Fixed / Improved
- **Complete Resolution of Japanese (CJK) Text Mojibake in PDF Output**:
  - Replaced legacy ASCII-only font (`Type 1 / Courier`) and non-ASCII fallback `?` substitution with standard **Adobe CIDFont (`Type 0` / `HeiseiKakuGo-W5` / `UniJIS-UTF16-H`)**, rendering beautiful Japanese Gothic typography across major PDF viewers (Windows Edge / Chrome / Acrobat Reader, macOS Preview, Linux, etc.) without inflating binary size.
  - Applied `/DW 1000 /W [ 1 230 500 ]` to enforce an exact **2:1 monospaced grid** (500 width for half-width ASCII CIDs 1..230, 1000 width for full-width CJK).
  - Transitioned content stream line drawing to **UTF-16BE Hexadecimal string format (`<HEX> '`)**, eliminating syntax breakage and special character escaping pitfalls.
- **Accurate Display-Width Wrapping & Centering via `unicode-width`**:
  - Upgraded pagination (`paginate_text`) and footer centering (`center_text`) from character counts (`chars().count()`) to character display widths (2 columns for full-width, 1 column for half-width). Source code containing mixed Japanese and ASCII now wraps cleanly at the exact column boundary (default 80 columns).

---

## [0.9.1-beta] - 2026-10-19

### Added
- **Major Vi Standard Editing Command Enhancements (Phase 1 & Phase 2)**:
  - **Full Text Objects Engine**:
    - Word & Big Word objects: `iw` / `aw`, `iW` / `aW`.
    - Quote objects: `i"` / `a"` (double quotes), `i'` / `a'` (single quotes), `` i` `` / `` a` `` (backticks).
    - Bracket & Parenthesis objects: `i(` / `a(` (`ib`/`ab`), `i{` / `a{` (`iB`/`aB`), `i[` / `a[`, `i<` / `a<`.
    - Operator combinations in Normal mode (`diw`, `ci"`, `ya(`, `guiw`, etc.).
    - Automatic selection expansion in Visual mode (`v` + `i"`, `v` + `iw`, etc.).
  - **Case Conversion Operators**:
    - `gu<motion>` / `gU<motion>`: Lowercase / uppercase target motion or text object range (`guw`, `gU$`, `gui"`, etc.).
    - `guu` / `gug`, `gUU` / `gUg`: Line-wise lowercase / uppercase conversions.
    - Visual mode conversions: `u` (lowercase), `U` (uppercase).
  - **Indentation Operators**:
    - Line-wise indentation: `>>` (shift right / 4 spaces), `<<` (shift left / unindent).
    - Motion-targeted indentation: `>` + motion, `<` + motion.
    - Visual mode selection indentation: `>`, `<`.
  - **Dot Repeat Engine (`.`)**:
    - Full repeatable change engine accurately repeating the last modification (single-command deletion `x`, operator changes `cw`/`ciw`, line changes `cc`, indentations `>>`/`<<`, case shifts, and character insertions).
  - **Screen Scrolling Adjustments**:
    - `zz`: Center cursor line vertically on screen.
    - `zt`: Scroll cursor line to the top of screen.
    - `zb`: Scroll cursor line to the bottom of screen.
  - **Paragraph Jump Motions**:
    - `{`: Jump backward to preceding blank line / paragraph start.
    - `}`: Jump forward to next blank line / paragraph end.

### Fixed / Improved
- **PDF Export Duplicate File Creation Bug**:
  - Resolved bug in print preview (`p` key) and `:pdf` command where dual PDF files were generated; now reliably outputs a single complete PDF document.
- **Generational Backup DiffLog Naming Convention**:
  - Standardized edit session diff log file names to leading-dot `.<filename>.difflog` and registered in `.gitignore` to prevent repository pollution.
- **Multi-Line Visual Yank & Paste Bug**:
  - Fixed issue where pasting (`p`) after multi-line character visual yank (`v` + `y`) corrupted lines; now cleanly pastes as character/line-wise blocks.
- **Filer `d` Key Conflict Resolution**:
  - Fixed conflict between Vi delete operator `d` and 2-pane Filer delete prompt, ensuring the deletion confirmation modal immediately triggers in Filer.

---

## [0.9.0-beta] - 2026-10-19 (Initial Beta)

### Added
- **Dynamic Line Number & Line Wrap Control Commands**:
  - Implemented `:se nu` / `:se nonu` / `:set nu` / `:set nonu` (line numbering), `:se rnu` / `:se nornu` (relative line numbering).
  - Implemented `:se wrap` / `:se nowrap` / `:set wrap` / `:set nowrap` (line wrapping at terminal edge vs. default horizontal scrolling).
  - Implemented configuration query commands (`:se nu?`, `:se wrap?`, `:se rnu?`, etc.).
  - Added and persisted `wrap = false` option under `[editor]` in `config.toml`.
- **Tab Key Input in Insert & Replace Modes**:
  - Handled `KeyCode::Tab` in `handle_insert_mode` and `handle_replace_mode` to reliably insert and replace tab character `\t`.

### Fixed / Improved
- **Full-Width (Zenkaku) Space Visualization**:
  - Replaced ambiguous-width `□` substitution with native `\u{3000}` (preserving exact 2-column display width) highlighted with a refined wine-red background (`Color::Rgb(120, 35, 35)`) under `:set list`.
  - Fixed rendering order bug where current line background was overwriting full-width space highlight colors.
- **Tab Character Rendering & Visual Cursor Synchronization**:
  - Expanded `\t` into accurate space count matching `tab_width` setting in normal view mode.
  - Synchronized hardcoded tab width `4` in `visual_col_at` with dynamic runtime `tab_width` setting.
- **Feature Freeze & Transition to Beta Testing**:
  - Following the complete implementation of all planned features (Phases 1 through 4.8) and large-scale modularization refactoring, the development phase has officially transitioned from Alpha (feature addition) to Beta (validation, hardening, and dogfooding).
  - Started manual testing and real-world daily usage verification based on `MANUAL_TEST_GUIDE.md`.

---

## [0.9.0-alpha] - 2026-10-16 (Alpha Final)

### Added
- **Phase 4.8 Advanced Editing Power Tools & Hardening**:
  - **Multi-Tab Buffer Management (Tab Bar UI)**:
    - Implemented `TabPage` maintaining independent window split trees, active buffers, and cursor positions per tab.
    - Automatically render a top-line tab bar when 2+ tabs are open, highlighting the active tab.
    - Full support for `gt`, `gT`, `[count]gt`, `:tabnew [file]`, `:tabclose` (`:tabc`), `:tabnext`, `:tabprev`, `:tabonly`.
  - **Visual Block Column Operations**:
    - Supported multi-line columnar operations on `Ctrl-v` rectangular selections: `I<text>Esc` (prepend column), `A<text>Esc` (append column), `c<text>Esc` (replace block), `r<char>` (fill block), and `d` / `x` (delete block and shift text).
  - **Configuration File & Customization (`config.toml` / `vivivirc`)**:
    - Automatic loading of settings from `%USERPROFILE%\.vivivi\config.toml` (or `~/.vivivi/config.toml`).
    - Persistent options for editor settings (`tab_stop`, `number`, `relative_number`, `gutter`, `hlsearch`, `clipboard`, `theme`), invisible characters, and key remapping.
    - Added dynamic runtime `:config` reload command, and `:set number`, `:set relativenumber`, `:set tabstop`, `:set clipboard` commands.
  - **Explicit Encoding Reopening & Line Ending Format (:e ++enc, :set fenc, :set ff)**:
    - `:e ++enc=sjis [file]`, `:e ++enc=euc-jp [file]`: Force reload file using specified character encoding.
    - `:set fenc=utf-8 / sjis / euc-jp`: Dynamically change file encoding for next save.
    - `:set ff=unix / dos`: Convert line endings (LF vs CRLF) on save.
  - **Crash Recovery & Auto-Save Swap Files (.swp)**:
    - Periodic background swap file checkpoints every 20 keystrokes and on `Esc` (`.<filename>.swp` format).
    - Warning prompt upon launching if an existing swap file is detected after an unexpected exit or crash.
    - Implemented `:recover` (restore unsaved buffer) and `:swap` (inspect swap file metadata) commands.
    - Automatic cleanup of swap files upon successful save or clean exit.
  - **System Clipboard Integration ("+y, "*p)**:
    - Integrated `arboard` crate for cross-platform `SystemClipboard` provider.
    - Supported `"+y` / `"*y` (yank directly to OS clipboard) and `"+p` / `"*p` (paste from OS clipboard).
    - Added `:set clipboard=unnamed / unnamedplus / none` for transparent synchronization with standard Vi registers.
  - **Syntax Highlighting Expansion (18 Languages Supported)**:
    - Added syntax tokenizers and status bar badges for Go (`.go`), Ruby (`.rb`), TOML (`.toml`), PowerShell (`.ps1`), YAML (`.yaml`), XML (`.xml`), and Windows Batch (`.bat`, `.cmd`).
  - **Built-in Help System Expansion**:
    - Added `doc/help/tab.md`, `doc/help/config.md`, `doc/help/recovery.md`, `doc/help/clipboard.md`.
    - Synchronized `doc/help/index.md`, `doc/help/syntax.md`, `doc/help/visual.md`, and `doc/help/basic.md`.

### Changed / Refactored
- **Large-Scale Module Decomposition & Architecture Refactoring**:
  - Decomposed oversized source files (>1,000 lines) across all crates into focused submodules with clean separation of concerns, maintaining 100% backward compatibility of public APIs:
    - `vivivi-app/src/tui/app.rs` (3,440 lines) $\to$ `tui/app/` (`mod.rs`, `tabs.rs`, `windows.rs`, `files.rs`, `tools.rs`, `tests.rs`).
    - `vivivi-app/src/tui/event.rs` (1,696 lines) $\to$ `tui/event/` (`mod.rs`, `modes.rs`, `ex.rs`).
    - `vivivi-modes/src/syntax.rs` (1,563 lines) $\to$ `syntax/` (`mod.rs`, `keywords.rs`, `tests.rs`).
    - `vivivi-modes/src/keisen.rs` (1,240 lines) $\to$ `keisen/` (`mod.rs`, `draw.rs`, `protect.rs`, `tests.rs`).
    - `vivivi-vi/src/engine/mod.rs` (1,182 lines) $\to$ `engine/` (`mod.rs`, `exec.rs`).
    - `vivivi-core/src/undo.rs` (960 lines) $\to$ `undo/` (`mod.rs`, `serialize.rs`, `tests.rs`).
  - Every production source file (excluding test files) across the entire workspace is now strictly under 1,000 lines (most under 800 lines). All 354+ tests pass.

---

## [0.8.0-alpha] - 2026-10-15

### Added
- **Vim-Compatible Window Hierarchy Tree Layout (`window.rs`, `app.rs`)**:
  - Recursive tree structure `WindowTreeNode` for nested window splits.
  - Geometric proximity navigation for `Ctrl-W h / j / k / l` and arrow keys.
  - Independent scroll offsets and buffer views per window.
- **Visual Column-Based Horizontal Scrolling (`editor.rs`, `app.rs`)**:
  - Accurate scrolling calculation based on terminal visual columns rather than char counts, handling fullwidth East Asian characters seamlessly.
- **Outline Navigation Overhaul (`outline.rs`, `event.rs`)**:
  - Unified `F2` and `F8` shortcuts, automatic focus transfer on toggle, bidirectional `Tab`/`Esc` switching.
  - Multi-level header extraction (H1-H6), content-based language auto-detection, and auto-scroll tracking.
- **Vim-Compatible `Insert` Key Mode Toggle (`event.rs`)**:
  - Toggle seamlessly between Normal, Insert, and Replace modes via `Insert` key.
- **Migemo Romaji Japanese Search Built-in Clean MIT Dictionary (`migemo.rs`)**:
  - Built-in clean MIT-licensed dictionary covering punctuation and symbols (`kakko`, `yajirushi`, `maru`, `ten`, etc.).
  - Automatic discovery and transparent loading of external SKK dictionaries.
- **Manual Test Guide (`docs/ja/MANUAL_TEST_GUIDE.md`, `docs/en/MANUAL_TEST_GUIDE.md`)**:
  - Comprehensive guide for real-world verification of splits, keisen, outline, horizontal scroll, and Migemo.

---

## [0.7.0-alpha] - 2026-10-14

### Added
- **TUI/UX Visual Assistance (Phase 4.6)**:
  - **Change Markers (Gutter Highlighting)**: Visual indicator (`▌`) on line number gutter distinguishing unsaved vs saved edits (`:set gutter`).
  - **MRU & Favorites Modal**: `F7` / `:recent` dialog for opening recent and favorite files.
  - **Invisible Character Visualization**: `:set list` displaying fullwidth spaces, tabs, and newline symbols.
- **Geometric Keisen Corner Connection Algorithm**:
  - Reconstructed corner joins based on neighbor connectivity, completely eliminating frayed corner artifacts.
- **Terminal Cursor Style Synchronization**:
  - Dynamic cursor shape sync: SteadyBlock for Normal/Visual, SteadyBar for Insert, SteadyUnderScore for Replace.
- **Replace Mode (`R`) TUI Handling**:
  - In-place character overwrite, line auto-expansion, and undo block integration.
- **Search Highlighting (`hlsearch`) & Clearance (`:noh`, Double-Esc)**:
  - Real-time highlight of matching words, `:noh` command, and quick double `Esc` clearing.
- **Keisen Mode Modifier Key Guard**:
  - Keisen drawing/erasing restricted to `Ctrl`/`Alt`/`Shift` + arrows, keeping bare arrow keys and `hjkl` for normal navigation.

---

## [0.6.0-alpha] - 2026-10-14

### Added
- **Tooling & File Management TUI Integration (Phase 4.5)**:
  - **DiffLog (`.difflog`)**: Incremental backup on save, historical version restoration, and line-level blame.
  - **Persistent Undo (`undofile`)**: Multi-session undo stack serialization and transparent recovery.
  - **Print Preview & Standalone PDF 1.4 Direct Export (`print.rs`)**: A4 pagination, formatted preview, and zero-dependency PDF generation.
  - **Template Auto-Loading (`.template.<ext>`)**: Macro expansion on creating new files.
  - **In-Code ToDo Extraction (`todo.rs`)**: Scanning comments for `TODO`/`FIXME` and jumping to locations.
  - **Code Folding (`folding.rs`)**: Indentation-based folding hierarchy and commands (`zc`, `zo`, `za`, `zM`, `zR`, `z<lvl>`).
  - **Project-Wide Grep (`grep.rs`)**: Recursive fast scanning, regex matching, and QuickFix navigation (`:cnext`, `:cprev`).
  - **2-Pane Filer (`filer.rs`)**: Dual-pane directory tree, Tab switching, single-key operations.
  - **Project Management (`project.rs`)**: Integrated workspace tree and batch `:maketags` generation.

---

## [0.5.0-alpha] - 2026-10-14

### Added
- **Expression Substitution Engine (`expr_subst.rs`)**:
  - `:s/pattern/expression/e` arithmetic evaluation, capture variable `$0`-$9 expansion, `$i` numbering, and `$line` integration.
- **ViVi-Specific Vi Extensions (Phase 4.4)**:
  - **Transparent Fullwidth Character Matching (`fftt.rs`)**: Semi-automatic mapping between ASCII and fullwidth symbols.
  - **Word Boundary Search**: `*`, `#` exact word matches; `g*`, `g#` partial matches; `g<`, `g=` prefix/suffix matches.
  - **Number / Letter Increment & Decrement**: `#+`, `##`, `#-` increments, and `#!` boolean toggles.
  - **Jump to Last Edit Location**: `@`, `'@`, `` `@ `` instant jump, and `=<char>` copy from line above.
  - **Mark Navigation**: Local marks `ma`-`mz`, persistent global marks `mA`-`mZ`, and `:marks` dialog.
  - **Tag Navigation**: `Ctrl-]`, `Ctrl-t`, `Ctrl-[`, `:tag`, `:tags` with tags file and syntax fallback.

---

## [0.4.0-alpha] - 2026-10-14

### Added
- **Gvim Compatibility & Production Layout (Phase 4.1 - 4.3)**:
  - **Split Screen Multi-View**: `:split`, `:vsplit`, `:close`, `:only`, and `Ctrl-w` window keybindings.
  - **Visual Block Operations**: `Ctrl-v` rectangular selection, yank (`y`), delete (`d`, `x`), prepend (`I`), append (`A`), and smart block paste.
  - **Outline Analysis Pane**: Markdown header trees, Rust function/struct trees, and instant jump.
  - **Character Conversion Ex Commands**: `:%zenkaku`, `:%hankaku`, `:%hiragana`, `:%katakana`, `:%toupper`, `:%tolower`.
  - **Text Alignment, Renumbering, & Line Operations**: `:align <target>`, `:renumber [start] [step]`, `:insbeg`, `:insend`, `:begend`.
  - **Typing Assistance & Macros**: Dynamic word completion (dabbrev), static abbreviations (abbrev), dynamic macros (Masui repeat), LexEdit, Zen-Coding (Emmet), keyboard macros.
  - **Box Calculation**: Sum, average, and standard deviation over rectangular blocks (`:calc`, `:sum`, `:total`).
  - **Clipboard History**: `F6` / `:cbhist` dialog.
  - **Built-in Help Viewer**: `F1`, `:help [topic]`.

---

## [0.3.0-alpha] - 2026-10-13

### Added
- **TUI Frontend Implementation (`vivivi-app`)**:
  - Fullscreen terminal management via `ratatui` (v0.29) and `crossterm` (v0.28).
  - Alternate screen, raw mode, and panic-safe recovery hooks.
  - Real-time editor buffer rendering, status line, and command-line prompt.
- **Encoding & Line Ending Detection (`encoding.rs`)**:
  - BOM recognition, UTF-8, Shift_JIS/CP932, EUC-JP, UTF-16LE/BE.
  - Automatic detection and conversion between CRLF, LF, and CR line endings.
- **Matching Parenthesis Search (`paren.rs`)**:
  - Comment/string-skipping search for `()`, `{}`, `[]`, `<>`, and `%` jump.
- **Syntax Highlighting Engine (`syntax.rs`)**:
  - Colorized keywords, types, strings, and comments for Rust, C/C++, Python, JS, and JSON.

---

## [0.2.0-alpha] - 2026-10-13

### Added
- **Vi Command Engine Foundation (`vivivi-vi`)**:
  - Mode state machine (Normal, Insert, Visual, VisualLine, CommandLine).
  - Motions (`h/j/k/l`, `w/b/e`, `0/^/$`, `gg/G`).
  - Operators and actions (`d/c/y/p/P`, `dd/yy/cc`, `D/C/Y`, `x/X`).
  - Register management (unnamed, `"a`-`"z`, uppercase append).
  - Search (`/`, `?`, `n`, `N`) and basic ex commands (`:w`, `:q`, `:wq`, `:s`, `:%s`).
  - Stateful `CommandParser`.
- **Extended Modes Foundation (`vivivi-modes`)**:
  - Unicode box-drawing mode (`Ctrl+arrow` to draw/join, `Shift+arrow` to erase).
  - Text alignment inside box frames (left, center, right).
  - Inline CSV/TSV mode (auto-aligned columns, transparent quote handling).

---

## [0.1.0-alpha] - 2026-10-13

### Added
- **Core Data Structures (`vivivi-core`)**:
  - OpenViVi-compliant `GapBuffer<T>` ($O(1)$ local edits, dynamic capacity doubling, gap sliding).
  - Transactional `UndoMgr` (atomic undo blocks, continuous typing merge, save point tracking).
  - Unified `TextBuffer` integrating `GapBuffer` and `UndoMgr`.

---

## [0.0.1-alpha] - 2026-10-13

### Added
- **Initial Environment Setup**:
  - Multi-crate workspace setup (`vivivi-core`, `vivivi-vi`, `vivivi-modes`, `vivivi-app`).
  - AI pair programming rules and skills infrastructure (`.agents/`, `GEMINI.md`, `RULES.md`).
  - Bilingual documentation structure (`docs/ja/`, `docs/en/`).
