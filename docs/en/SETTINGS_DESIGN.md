# vivivi: Settings Management & Configuration Dialog Design Hub (SETTINGS_DESIGN.md)

> [!IMPORTANT]
> This document is the **integrated navigation hub specification** covering configuration persistence, theme design, window state memory, and settings dialog UI design across `vivivi` (both TUI and GUI editions).
> Inheriting and modernizing the classic dual property-sheet philosophy of ViVi 3 / 4, detailed specifications are organized into modular documents under `settings/`.

---

## 1. Inheriting & Modernizing ViVi 3 / 4's Design Philosophy

ViVi 3 / 4 featured two powerful, deeply structured property sheets: **"Common Properties"** and **"Filetype Properties (F8)"**.
`vivivi` preserves this clean orthogonal separation (global behavior vs. filetype-specific behavior) and reconstructs it using modern, human-readable **TOML configs and JSON caches**.

### Mapping from ViVi 3 / 4 to vivivi

| ViVi 3/4 Configuration Layer    | Legacy Tabs & Roles                                     | Modern Placement & Specification in vivivi                  |
| :------------------------------ | :------------------------------------------------------ | :---------------------------------------------------------- |
| **Common Properties**           | Startup, File, Edit, vi, Search, Format, Cursor, Custom | [`config_spec.md`](settings/config_spec.md) (`config.toml`) |
| ↳ **Startup (Window Geometry)** | Restore window position/size, single-instance guard     | [`window_state.md`](settings/window_state.md) (JSON cache)  |
| **Filetype Properties (F8)**    | Color, View, Input, Layout, Outline, Print              | [`themes_spec.md`](settings/themes_spec.md) & `types/`      |
| **Preferences Dialog / UI**     | 2-pane / tabbed property sheet, Ex command boundaries   | [`dialog_ui.md`](settings/dialog_ui.md) (egui / Ratatui)    |

---

## 2. Specification Map (Hub & Spoke Index)

Detailed specifications are split into the following sub-documents:

| Document                                          | Role & Scope                                                              | Target Files / Items                                      |
| :------------------------------------------------ | :------------------------------------------------------------------------ | :-------------------------------------------------------- |
| **[`config_spec.md`](settings/config_spec.md)**   | Core editor behavior, appearance, keymaps, and first-run auto-bootstrap   | `%USERPROFILE%\.vivivi\config.toml`                       |
| **[`themes_spec.md`](settings/themes_spec.md)**   | Shared TUI/GUI color definitions, 13 built-in themes, and hot reload      | `%USERPROFILE%\.vivivi\themes\*.toml`                     |
| **[`window_state.md`](settings/window_state.md)** | GUI window position/size/maximize persistence and off-screen safety guard | `%USERPROFILE%\.vivivi\cache\window_state.json`           |
| **[`dialog_ui.md`](settings/dialog_ui.md)**       | egui / Ratatui preferences wireframes and Ex command boundary rules       | Preferences dialog, `:set`, `:colorscheme`, `:mkvivivirc` |

---

## 3. Directory Structure (`%USERPROFILE%\.vivivi\`)

```
%USERPROFILE%\.vivivi\
├── config.toml                # General editor settings, keymaps, options (config_spec.md)
├── themes\                    # Standalone color themes (themes_spec.md)
│   ├── tokyo-night.toml       # Default dark theme (Tokyo Night)
│   ├── openvivi.toml          # Revived OpenViVi signature dark palette
│   ├── vivi-classic.toml      # Classic ViVi 3/4 light/gray theme
│   ├── vivivi-dark.toml       # Modern vivivi dark theme
│   ├── vivivi-light.toml      # Modern vivivi light theme
│   ├── zed-one-dark.toml      # Zed-inspired modern dark theme
│   ├── zed-one-light.toml     # Zed-inspired modern light theme
│   ├── desert.toml            # Classic gVim sandy warm dark theme
│   ├── gruvbox-dark.toml      # Retro warm earth-tone dark theme
│   ├── molokai.toml           # High-contrast vivid classic dark theme
│   ├── solarized-light.toml   # Eye-friendly cream-background light theme
│   ├── nord.toml              # Cool Nordic blue-gray dark theme
│   └── catppuccin-mocha.toml  # Modern pastel dark theme
├── types\                     # (Future) Filetype-specific configs (Rust, Markdown, etc.)
│   ├── rust.toml
│   └── markdown.toml
└── cache\                     # History, swap, and update caches (non-config state)
    ├── window_state.json      # GUI window position/size/maximize state (window_state.md)
    ├── recent.json            # Recently opened files
    ├── bookmarks.json         # Global marks
    └── update_check.json      # Self-update check cache
```

---

## 4. Mapping Legacy ViVi 3 / 4 Tabs to vivivi

### 4.1 Common Properties
Global settings shared across all buffers, managed via `config.toml` and `cache/`.

| Legacy Tab  | Key Legacy Settings                                         | vivivi Equivalent                                                                |
| :---------- | :---------------------------------------------------------- | :------------------------------------------------------------------------------- |
| **Startup** | Remember window geometry on exit, single-instance guard     | Auto-saved and safely restored via `cache/window_state.json`                     |
| **File**    | Auto-detect encoding/newline, save behavior, auto-chdir     | `default_encoding`, `default_fileformat` under `[general]`                       |
| **File 2**  | Auto backup, generational backups, swap recovery            | `difflog` revision history under `[tools]` and `.swp` crash recovery             |
| **Edit**    | Undo depth, visual block behavior, clipboard sync           | `[general.clipboard]` and Vi engine UndoMgr stack                                |
| **vi**      | Enable vi mode, start in Normal mode, compatibility level   | Built-in `vivivi-vi` engine, `[keymap]`, `[appearance.gui]` (`ime_auto_restore`) |
| **Search**  | Incremental search, ignorecase/smartcase, wrap-around       | `ignorecase` and `smartcase` under `[editing]`                                   |
| **Format**  | Kinsoku line wrapping, full-width space & invisible markers | Invisible character styling under `[invisibles]`                                 |
| **Cursor**  | Per-mode cursor shape (bar/block/underline), blink          | GUI cursor shape & corner radius settings; TUI terminal cursor sequences         |

### 4.2 Filetype Properties (F8)
Extension-specific settings managed via theme files and future `types/*.toml` files.

| Legacy Tab   | Key Legacy Settings                                    | vivivi Equivalent                                                 |
| :----------- | :----------------------------------------------------- | :---------------------------------------------------------------- |
| **View**     | Line numbers, ruler, invisibles, right-edge wrap       | `[appearance]` (`line_number`, `ruler`, `wrap`, `gutter_markers`) |
| **Color**    | BG, FG, keywords, comments, literals, operators        | Unified 24-bit RGB semantic palette in `themes/*.toml`            |
| **Input**    | Tab width (`ts`), indent width, expandtab, auto-indent | `[editing]` (`tab_width`, `expand_tab`)                           |
| **Layout**   | Wrap column, line height pitch, character spacing      | `[appearance.gui]` (`line_height_multiplier`)                     |
| **Outline**  | Function/heading extraction rules                      | `vivivi-modes` outline parsers                                    |
| **Keywords** | Syntax highlighting keyword lists                      | `types/*.toml` highlighter definitions                            |

---

## 5. Implementation Roadmap

1. **Step 1: External Theme TOML Parser & Loader (`vivivi-gui::theme` / shared)**
   - Define serde structs for `themes/<name>.toml` and dynamically load palettes from `%USERPROFILE%\.vivivi\themes\`.
2. **Step 2: First-Launch Bootstrap (`vivivi-app::config`)**
   - Automatically create `%USERPROFILE%\.vivivi\` and `themes/`, deploying the 13 built-in preset themes.
3. **Step 3: GUI Window State Persistence (`vivivi-gui::window_state`)**
   - Load `window_state.json` on launch (with off-screen safety guards) and save geometry on exit.
4. **Step 4: Live Theme Switching in GUI Menu Bar**
   - Switch active themes interactively and refresh `egui::Visuals` immediately.
5. **Step 5: GUI / TUI Preferences Dialogs (`dialog_ui.md`)**
   - Provide cohesive 2-pane/floating preferences dialogs unifying ViVi's common and filetype categories.
