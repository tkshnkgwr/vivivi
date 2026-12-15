//! `vivivi-gui` デスクトップ GUI アプリケーションのエントリポイント。
//!
//! コマンドライン引数で指定されたファイルがあればエンコーディングと改行コードを自動判別して読み込み、
//! `eframe` ネイティブウィンドウ（Tokyo Night テーマ ＆ PlemolJP 優先フォント設定）を起動します。

#![windows_subsystem = "windows"]

use eframe::NativeOptions;
use std::path::PathBuf;
use vivivi_app::App;
use vivivi_core::{CharEncoding, NewlineType};
use vivivi_gui::{ViviviGuiApp, fonts, theme};

/// 公式アプリアイコン（256x256 raw RGBA）
const ICON_RGBA_256: &[u8] = include_bytes!("../../../assets/icons/icon_256.rgba");

fn main() -> eframe::Result {
    // GUI・TUI 共通のパニックログ自動保存フックを最優先で設定（windows_subsystem での無言終了対策）
    vivivi_app::panic_log::install_panic_hook("GUI");

    // 前回アップデート時に残存した旧バイナリ (*.old) を自動消去
    let update_log_path = vivivi_app::panic_log::default_log_dir().join("update.log");
    moult_update::cleanup_old_binaries_with_log(Some(&update_log_path));

    // コマンドライン引数から開くファイルパスを取得
    let args: Vec<String> = std::env::args().collect();
    if args
        .iter()
        .skip(1)
        .any(|a| a == "--version" || a == "-V" || a == "-v")
    {
        println!("vivivi-gui {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if args.iter().skip(1).any(|a| a == "--help" || a == "-h") {
        println!(
            "vivivi-gui {} - OpenViVi reconstructed in Rust (Desktop GUI Edition)\n\n\
            Usage: vivivi-gui [OPTIONS] [FILE...]\n\n\
            Options:\n  \
              -R, --readonly   読み込み専用モード (Read-Only) で開く\n  \
              -h, --help       このヘルプメッセージを表示\n  \
              -V, --version    バージョン情報を表示",
            env!("CARGO_PKG_VERSION")
        );
        return Ok(());
    }
    let raw_path_args: Vec<PathBuf> = args
        .iter()
        .skip(1)
        .filter(|a| !a.starts_with('-'))
        .map(PathBuf::from)
        .collect();
    let initial_folder_opt: Option<PathBuf> = raw_path_args.iter().find(|p| p.is_dir()).cloned();
    let file_args: Vec<PathBuf> = raw_path_args.into_iter().filter(|p| !p.is_dir()).collect();

    let (initial_text, file_path_opt, encoding, newline) = if let Some(path) = file_args.first() {
        if path.is_file() {
            match std::fs::read(path) {
                Ok(bytes) => {
                    let (decoded_text, enc, nl) = vivivi_core::encoding::decode_bytes(&bytes);
                    (decoded_text, Some(path.clone()), enc, nl)
                }
                Err(_) => (
                    String::new(),
                    Some(path.clone()),
                    CharEncoding::Utf8,
                    NewlineType::Lf,
                ),
            }
        } else {
            (
                String::new(),
                Some(path.clone()),
                CharEncoding::Utf8,
                NewlineType::Lf,
            )
        }
    } else {
        (String::new(), None, CharEncoding::Utf8, NewlineType::Lf)
    };

    let force_readonly = args.iter().skip(1).any(|a| a == "-R" || a == "--readonly");
    let mut core_app = App::new(&initial_text, file_path_opt, encoding, newline);
    if force_readonly {
        core_app.set_read_only(true);
    }
    if file_args.len() > 1 {
        for path in file_args.iter().skip(1) {
            core_app.new_tab(Some(path.clone()));
            if force_readonly {
                core_app.set_read_only(true);
            }
        }
        core_app.switch_tab_1based(1);
    }
    if force_readonly {
        core_app.status_message =
            Some("🔒 [RO] 読み込み専用モード (-R) で開きました（解除: :set noro）".to_string());
    }

    // ウィンドウ表示状態を読み込み、マルチモニタ切断等の画面外脱出安全ガードを適用
    let window_state = vivivi_gui::WindowState::load_and_validate();

    let icon_data = egui::IconData {
        rgba: ICON_RGBA_256.to_vec(),
        width: 256,
        height: 256,
    };

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([window_state.width, window_state.height])
        .with_min_inner_size([
            vivivi_gui::window_state::MIN_WINDOW_WIDTH,
            vivivi_gui::window_state::MIN_WINDOW_HEIGHT,
        ])
        .with_active(true)
        .with_drag_and_drop(true)
        .with_icon(icon_data)
        .with_title("vivivi");

    if window_state.custom_position {
        viewport = viewport.with_position([window_state.x, window_state.y]);
    }
    if window_state.is_maximized {
        viewport = viewport.with_maximized(true);
    }

    let native_options = NativeOptions {
        viewport,
        ..Default::default()
    };

    let result = eframe::run_native(
        "vivivi",
        native_options,
        Box::new(move |cc| {
            // スタイルとフォントの初期化
            let theme = vivivi_app::theme::Theme::load_by_name(&core_app.config.appearance.theme);
            theme::apply_theme(&cc.egui_ctx, &theme);
            fonts::setup_fonts(&cc.egui_ctx);

            let mut app = ViviviGuiApp::new(core_app, cc);
            app.active_theme = theme;
            app.window_state = window_state;
            if let Some(dir) = initial_folder_opt {
                app.open_folder_path(dir);
            }
            Ok(Box::new(app))
        }),
    );

    if let Err(ref err) = result {
        let _ = vivivi_app::panic_log::record_fatal_error("GUI", &err.to_string());
    }
    result
}
