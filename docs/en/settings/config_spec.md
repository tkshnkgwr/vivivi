# Editor Core Configuration Specification (`config.toml`)

> [!IMPORTANT]
> This document specifies the structure, configuration options, and initial startup Auto Bootstrap protocol for `config.toml`, the core editor configuration file shared by `vivivi` (TUI / GUI).
> Parent Specification: [Settings Management Hub (SETTINGS_DESIGN.md)](../SETTINGS_DESIGN.md)

---

## 1. Overview and Directory Structure

Core editor behavior settings are persisted as a plain-text TOML file.
All configuration files are consolidated under the `.vivivi/` directory inside `%USERPROFILE%` (`$HOME` on Unix).

### Directory Layout (`%USERPROFILE%\.vivivi\`)

```
%USERPROFILE%\.vivivi\
├── config.toml                # Core editor settings, keymaps, behavior options (this doc)
├── themes\                    # Dedicated color theme directory (see themes_spec.md)
├── types\                     # (Future) Filetype-specific settings (CPP, Rust, Markdown, etc.)
└── cache\                     # History, swap, update cache (see window_state.md)
```

---

## 2. Initial Startup Auto-Generation Protocol (Auto Bootstrap)

On editor startup (shared by TUI / GUI), the configuration loader autonomously performs the following steps:

1. **Configuration Directory Existence Check**:
   - If `%USERPROFILE%\.vivivi\` (`~/.vivivi/` or `~/.config/vivivi/` on Unix) does not exist, create it automatically (`std::fs::create_dir_all`).
2. **Automatic Creation of `config.toml`**:
   - If the file does not exist, automatically generate and save the standard template `config.toml` containing all default values and explanatory comments.
3. **Safe Fallback**:
   - If a TOML parse error or invalid value is encountered, report the offending line while safely falling back to built-in default values for the affected fields so the editor still starts cleanly.

---

## 3. Configuration Options and TOML Schema

```toml
# vivivi Configuration File
version = "1.0"

# ==========================================
# 1. General
# ==========================================
[general]
default_encoding = "utf-8"       # "utf-8", "sjis", "euc-jp"
default_fileformat = "unix"      # "unix" (LF) or "dos" (CRLF)
clipboard = "unnamedplus"        # "none", "unnamed" (*), "unnamedplus" (+)
crash_recovery = true            # Auto swap save on abnormal termination
check_update = true              # Auto update check on startup
update_check_interval_hours = 24 # Auto update check interval in hours (0 = every startup)
update_prerelease = false        # Whether to include prereleases (alpha/beta/rc) in updates
# skipped_update_version = "1.4.0" # Version to skip update notifications for (optional)
menu_language = "ja"             # GUI menu language ("ja": Japanese / "en": English)
restore_session = true           # Restore previous workspace session (tabs, splits, cursors, etc.)

# ==========================================
# 2. Appearance
# ==========================================
[appearance]
theme = "tokyo-night"          # Active theme (themes/<name>.toml)
line_number = true             # Show line numbers (nu)
ruler = true                   # Show top column ruler (ru)
relative_number = false        # Show relative line numbers (rnu)
wrap = false                   # Wrap lines at right edge (wrap)
gutter_markers = true          # Highlight modified lines in gutter (unsaved: yellow / saved: green)

[appearance.gui]
font_family = "PlemolJP Console NF"
font_size = 15.0
line_height_multiplier = 1.35
show_minimap = true
minimap_width = 90.0
enable_gravity_drop = true     # Gravity drop physics animation on char deletion (OpenViVi)
reactive_idle_sleep = true     # 0% CPU power-saving control when idle
cursor_shape = "auto"          # "auto", "block", "beam", "underline"
cursor_corner_radius = 0.0     # px (0.0 for sharp corners)
ime_auto_restore = true        # Auto-OFF IME on Normal return, auto-restore on Insert/Replace (Windows)
show_tips_on_startup = false   # Show OnePointTips dialog on GUI startup
icon_theme = "emoji"           # File icon theme ("emoji", "catppuccin", "tabler", "phosphor", "lucide", "material", "seti", "symbols", "vscode")
show_tree_file_count = true    # Show recursive file counts on tree folders (capped at 999+)

# ==========================================
# 3. Invisibles & Whitespace
# ==========================================
[invisibles]
enabled = false                # Show invisible characters (:set list)
zenkaku_space = "　"           # Full-width space (wine-red background highlight)
space = "·"                    # Half-width space
tab = "▸---"                   # Tab character
eol = "$"                      # End-of-line symbol

# ==========================================
# 4. Editing & Assists
# ==========================================
[editing]
tab_width = 4                  # Tab width (in half-width spaces)
expand_tab = false             # Expand Tab key to spaces
ignorecase = true              # Case-insensitive search (ic)
smartcase = true               # Case-sensitive when uppercase is present (sc)
keisen_protect = true          # Keisen (box-drawing) protection editing (auto space stretch inside frames)
dabbrev_ignorecase = true      # Case-insensitive dynamic abbreviation (dabbrev)
match_paren = true             # Highlight matching parentheses (%)

# ==========================================
# 5. Tools & Views
# ==========================================
[tools]
difflog_enabled = true         # Auto-accumulate generational backups (.difflog)
difflog_max_generations = 50   # Maximum number of retained generations
outline_auto_open = false      # Open outline pane on startup
outline_width = 30             # Outline pane width (in characters)
code_folding_level = 0         # Initial folding level (0: expand all)
grep_exclude_patterns = ["target", "node_modules", "build", "dist"] # Excluded folders/patterns for Grep (* / ? supported)

# ==========================================
# 6. Keymaps
# ==========================================
[keymap]
preset = "vi"                  # "vi" or "windows" (Shift+Arrows, Ctrl+C/V)

[keymap.normal]
"<C-s>" = ":w<CR>"

[keymap.insert]
"jj" = "<Esc>"
```

---

## 4. Category Overview

| Category       | Section            | Role & Scope                                                                              |
| :------------- | :----------------- | :---------------------------------------------------------------------------------------- |
| **General**    | `[general]`        | Default encoding, line endings, clipboard sync, auto-update                               |
| **Appearance** | `[appearance]`     | Active theme, line numbers, relative numbers, word wrap, gutter highlights                |
| **GUI-Only**   | `[appearance.gui]` | Font family/size, minimap, drop animation, power saving, IME restore, tree file counts    |
| **Invisibles** | `[invisibles]`     | Visualization style for tabs, half/full-width spaces, and EOL symbols                     |
| **Editing**    | `[editing]`        | Tab width, expand tab, search case sensitivity, Keisen protection                         |
| **Tools**      | `[tools]`          | DiffLog generational backups, outline width, code folding, Grep exclusions                |
| **Keymaps**    | `[keymap]`         | Preset scheme (Vi / Windows) and custom per-mode keybinding definitions                   |
