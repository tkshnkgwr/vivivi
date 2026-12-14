//! 自動アップデート (`moult-update`) の未保存保護・通知同期に関する統合テスト。

use std::sync::atomic::Ordering;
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

#[test]
fn test_restart_blocked_when_current_or_other_tab_has_unsaved_changes() {
    let mut app = App::new("tab1", None, CharEncoding::Utf8, NewlineType::Lf);
    app.execute_ex("tabnew");
    make_current_tab_modified(&mut app);

    // 1. カレントタブに未保存変更があるとき :restart は E37 でブロックされる
    app.execute_ex("restart");
    assert!(
        app.status_message
            .as_deref()
            .is_some_and(|m| m.contains("E37")),
        "カレントタブ未保存時は E37 でブロックされるべき: {:?}",
        app.status_message
    );

    // 2. 別タブ（タブ1）に切り替えても、タブ2の未保存変更を検知して E37 でブロックされる
    app.execute_ex("tabp");
    assert_eq!(app.active_tab, 0);
    app.status_message = None;
    app.execute_ex("restart");
    assert!(
        app.status_message
            .as_deref()
            .is_some_and(|m| m.contains("E37")),
        "別タブ未保存時も E37 でブロックされるべき: {:?}",
        app.status_message
    );

    // 3. :restart! は未保存ガードを通過し、ステージング未準備メッセージまで到達する
    app.status_message = None;
    app.execute_ex("restart!");
    assert!(
        app.status_message
            .as_deref()
            .is_some_and(|m| m.contains("準備できていません")),
        ":restart! は未保存ガードをバイパスして適用処理へ進むべき: {:?}",
        app.status_message
    );
}

#[test]
fn test_poll_update_status_notifies_only_when_manual_or_ready() {
    let mut app = App::new("hello", None, CharEncoding::Utf8, NewlineType::Lf);
    let status_handle = app.update_manager.status_handle();

    // 1. 自動チェック時 (update_notify_enabled == false) の UpToDate / Failed は静かに無視
    *status_handle.lock().unwrap() = moult_update::UpdateStatus::UpToDate;
    assert!(app.poll_update_status());
    assert!(
        app.status_message.is_none(),
        "自動チェック時の UpToDate ではステータス通知を出さないべき"
    );

    *status_handle.lock().unwrap() = moult_update::UpdateStatus::Failed("offline".to_string());
    assert!(app.poll_update_status());
    assert!(
        app.status_message.is_none(),
        "自動チェック時の Failed ではステータス通知を出さないべき"
    );

    // 2. 手動確認時 (update_notify_enabled == true) の UpToDate は通知される
    app.update_notify_enabled.store(true, Ordering::Relaxed);
    *status_handle.lock().unwrap() = moult_update::UpdateStatus::UpToDate;
    assert!(app.poll_update_status());
    assert!(
        app.status_message
            .as_deref()
            .is_some_and(|m| m.contains("最新バージョンです")),
        "手動チェック時の UpToDate は通知されるべき: {:?}",
        app.status_message
    );
    assert!(!app.update_notify_enabled.load(Ordering::Relaxed));

    // 3. 手動確認／DL時の Failed はエラーメッセージが通知される
    app.update_notify_enabled.store(true, Ordering::Relaxed);
    *status_handle.lock().unwrap() =
        moult_update::UpdateStatus::Failed("checksum mismatch".to_string());
    assert!(app.poll_update_status());
    assert!(
        app.status_message
            .as_deref()
            .is_some_and(|m| m.contains("アップデートエラー") && m.contains("checksum mismatch")),
        "手動チェック／DL時の Failed はエラー通知されるべき: {:?}",
        app.status_message
    );
}

#[test]
fn test_collect_restart_args_and_skip_and_cancel_commands() {
    let temp_dir =
        std::env::temp_dir().join(format!("vivivi_restart_args_test_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp_dir);
    std::fs::create_dir_all(&temp_dir).unwrap();
    let file_a = temp_dir.join("a.txt");
    let file_b = temp_dir.join("b.txt");
    std::fs::write(&file_a, "AAA\n").unwrap();
    std::fs::write(&file_b, "BBB\n").unwrap();

    let mut app = App::new("", None, CharEncoding::Utf8, NewlineType::Lf);
    app.open_file(file_a.clone()).unwrap();
    app.new_tab(Some(file_b.clone()));

    let args = app.collect_restart_args();
    assert_eq!(args.len(), 2);
    assert_eq!(std::path::PathBuf::from(&args[0]), file_a);
    assert_eq!(std::path::PathBuf::from(&args[1]), file_b);

    // 利用可能リリースを設定し :updateskip でスキップできること
    let status_handle = app.update_manager.status_handle();
    *status_handle.lock().unwrap() =
        moult_update::UpdateStatus::UpdateAvailable(moult_update::ReleaseInfo {
            version: "3.0.0".to_string(),
            tag_name: "v3.0.0".to_string(),
            name: "v3.0.0".to_string(),
            body: "notes".to_string(),
            html_url: "https://example.invalid/v3.0.0".to_string(),
            assets: vec![],
            published_at: None,
        });
    app.execute_ex("updateskip");
    assert_eq!(
        app.config.general.skipped_update_version.as_deref(),
        Some("3.0.0")
    );
    assert_eq!(app.update_status(), moult_update::UpdateStatus::UpToDate);

    // :updatecancel がステータス通知を出し安全に実行できること
    app.execute_ex("updatecancel");
    assert!(
        app.status_message
            .as_deref()
            .is_some_and(|m| m.contains("キャンセル")),
        ":updatecancel 後にキャンセル通知が出るべき: {:?}",
        app.status_message
    );

    let _ = std::fs::remove_dir_all(&temp_dir);
}
