# Color Theme Specification (`themes/<name>.toml`)

> [!IMPORTANT]
> This document specifies the color theme file format, semantic color definitions, and common frontend mapping (Ratatui / egui) shared by `vivivi` (TUI / GUI).
> Parent Specification: [Settings Management Hub (SETTINGS_DESIGN.md)](../SETTINGS_DESIGN.md)

---

## 1. Overview and Unified Theme Architecture

`vivivi` adopts an architecture where **a single theme file (`.toml`) completely unifies the visual aesthetic across both TUI and GUI**.

- **Unified TrueColor (24-bit RGB)**: Both modern terminals and egui natively support 24-bit RGB (`#RRGGBB`), allowing them to share the exact same color palette.
- **Semantic Abstraction**: Rather than hardcoding raw color values, colors are defined by semantic roles such as "editor background", "selection", and "keyword".
- **Independent Management**: Theme files are stored individually as `.toml` files under `%USERPROFILE%\.vivivi\themes\`, making it easy for users to create, customize, and share themes.

---

## 2. Theme TOML Schema

```toml
[meta]
name = "Tokyo Night"
author = "folke / vivivi port"
variant = "dark" # "dark" or "light"

[ui]
# 3-tier background contrast
bg_editor = "#1a1b26"       # Central editor area
bg_panel = "#16161e"        # Sidebar, tab bar, menu bar
bg_statusline = "#1f2335"   # Status bar, borders
bg_selection = "#283457"    # Selection highlight
bg_hover = "#292e42"        # Button / item hover
bg_active = "#414868"       # Active / pressed state

fg_text = "#c0caf5"         # Standard text
fg_dimmed = "#565f89"       # Comments / inactive text
fg_linenumber = "#3b4261"   # Line numbers / gutter
fg_cursor = "#c0caf5"       # Cursor foreground
bg_cursor = "#7aa2f7"       # Cursor background

[modes]
# Vi mode badge background colors
normal = "#7aa2f7"          # Blue
insert = "#9ece6a"          # Green
visual = "#bb9af7"          # Purple
command = "#e0af68"         # Yellow
replace = "#f7768e"         # Red
keisen = "#7dcfff"          # Cyan

[gutter]
change_modified = "#e0af68" # Unsaved modified line gutter (Yellow)
change_saved = "#9ece6a"    # Saved modified line gutter (Green)

[syntax]
# Syntax highlighting color definitions
keyword = "#bb9af7"         # fn, struct, let, if, return, etc.
type = "#7dcfff"            # String, usize, i32, Option, etc.
function = "#7aa2f7"        # Function / method names
string = "#9ece6a"          # "string literals"
number = "#ff9e64"          # 123, 0xFF, 3.14, etc.
comment = "#565f89"         # // comments, /* blocks */
macro = "#7dcfff"           # println!, vec!, etc.
operator = "#89ddff"        # +, -, =, =>, ::, etc.
```

---

## 3. Common Mapping to TUI / GUI Frontends

| Section    | Role                    | GUI (egui) Mapping                            | TUI (Ratatui) Mapping                    |
| :--------- | :---------------------- | :-------------------------------------------- | :--------------------------------------- |
| `[ui]`     | Editor BG & UI elements | `Color32::from_rgb` / `Visuals`               | `ratatui::style::Color::Rgb` / BG color  |
| `[modes]`  | Vi mode badge colors    | Tab bar & bottom-left status badge background | Status line mode label background        |
| `[gutter]` | Line change markers     | Vertical bar color in gutter                  | Gutter border character (`│`) foreground |
| `[syntax]` | Syntax highlighting     | `egui::RichText` draw color                   | `ratatui::text::Span` `Style`            |

---

## 4. Thirteen Built-In Preset Themes

On initial startup, the following thirteen standard themes are automatically deployed to `%USERPROFILE%\.vivivi\themes\`.

| Theme Filename          | Theme Name           | Style | Characteristics                                                       |
| :---------------------- | :------------------- | :---- | :-------------------------------------------------------------------- |
| `tokyo-night.toml`      | **Tokyo Night**      | Dark  | Modern indigo-blue dark theme with high contrast and crisp legibility |
| `openvivi.toml`         | **OpenViVi**         | Dark  | Revival of the Qt OpenViVi theme; deep accents on a dark base         |
| `vivi-classic.toml`     | **ViVi Classic**     | Light | Traditional ViVi 3/4 classic white background for clear readability   |
| `vivivi-dark.toml`      | **vivivi Dark**      | Dark  | Minimal, flat dark theme designed specifically for vivivi             |
| `vivivi-light.toml`     | **vivivi Light**     | Light | Eye-friendly warm paper-white light theme                             |
| `zed-one-dark.toml`     | **Zed One Dark**     | Dark  | Modern, balanced dark theme inspired by Zed editor                    |
| `zed-one-light.toml`    | **Zed One Light**    | Light | Clean, crisp light theme inspired by Zed editor                       |
| `desert.toml`           | **Desert**           | Dark  | Classic gVim sandy warm dark theme                                    |
| `gruvbox-dark.toml`     | **Gruvbox Dark**     | Dark  | Retro warm earth-tone dark theme                                      |
| `molokai.toml`          | **Molokai**          | Dark  | High-contrast vivid classic dark theme                                |
| `solarized-light.toml`  | **Solarized Light**  | Light | Eye-friendly cream-background classic light theme                     |
| `nord.toml`             | **Nord**             | Dark  | Crisp Nordic blue-gray cool dark theme                                |
| `catppuccin-mocha.toml` | **Catppuccin Mocha** | Dark  | Modern, gentle pastel dark theme                                      |

---

## 5. Hot Reload Specification

- **Watch & Instant Update**: Whenever a theme file (`.toml`) is saved in an external editor, or switched via the Preferences dialog or `:colorscheme` command, the entire editor's color palette reactively updates immediately without requiring a restart.
