//! 表示・外観・GUI・ファイルタイプ関連の `:set` コマンド処理モジュール。

use crate::tui::app::App;

/// 表示・外観・構文関連の `:set` オプションを処理します。
pub(super) fn handle_display_set_command(app: &mut App, trimmed: &str) -> bool {
    if handle_basic_display_flags(app, trimmed)
        || handle_invisibles_and_gutter(app, trimmed)
        || handle_gui_appearance_options(app, trimmed)
        || handle_filetype_set(app, trimmed)
    {
        return true;
    }

    if matches!(trimmed, "set all" | "se all") {
        handle_set_all(app);
        return true;
    }

    false
}

/// 基本表示フラグ（`number`, `ro`/`readonly`, `ruler`, `wrap`, `relativenumber`）を処理します。
fn handle_basic_display_flags(app: &mut App, trimmed: &str) -> bool {
    let is_ja = app.is_ja();
    match trimmed {
        // --- 行番号表示切替 (:set number / :set nonumber / :set nu / :set nonu / :se nu / :se nonu) ---
        "number" | "set number" | "se number" | "nu" | "set nu" | "se nu" => {
            app.show_line_numbers = true;
            app.status_message = Some(
                crate::i18n::tr(
                    is_ja,
                    "行番号表示: ON (:set number)",
                    "Line numbers: ON (:set number)",
                )
                .to_string(),
            );
        }
        "nonumber" | "set nonumber" | "se nonumber" | "nonu" | "set nonu" | "se nonu" => {
            app.show_line_numbers = false;
            app.status_message = Some(
                crate::i18n::tr(
                    is_ja,
                    "行番号表示: OFF (:set nonumber)",
                    "Line numbers: OFF (:set nonumber)",
                )
                .to_string(),
            );
        }
        "number?" | "set number?" | "se number?" | "nu?" | "set nu?" | "se nu?" => {
            let state = if app.show_line_numbers {
                "number"
            } else {
                "nonumber"
            };
            let on_off = if app.show_line_numbers { "ON" } else { "OFF" };
            app.status_message = Some(if is_ja {
                format!("{state} (行番号表示: {on_off})")
            } else {
                format!("{state} (Line numbers: {on_off})")
            });
        }

        // --- 読み込み専用モード切替 (:set ro / :set noro / :set readonly / :set noreadonly) ---
        "ro" | "set ro" | "se ro" | "readonly" | "set readonly" | "se readonly" => {
            app.set_read_only(true);
            app.status_message = Some(
                crate::i18n::tr(
                    is_ja,
                    "🔒 読み込み専用モード: ON (:set ro / 解除は :set noro)",
                    "Read-only mode: ON (:set ro / :set noro to unlock)",
                )
                .to_string(),
            );
        }
        "noro" | "set noro" | "se noro" | "noreadonly" | "set noreadonly" | "se noreadonly" => {
            app.set_read_only(false);
            app.status_message = Some(
                crate::i18n::tr(
                    is_ja,
                    "読み込み専用モード: OFF（編集可能になりました）",
                    "Read-only mode: OFF (editable)",
                )
                .to_string(),
            );
        }
        "ro!" | "set ro!" | "se ro!" | "readonly!" | "set readonly!" | "se readonly!" => {
            let next = !app.is_read_only;
            app.set_read_only(next);
            app.status_message = Some(if next {
                crate::i18n::tr(
                    is_ja,
                    "🔒 読み込み専用モード: ON (:set ro)",
                    "Read-only mode: ON (:set ro)",
                )
                .to_string()
            } else {
                crate::i18n::tr(
                    is_ja,
                    "読み込み専用モード: OFF（編集可能）",
                    "Read-only mode: OFF (editable)",
                )
                .to_string()
            });
        }
        "ro?" | "set ro?" | "se ro?" | "readonly?" | "set readonly?" | "se readonly?" => {
            let state = if app.is_read_only {
                "readonly"
            } else {
                "noreadonly"
            };
            let on_off = if app.is_read_only { "ON" } else { "OFF" };
            app.status_message = Some(if is_ja {
                format!("{state} (読み込み専用モード: {on_off})")
            } else {
                format!("{state} (Read-only: {on_off})")
            });
        }

        // --- 桁ルーラー表示切替 (:set ruler / :set noruler / :se ru / :se noru) ---
        "ruler" | "set ruler" | "se ruler" | "ru" | "set ru" | "se ru" => {
            app.show_ruler = true;
            app.config.appearance.ruler = true;
            app.status_message = Some(
                crate::i18n::tr(
                    is_ja,
                    "桁ルーラー表示: ON (:set ruler)",
                    "Ruler: ON (:set ruler)",
                )
                .to_string(),
            );
        }
        "noruler" | "set noruler" | "se noruler" | "noru" | "set noru" | "se noru" => {
            app.show_ruler = false;
            app.config.appearance.ruler = false;
            app.status_message = Some(
                crate::i18n::tr(
                    is_ja,
                    "桁ルーラー表示: OFF (:set noruler)",
                    "Ruler: OFF (:set noruler)",
                )
                .to_string(),
            );
        }
        "ruler!" | "set ruler!" | "se ruler!" | "ru!" | "set ru!" | "se ru!" => {
            app.show_ruler = !app.show_ruler;
            app.config.appearance.ruler = app.show_ruler;
            let on_off = if app.show_ruler { "ON" } else { "OFF" };
            app.status_message = Some(if is_ja {
                format!("桁ルーラー表示: {on_off}")
            } else {
                format!("Ruler: {on_off}")
            });
        }
        "ruler?" | "set ruler?" | "se ruler?" | "ru?" | "set ru?" | "se ru?" => {
            let state = if app.show_ruler { "ruler" } else { "noruler" };
            let on_off = if app.show_ruler { "ON" } else { "OFF" };
            app.status_message = Some(if is_ja {
                format!("{state} (桁ルーラー表示: {on_off})")
            } else {
                format!("{state} (Ruler: {on_off})")
            });
        }

        // --- テキスト折り返し切替 (:set wrap / :set nowrap / :se wrap / :se nowrap) ---
        "wrap" | "set wrap" | "se wrap" => {
            app.wrap = true;
            app.scroll.1 = 0;
            app.status_message = Some(
                crate::i18n::tr(
                    is_ja,
                    "テキスト折り返し: ON (:set wrap)",
                    "Wrap: ON (:set wrap)",
                )
                .to_string(),
            );
        }
        "nowrap" | "set nowrap" | "se nowrap" => {
            app.wrap = false;
            app.status_message = Some(
                crate::i18n::tr(
                    is_ja,
                    "テキスト折り返し: OFF (:set nowrap)",
                    "Wrap: OFF (:set nowrap)",
                )
                .to_string(),
            );
        }
        "wrap?" | "set wrap?" | "se wrap?" => {
            let state = if app.wrap { "wrap" } else { "nowrap" };
            let on_off = if app.wrap { "ON" } else { "OFF" };
            app.status_message = Some(if is_ja {
                format!("{state} (テキスト折り返し: {on_off})")
            } else {
                format!("{state} (Wrap: {on_off})")
            });
        }

        // --- 相対行番号表示切替 (:set relativenumber / :set norelativenumber / :set rnu / :set nornu / :se rnu / :se nornu) ---
        "relativenumber" | "set relativenumber" | "se relativenumber" | "rnu" | "set rnu"
        | "se rnu" => {
            app.relative_number = true;
            app.status_message = Some(
                crate::i18n::tr(
                    is_ja,
                    "相対行番号表示: ON (:set relativenumber)",
                    "Relative numbers: ON (:set relativenumber)",
                )
                .to_string(),
            );
        }
        "norelativenumber"
        | "set norelativenumber"
        | "se norelativenumber"
        | "nornu"
        | "set nornu"
        | "se nornu" => {
            app.relative_number = false;
            app.status_message = Some(
                crate::i18n::tr(
                    is_ja,
                    "相対行番号表示: OFF (:set norelativenumber)",
                    "Relative numbers: OFF (:set norelativenumber)",
                )
                .to_string(),
            );
        }
        "relativenumber?"
        | "set relativenumber?"
        | "se relativenumber?"
        | "rnu?"
        | "set rnu?"
        | "se rnu?" => {
            let state = if app.relative_number {
                "relativenumber"
            } else {
                "norelativenumber"
            };
            let on_off = if app.relative_number { "ON" } else { "OFF" };
            app.status_message = Some(if is_ja {
                format!("{state} (相対行番号表示: {on_off})")
            } else {
                format!("{state} (Relative numbers: {on_off})")
            });
        }

        _ => return false,
    }
    true
}

/// 不可視文字表示・記号設定および変更行ガター強調（`list`, `listchars`/`lcs`, `gutter`）を処理します。
fn handle_invisibles_and_gutter(app: &mut App, trimmed: &str) -> bool {
    let is_ja = app.is_ja();
    match trimmed {
        // --- 不可視文字可視化 (:set list / :set nolist / :se list / :se nolist / :list / :nolist / :set list?) ---
        "list" | "set list" | "se list" => {
            app.list_chars_config.enabled = true;
            app.status_message = Some(
                crate::i18n::tr(
                    is_ja,
                    "不可視文字表示 (全角スペース□ / タブ▸--- / 改行$): ON",
                    "Invisible chars: ON (:set list)",
                )
                .to_string(),
            );
        }
        "nolist" | "set nolist" | "se nolist" => {
            app.list_chars_config.enabled = false;
            app.status_message = Some(
                crate::i18n::tr(is_ja, "不可視文字表示: OFF", "Invisible chars: OFF").to_string(),
            );
        }
        "list?" | "set list?" | "se list?" => {
            let state = if app.list_chars_config.enabled {
                "list"
            } else {
                "nolist"
            };
            let on_off = if app.list_chars_config.enabled {
                "ON"
            } else {
                "OFF"
            };
            app.status_message = Some(if is_ja {
                format!("{state} (不可視文字表示: {on_off})")
            } else {
                format!("{state} (Invisible chars: {on_off})")
            });
        }

        // --- 不可視文字記号設定 (:set listchars=... / :set lcs=... / :set listchars? / :set lcs?) ---
        "listchars?" | "set listchars?" | "se listchars?" | "lcs?" | "set lcs?" | "se lcs?" => {
            app.status_message = Some(format!(
                "listchars=zenkaku:{},tab:{},space:{},eol:{}",
                app.list_chars_config.zenkaku_space,
                app.config.invisibles.tab,
                app.list_chars_config.space,
                app.list_chars_config.eol
            ));
        }
        _ if trimmed.starts_with("set listchars=")
            || trimmed.starts_with("se listchars=")
            || trimmed.starts_with("set lcs=")
            || trimmed.starts_with("se lcs=") =>
        {
            let val = trimmed
                .strip_prefix("set listchars=")
                .or_else(|| trimmed.strip_prefix("se listchars="))
                .or_else(|| trimmed.strip_prefix("set lcs="))
                .or_else(|| trimmed.strip_prefix("se lcs="))
                .unwrap_or("")
                .trim();
            for part in val.split(',') {
                if let Some((k, v)) = part.split_once(':') {
                    match k.trim() {
                        "tab" => {
                            app.config.invisibles.tab = v.to_string();
                            let mut tc = v.chars();
                            let head = tc.next().unwrap_or('▸');
                            let fill = tc.next().unwrap_or('-');
                            app.list_chars_config.tab = (head, fill);
                        }
                        "zenkaku" => {
                            app.config.invisibles.zenkaku_space = v.to_string();
                            app.list_chars_config.zenkaku_space = v.to_string().into();
                        }
                        "space" => {
                            if let Some(ch) = v.chars().next() {
                                app.config.invisibles.space = ch;
                                app.list_chars_config.space = ch;
                            }
                        }
                        "eol" => {
                            if let Some(ch) = v.chars().next() {
                                app.config.invisibles.eol = ch;
                                app.list_chars_config.eol = ch;
                            }
                        }
                        _ => {}
                    }
                }
            }
            app.status_message = Some(if is_ja {
                format!("不可視文字記号 (listchars) を設定しました: {val}")
            } else {
                format!("Set listchars: {val}")
            });
        }

        // --- 変更行ガター強調 (:set gutter / :set nogutter / :se gutter / :se nogutter / :gutter / :nogutter / :set gutter?) ---
        "gutter" | "set gutter" | "se gutter" => {
            app.change_tracker.enabled = true;
            app.status_message = Some(
                crate::i18n::tr(
                    is_ja,
                    "変更行ガター強調表示 (黄:未保存, 緑:保存済): ON",
                    "Change gutter markers: ON",
                )
                .to_string(),
            );
        }
        "nogutter" | "set nogutter" | "se nogutter" => {
            app.change_tracker.enabled = false;
            app.status_message = Some(
                crate::i18n::tr(
                    is_ja,
                    "変更行ガター強調表示: OFF",
                    "Change gutter markers: OFF",
                )
                .to_string(),
            );
        }
        "gutter?" | "set gutter?" | "se gutter?" => {
            let state = if app.change_tracker.enabled {
                "gutter"
            } else {
                "nogutter"
            };
            let on_off = if app.change_tracker.enabled {
                "ON"
            } else {
                "OFF"
            };
            app.status_message = Some(if is_ja {
                format!("{state} (変更行ガター強調: {on_off})")
            } else {
                format!("{state} (Gutter markers: {on_off})")
            });
        }

        _ => return false,
    }
    true
}

/// GUI 外観オプション（`minimap`, `particles`, `bg`/`background`, `cursor_shape`, `cursor_radius`）を処理します。
fn handle_gui_appearance_options(app: &mut App, trimmed: &str) -> bool {
    let is_ja = app.is_ja();
    match trimmed {
        // --- ミニマップ表示切替 (:set minimap / :set nominimap / :set minimap? / :se minimap / :minimap) ---
        "minimap" | "set minimap!" | "se minimap!" | "set invminimap" | "se invminimap" => {
            app.config.appearance.gui.show_minimap = !app.config.appearance.gui.show_minimap;
            let state = if app.config.appearance.gui.show_minimap {
                "ON"
            } else {
                "OFF"
            };
            app.status_message = Some(if is_ja {
                format!("ミニマップ表示: {state}")
            } else {
                format!("Minimap: {state}")
            });
        }
        "set minimap" | "se minimap" => {
            app.config.appearance.gui.show_minimap = true;
            app.status_message = Some(
                crate::i18n::tr(
                    is_ja,
                    "ミニマップ表示: ON (:set minimap)",
                    "Minimap: ON (:set minimap)",
                )
                .to_string(),
            );
        }
        "nominimap" | "set nominimap" | "se nominimap" => {
            app.config.appearance.gui.show_minimap = false;
            app.status_message = Some(
                crate::i18n::tr(
                    is_ja,
                    "ミニマップ表示: OFF (:set nominimap)",
                    "Minimap: OFF (:set nominimap)",
                )
                .to_string(),
            );
        }
        "minimap?" | "set minimap?" | "se minimap?" => {
            let state = if app.config.appearance.gui.show_minimap {
                "minimap"
            } else {
                "nominimap"
            };
            let on_off = if app.config.appearance.gui.show_minimap {
                "ON"
            } else {
                "OFF"
            };
            app.status_message = Some(if is_ja {
                format!("{state} (ミニマップ表示: {on_off})")
            } else {
                format!("{state} (Minimap: {on_off})")
            });
        }

        // --- 文字削除重力落下アニメーション切替 (:set particles / :set noparticles / :set particles?) ---
        "particles" | "set particles" | "se particles" => {
            app.config.appearance.gui.enable_gravity_drop = true;
            app.status_message = Some(
                crate::i18n::tr(
                    is_ja,
                    "文字削除重力落下アニメーション: ON (:set particles)",
                    "Delete particles: ON (:set particles)",
                )
                .to_string(),
            );
        }
        "noparticles" | "set noparticles" | "se noparticles" => {
            app.config.appearance.gui.enable_gravity_drop = false;
            app.status_message = Some(
                crate::i18n::tr(
                    is_ja,
                    "文字削除重力落下アニメーション: OFF (:set noparticles)",
                    "Delete particles: OFF (:set noparticles)",
                )
                .to_string(),
            );
        }
        "particles?" | "set particles?" | "se particles?" => {
            let state = if app.config.appearance.gui.enable_gravity_drop {
                "particles"
            } else {
                "noparticles"
            };
            let on_off = if app.config.appearance.gui.enable_gravity_drop {
                "ON"
            } else {
                "OFF"
            };
            app.status_message = Some(if is_ja {
                format!("{state} (重力落下アニメーション: {on_off})")
            } else {
                format!("{state} (Delete particles: {on_off})")
            });
        }

        // --- 背景明暗切替 (:set bg=dark / :set bg=light / :set background=dark / :set bg?) ---
        "bg?" | "set bg?" | "se bg?" | "background?" | "set background?" | "se background?" => {
            let current_is_light = app.config.appearance.theme.to_lowercase().contains("light");
            let bg_name = if current_is_light { "light" } else { "dark" };
            app.status_message = Some(format!(
                "background={bg_name} ({})",
                app.config.appearance.theme
            ));
        }
        "set bg=dark" | "se bg=dark" | "set background=dark" | "se background=dark" => {
            app.config.appearance.theme = "tokyo-night".to_string();
            app.active_theme = crate::theme::Theme::load_by_name("tokyo-night");
            app.status_message = Some(
                crate::i18n::tr(
                    is_ja,
                    "背景明暗を設定しました: dark (tokyo-night)",
                    "Background: dark (tokyo-night)",
                )
                .to_string(),
            );
        }
        "set bg=light" | "se bg=light" | "set background=light" | "se background=light" => {
            app.config.appearance.theme = "vivivi-light".to_string();
            app.active_theme = crate::theme::Theme::load_by_name("vivivi-light");
            app.status_message = Some(
                crate::i18n::tr(
                    is_ja,
                    "背景明暗を設定しました: light (vivivi-light)",
                    "Background: light (vivivi-light)",
                )
                .to_string(),
            );
        }

        // --- カーソル形状・角丸設定 (:set cursor_shape=<auto|block|beam|underline> / :set guicursor=... / :set cursor_radius=<px>) ---
        "cursor_shape?" | "set cursor_shape?" | "se cursor_shape?" | "guicursor?"
        | "set guicursor?" | "se guicursor?" => {
            app.status_message = Some(format!(
                "cursor_shape={} ({}) / cursor_radius={:.1}px",
                app.config.appearance.gui.cursor_shape.as_str(),
                app.config.appearance.gui.cursor_shape.label_for(is_ja),
                app.config.appearance.gui.cursor_corner_radius,
            ));
        }
        _ if trimmed.starts_with("set cursor_shape=")
            || trimmed.starts_with("se cursor_shape=")
            || trimmed.starts_with("set guicursor=")
            || trimmed.starts_with("se guicursor=")
            || trimmed.starts_with("set cs=")
            || trimmed.starts_with("se cs=") =>
        {
            let val = trimmed.split_once('=').map(|(_, v)| v.trim()).unwrap_or("");
            if let Some(shape) = crate::config::CursorShape::parse(val) {
                app.config.appearance.gui.cursor_shape = shape;
                app.status_message = Some(if is_ja {
                    format!(
                        "カーソル形状を設定しました: {} ({})",
                        shape.as_str(),
                        shape.label_for(true)
                    )
                } else {
                    format!(
                        "Cursor shape: {} ({})",
                        shape.as_str(),
                        shape.label_for(false)
                    )
                });
            } else {
                app.status_message = Some(if is_ja {
                    format!(
                        "未対応のカーソル形状です: {val} (指定可能: auto, block, beam, underline)"
                    )
                } else {
                    format!("Unknown cursor shape: {val} (valid: auto, block, beam, underline)")
                });
            }
        }
        "cursor_radius?" | "set cursor_radius?" | "se cursor_radius?" => {
            app.status_message = Some(if is_ja {
                format!(
                    "cursor_radius={:.1}px (0.0 で直角)",
                    app.config.appearance.gui.cursor_corner_radius
                )
            } else {
                format!(
                    "cursor_radius={:.1}px (0.0 = sharp)",
                    app.config.appearance.gui.cursor_corner_radius
                )
            });
        }
        _ if trimmed.starts_with("set cursor_radius=")
            || trimmed.starts_with("se cursor_radius=") =>
        {
            let val = trimmed.split_once('=').map(|(_, v)| v.trim()).unwrap_or("");
            if let Ok(radius) = val.parse::<f32>() {
                let clamped = radius.clamp(0.0, 8.0);
                app.config.appearance.gui.cursor_corner_radius = clamped;
                app.status_message = Some(if is_ja {
                    format!(
                        "カーソル角丸を設定しました: {clamped:.1}px{}",
                        if clamped == 0.0 { " (直角)" } else { "" }
                    )
                } else {
                    format!(
                        "Cursor radius: {clamped:.1}px{}",
                        if clamped == 0.0 { " (sharp)" } else { "" }
                    )
                });
            } else {
                app.status_message = Some(if is_ja {
                    format!("無効なカーソル角丸値です: {val} (0.0〜8.0 の数値を指定)")
                } else {
                    format!("Invalid cursor radius: {val} (expected 0.0-8.0)")
                });
            }
        }

        _ => return false,
    }
    true
}

/// 現在の全主要設定をステータスラインへ一覧表示します（`:set all` / `:se all`）。
fn handle_set_all(app: &mut App) {
    let nu = if app.show_line_numbers {
        "number"
    } else {
        "nonumber"
    };
    let rnu = if app.relative_number {
        "relativenumber"
    } else {
        "norelativenumber"
    };
    let wr = if app.wrap { "wrap" } else { "nowrap" };
    let mm = if app.config.appearance.gui.show_minimap {
        "minimap"
    } else {
        "nominimap"
    };
    let pt = if app.config.appearance.gui.enable_gravity_drop {
        "particles"
    } else {
        "noparticles"
    };
    let lc = if app.list_chars_config.enabled {
        "list"
    } else {
        "nolist"
    };
    let gt = if app.change_tracker.enabled {
        "gutter"
    } else {
        "nogutter"
    };
    let ic = if app.config.editing.ignorecase {
        "ic"
    } else {
        "noic"
    };
    let sc = if app.config.editing.smartcase {
        "sc"
    } else {
        "nosc"
    };
    app.status_message = Some(format!(
        "{nu} {rnu} {wr} ts={} {lc} {gt} {mm} {pt} {ic} {sc} theme={} fenc={} ff={}",
        app.tab_width,
        app.config.appearance.theme,
        app.encoding.name(),
        app.newline.name()
    ));
}

/// 言語構文・ファイルタイプ切替（`:set ft=<lang>` / `:set filetype=<lang>` / `ft?`）を処理します。
fn handle_filetype_set(app: &mut App, trimmed: &str) -> bool {
    let is_ja = app.is_ja();
    match trimmed {
        "set ft?" | "se ft?" | "set filetype?" | "se filetype?" | "ft?" => {
            app.status_message = Some(if is_ja {
                format!("現在のファイルタイプ (filetype): {:?}", app.syntax_lang)
            } else {
                format!("filetype={:?}", app.syntax_lang)
            });
        }
        _ if trimmed.starts_with("set ft=")
            || trimmed.starts_with("se ft=")
            || trimmed.starts_with("set filetype=")
            || trimmed.starts_with("se filetype=") =>
        {
            let lang_str = trimmed
                .strip_prefix("set ft=")
                .or_else(|| trimmed.strip_prefix("se ft="))
                .or_else(|| trimmed.strip_prefix("set filetype="))
                .or_else(|| trimmed.strip_prefix("se filetype="))
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase();
            app.syntax_lang = match lang_str.as_str() {
                "rs" | "rust" => vivivi_modes::SyntaxLang::Rust,
                "md" | "markdown" => vivivi_modes::SyntaxLang::Markdown,
                "py" | "python" => vivivi_modes::SyntaxLang::Python,
                "c" | "cpp" | "cxx" | "cc" | "h" | "hpp" => vivivi_modes::SyntaxLang::Cpp,
                "js" | "ts" | "jsx" | "tsx" | "javascript" | "typescript" => {
                    vivivi_modes::SyntaxLang::JavaScript
                }
                "json" => vivivi_modes::SyntaxLang::Json,
                "sql" => vivivi_modes::SyntaxLang::Sql,
                "plsql" | "pls" | "plb" | "pks" | "pkb" => vivivi_modes::SyntaxLang::PlSql,
                "java" => vivivi_modes::SyntaxLang::Java,
                "html" | "htm" => vivivi_modes::SyntaxLang::Html,
                "sh" | "bash" | "zsh" => vivivi_modes::SyntaxLang::Bash,
                "go" => vivivi_modes::SyntaxLang::Go,
                "rb" | "ruby" => vivivi_modes::SyntaxLang::Ruby,
                "toml" => vivivi_modes::SyntaxLang::Toml,
                "ps1" | "psm1" | "psd1" | "powershell" => vivivi_modes::SyntaxLang::PowerShell,
                "yaml" | "yml" => vivivi_modes::SyntaxLang::Yaml,
                "xml" | "svg" | "xsd" | "xsl" => vivivi_modes::SyntaxLang::Xml,
                "bat" | "cmd" | "batch" => vivivi_modes::SyntaxLang::Batch,
                "hosts" => vivivi_modes::SyntaxLang::Hosts,
                "cron" | "crontab" => vivivi_modes::SyntaxLang::Cron,
                _ => vivivi_modes::SyntaxLang::PlainText,
            };
            app.reinit_treesitter();
            app.refresh_outline();
            app.status_message = Some(if is_ja {
                format!("ファイルタイプを設定しました: {:?}", app.syntax_lang)
            } else {
                format!("Set filetype: {:?}", app.syntax_lang)
            });
        }
        _ => return false,
    }
    true
}
