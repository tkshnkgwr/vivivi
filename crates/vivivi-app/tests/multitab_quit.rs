//! 複数タブ時の終了系 Ex コマンド（`:q` / `:q!` / `:qa` / `:qa!`）の分離仕様統合テスト。
//!
//! 複数タブを開いている状態でのカレントタブ終了（`:q`, `:q!`）と
//! 全タブ終了（`:qa`, `:qa!`）および未保存バッファに対する E37 保護を検証します。

use vivivi_app::{App, AppKeyEvent, KeyCode, KeyModifiers, handle_key_event};
use vivivi_core::{CharEncoding, NewlineType};

/// カレントバッファに1文字追記して未保存状態にするヘルパー。
fn make_current_tab_modified(app: &mut App) {
    handle_key_event(app, AppKeyEvent::char('A').into_key_event());
    handle_key_event(app, AppKeyEvent::char('!').into_key_event());
    handle_key_event(
        app,
        AppKeyEvent::new(KeyCode::Esc, KeyModifiers::NONE).into_key_event(),
    );
}

/// 2タブ時は `:q` でカレントタブのみ閉じられ、残り1タブ時の `:q` でアプリ終了することを検証。
#[test]
fn test_multitab_q_closes_only_current_tab_then_quits_on_last_tab() {
    let mut app = App::new("tab1", None, CharEncoding::Utf8, NewlineType::Lf);
    app.execute_ex("tabnew");
    assert_eq!(app.tabs.len(), 2);
    assert!(!app.should_quit);

    // 2タブ開いている状態で :q -> カレントタブのみ閉じられ、終了しない
    app.execute_ex("q");
    assert!(!app.should_quit);
    assert_eq!(app.tabs.len(), 1);

    // 残り1タブの状態で :q -> アプリ終了フラグが立つ
    app.execute_ex("q");
    assert!(app.should_quit);
}

/// 2タブ時にカレントタブが未保存の場合、`:q` は E37 で中断され `:q!` でカレントタブのみ強制的に閉じることを検証。
#[test]
fn test_multitab_q_blocks_on_unsaved_and_q_bang_closes_current_tab_only() {
    let mut app = App::new("tab1", None, CharEncoding::Utf8, NewlineType::Lf);
    app.execute_ex("tabnew");
    assert_eq!(app.tabs.len(), 2);

    // カレントタブ（2タブ目）を未保存状態にする
    make_current_tab_modified(&mut app);

    // :q は E37 で中断され、タブ数・終了フラグともに変化しない
    app.execute_ex("q");
    assert!(!app.should_quit);
    assert_eq!(app.tabs.len(), 2);
    assert!(
        app.status_message
            .as_deref()
            .is_some_and(|msg| msg.contains("E37")),
        "未保存タブでの :q は E37 を表示するべき: {:?}",
        app.status_message
    );

    // :q! でカレントタブのみ強制的に閉じられ、残り1タブで継続する
    app.execute_ex("q!");
    assert!(!app.should_quit);
    assert_eq!(app.tabs.len(), 1);
}

/// 2タブ時の `:qa`（未保存保護あり）と `:qa!`（強制全終了）の動作を検証。
#[test]
fn test_multitab_qa_and_qa_bang_behavior() {
    // 1. 全タブ未変更なら :qa で即座に終了する
    let mut clean_app = App::new("tab1", None, CharEncoding::Utf8, NewlineType::Lf);
    clean_app.execute_ex("tabnew");
    assert_eq!(clean_app.tabs.len(), 2);

    clean_app.execute_ex("qa");
    assert!(clean_app.should_quit);

    // 2. いずれかのタブに未保存変更があれば :qa は E37 で中断され、:qa! で強制終了する
    let mut dirty_app = App::new("tab1", None, CharEncoding::Utf8, NewlineType::Lf);
    dirty_app.execute_ex("tabnew");
    make_current_tab_modified(&mut dirty_app);
    // 非カレントタブ側に未保存変更が残る状態も検証するためタブ1へ切り替え
    dirty_app.execute_ex("tabp");
    assert_eq!(dirty_app.active_tab, 0);

    dirty_app.execute_ex("qa");
    assert!(!dirty_app.should_quit);
    assert_eq!(dirty_app.tabs.len(), 2);
    assert!(
        dirty_app
            .status_message
            .as_deref()
            .is_some_and(|msg| msg.contains("E37")),
        "未保存タブ存在時の :qa は E37 を表示するべき: {:?}",
        dirty_app.status_message
    );

    dirty_app.execute_ex("qa!");
    assert!(dirty_app.should_quit);
}
