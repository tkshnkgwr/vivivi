//! vivivi: OpenViVi を現代的な Rust で再構築した高機能・日本語対応テキストエディタ。
//!
//! Vi/Vim の操作体系を基盤とし、全角文字を崩さない罫線描画、インラインCSV/TSV整列、
//! Migemo ローマ字日本語検索、アウトライン表示、画面分割、永続Undoなどをターミナル上で提供します。

use vivivi_app::tui;

use std::env;
use std::path::PathBuf;

use tui::App;
use vivivi_core::{CharEncoding, CursorPosition, NewlineType, TextBuffer};
use vivivi_modes::{BoxAlignment, CsvMode, KeisenDirection, KeisenMode};
use vivivi_vi::ViEngine;

/// アプリケーションのエントリポイント。
///
/// コマンドライン引数をパースし、指定されたファイル（または新規バッファ）を開いて
/// TUI セッションを開始します。`--demo` フラグが指定された場合は簡易コンソールデモを実行します。
///
/// # Errors
/// ターミナルの初期化失敗やファイル読み込みエラーが発生した場合に [`anyhow::Error`] を返します。
fn main() -> anyhow::Result<()> {
    // GUI・TUI 共通のパニックログ自動保存フックを最優先で設定
    vivivi_app::panic_log::install_panic_hook("TUI");

    // 前回アップデート時に残存した旧バイナリ (*.old) を自動消去
    let update_log_path = vivivi_app::panic_log::default_log_dir().join("update.log");
    moult_update::cleanup_old_binaries_with_log(Some(&update_log_path));

    let args: Vec<String> = env::args().collect();

    // --version / -V / -v フラグが渡された場合はバージョンを表示して終了
    if args
        .iter()
        .skip(1)
        .any(|a| a == "--version" || a == "-V" || a == "-v")
    {
        println!("vivivi {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    // --help / -h フラグが渡された場合はヘルプを表示して終了
    if args.iter().skip(1).any(|a| a == "--help" || a == "-h") {
        println!(
            "vivivi {} - OpenViVi reconstructed in Rust (TUI Edition)\n\n\
            Usage: vivivi [OPTIONS] [FILE...]\n\n\
            Options:\n  \
              -R, --readonly   読み込み専用モード (Read-Only) で開く\n  \
              -d, --demo       非対話コンソールデモを実行\n  \
              -h, --help       このヘルプメッセージを表示\n  \
              -V, --version    バージョン情報を表示",
            env!("CARGO_PKG_VERSION")
        );
        return Ok(());
    }

    // --demo フラグが渡された場合はコンソールデモを実行
    if args.iter().skip(1).any(|a| a == "--demo" || a == "-d") {
        run_console_demo();
        return Ok(());
    }

    // 引数から開くファイルパス一覧を取得（複数指定時は各ファイルをタブで開く）
    let file_args: Vec<PathBuf> = args
        .iter()
        .skip(1)
        .filter(|a| !a.starts_with('-'))
        .map(PathBuf::from)
        .collect();
    let (initial_text, file_path, encoding, newline) = if let Some(path) = file_args.first() {
        if path.exists() {
            let bytes = std::fs::read(path)?;
            let (content, enc, nl) = vivivi_core::decode_bytes(&bytes);
            (content, Some(path.clone()), enc, nl)
        } else {
            (
                String::new(),
                Some(path.clone()),
                CharEncoding::Utf8,
                NewlineType::default(),
            )
        }
    } else {
        let welcome = "=== vivivi: OpenViVi reconstructed in Rust ===\n\n\
            * Vi基本操作: h,j,k,l (移動), i (挿入), Esc (ノーマル), :w (保存), :q (終了)\n\
            * 対応括弧ジャンプ: % (カーソル位置の括弧へ即座にジャンプ)\n\
            * 罫線モード: Shift+F5 で切替 (Ctrl+矢印で描画、Shift+矢印で消去)\n\
            * CSVモード: csv/tsvファイルを開くと自動整列ビューが有効化されます\n\
            * 文字コード/改行: UTF-8, Shift_JIS, EUC-JP / CRLF, LF 自動判別\n\n\
            編集を開始するには 'i' を押してください。";
        (
            welcome.to_string(),
            None,
            CharEncoding::Utf8,
            NewlineType::Lf,
        )
    };

    let force_readonly = args.iter().skip(1).any(|a| a == "-R" || a == "--readonly");
    let mut app = App::new(&initial_text, file_path, encoding, newline);
    if force_readonly {
        app.set_read_only(true);
    }
    if file_args.len() > 1 {
        for path in file_args.iter().skip(1) {
            app.new_tab(Some(path.clone()));
            if force_readonly {
                app.set_read_only(true);
            }
        }
        app.switch_tab_1based(1);
    }
    if force_readonly {
        app.status_message =
            Some("🔒 [RO] 読み込み専用モード (-R) で開きました（解除: :set noro）".to_string());
    }
    if let Err(err) = tui::run(app) {
        let _ = vivivi_app::panic_log::record_fatal_error("TUI", &format!("{err:#}"));
        return Err(err);
    }
    Ok(())
}

/// 非対話型の動作確認コンソールデモ
fn run_console_demo() {
    println!("=== vivivi: OpenViVi reconstructed in Rust (Console Demo) ===");
    let mut buf = TextBuffer::from_text("Hello, vivivi!\nWelcome to OpenViVi reimplementation.");
    let mut vi = ViEngine::new();
    let csv = CsvMode::default();
    let keisen = KeisenMode::default();

    println!("Lines: {}", buf.line_count());
    println!("Initial text:\n{}", buf);

    // Undo/Redo と GapBuffer の統合動作テスト
    buf.open_undo_block();
    let pos = buf.cursor_to_position(CursorPosition::new(0, 14));
    buf.insert_text(pos, " [Rust Edition]");
    buf.close_undo_block();

    println!("\nAfter insertion:\n{}", buf);
    println!("Is modified: {}", buf.is_modified());

    buf.undo();
    println!("\nAfter undo:\n{}", buf);
    println!("Is modified: {}", buf.is_modified());

    buf.redo();
    println!("\nAfter redo:\n{}", buf);

    println!("\nVi Mode: {}", vi.mode().name());
    println!("CSV Mode options: {:?}", csv.options);
    println!("Keisen Mode active: {}", keisen.is_active);

    vi.feed_char('i');
    println!("After 'i' key, Mode: {}", vi.mode().name());
    vi.feed_char('\x1b');
    println!("After Escape key, Mode: {}", vi.mode().name());

    // --- フェーズ 2: 罫線モードのデモ ---
    println!("\n=== Phase 2 Demo: Keisen Mode ===");
    let mut keisen_buf = TextBuffer::new();
    let mut keisen_cur = CursorPosition::new(0, 0);
    keisen.step(
        &mut keisen_buf,
        &mut keisen_cur,
        KeisenDirection::Right,
        false,
    );
    keisen.step(
        &mut keisen_buf,
        &mut keisen_cur,
        KeisenDirection::Right,
        false,
    );
    keisen.step(
        &mut keisen_buf,
        &mut keisen_cur,
        KeisenDirection::Down,
        false,
    );
    println!("Drawn Keisen buffer:\n{}", keisen_buf);

    let mut box_buf = TextBuffer::from_text("│ hello     │");
    KeisenMode::align_box_text(&mut box_buf, 0, BoxAlignment::Center);
    println!("Centered box text: {}", box_buf);

    // --- フェーズ 2: インラインCSVモードのデモ ---
    println!("\n=== Phase 2 Demo: Inline CSV Mode ===");
    let mut csv_mgr = CsvMode::default();
    let sample_csv = ["id,name,score", "1,\"Alice Smith\",95", "2,\"Bob\",80"];
    csv_mgr.calculate_widths(sample_csv.iter().copied());
    println!("Column widths: {:?}", csv_mgr.column_widths);
    for (i, line) in sample_csv.iter().enumerate() {
        println!("Row {}: {}", i, csv_mgr.format_line(line, false));
    }
}
