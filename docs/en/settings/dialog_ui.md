# Settings Screen & Dialog UI Design Specification (`dialog_ui.md`)

> [!IMPORTANT]
> This document specifies the GUI Preferences panel (egui), the TUI Settings popup (Ratatui), and the persistence boundary rules for configuration changes made via Ex commands (`:set`, `:colorscheme`, `:mkvivivirc`, etc.) in `vivivi`.
> Parent Specification: [Settings Management Hub (SETTINGS_DESIGN.md)](../SETTINGS_DESIGN.md)

---

## 1. GUI Preferences Panel Specification (egui: 2-Pane Modal Dialog)

Refining the feature-rich property sheets of ViVi 3/4, `vivivi` provides a modern, flat, left-right 2-pane modal dialog.

### UI Wireframe

```
+--------------------------------------------------------------------------+
|  Preferences - [Tokyo Night]                                   [X] Close |
+-------------------+------------------------------------------------------+
| [Search: _______] | [Appearance]                                         |
| :---------------- | :--------------------------------------------------- |
| ▶ 1. General      | Color Theme                : [Tokyo Night        ▼]  |
| ▼ 2. Appearance   | Line Numbers               : [x] Enabled             |
| - Theme & Look    | Relative Numbers           : [ ] Disabled            |
| - Gutter          | Word Wrap                  : [ ] Disabled (nowrap)   |
| ▶ 3. Invisibles   | Modified Line Gutter       : [x] Enabled             |
| ▶ 4. Editing      |                                                      |
| ▶ 5. Tools        | [GUI / Font]                                         |
| ▶ 6. Keymaps      | Font Family                : [PlemolJP Console NF▼]  |
|                   | Font Size                  : [ 15.0 ] [▲][▼]         |
|                   | Gravity Drop Animation     : [x] Enabled (OpenViVi)  |
|                   | Show Minimap               : [x] Enabled (W: 90px)   |
|                   | Cursor Shape               : [Auto (Mode-linked) ▼]  |
|                   | Cursor Corner Radius       : [ 0.0 px (0=Sharp)  ]   |
|                   |                                                      |
+-------------------+------------------------------------------------------+
| [Reset Defaults]                        [Cancel]  [Apply]  [Save & Close]|
+--------------------------------------------------------------------------+
```

### Interaction Features
- **Incremental Search**: Typing in the top-left search bar highlights matching settings and jumps directly to the relevant tab.
- **Instant Preview (Apply Button)**: Preview changes such as font size or line numbers on the background editor canvas without closing the dialog.
- **Folder File Count under "2. Appearance"**: Provides a checkbox to toggle `appearance.gui.show_tree_file_count` (default `true`), displaying recursive file counts (capped at `999+`) on folders in the file tree.
- **IME Auto-Restore under "5. Tools"**: Provides a checkbox for Windows GUI environments to toggle `appearance.gui.ime_auto_restore` (default `true`). Automatically turns IME OFF when returning to Normal mode via `Esc`, and when enabled, automatically restores the previous IME state upon re-entering Insert/Replace mode.
- **Grep Exclude Patterns under "5. Tools"**: Provides a comma-separated input field for `tools.grep_exclude_patterns` (supporting `*` / `?` wildcards and relative paths).
- **Save & Close**: Immediately applies and persists changes to `%USERPROFILE%\.vivivi\config.toml`.

---

## 2. Theme Selection & Real-Time Preview UI

- **Direct Switching from the Menu Bar**:
  - `[View(V)] -> [Color Theme(T)] -> [OpenViVi / ViViClassic / TokyoNight / ViviviDark / ViviviLight / ZedOneDark / ZedOneLight]`
- **Real-Time Application**:
  - Selecting a theme immediately updates the entire editor's rendering style and automatically saves the active theme to `config.toml`.

---

## 3. TUI Settings Screen Specification (Ratatui: Centered Floating Window)

- **How to Open**: Run `:preferences` or `:settings` from the command line to open the popup.
- **Key Controls**:
  - `j` / `k`: Move up / down through settings items
  - `h` / `l`: Expand / collapse categories
  - `Space`: Toggle checkboxes / boolean options
  - `Enter`: Start and confirm editing for numeric / string fields
  - `Esc` / `q`: Close the dialog

---

## 4. Command-Line Execution vs. Persistence Boundary Rules

The following rules define the boundary between temporary configuration/theme changes via Ex commands and file persistence.

| Operation Method          | Example Command                     | Scope                   | Impact on `config.toml`               |
| :------------------------ | :---------------------------------- | :---------------------- | :------------------------------------ |
| **Temporary (Ex Cmd)**    | `:set nonumber`<br>`:colo openvivi` | **Current session**     | **Not written** (reset on restart)    |
| **Persistent (Ex Cmd)**   | `:mkvivivirc`<br>`:wconfig`         | **Persisted**           | **Overwritten & saved immediately**   |
| **Preferences Dialog**    | `[Save & Close]`                    | **Persisted**           | **Overwritten & saved immediately**   |
| **External File Reload**  | `:source` / `:so`                   | **Current session**     | Reloads latest state from disk        |
