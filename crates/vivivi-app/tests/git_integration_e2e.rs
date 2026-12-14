//! Zed 風 Git 統合（Phase 1〜3）の `vivivi-app` フルフロー E2E 統合テスト。

use std::process::Command;
use vivivi_app::{App, AppKeyEvent, handle_key_event};
use vivivi_core::{CharEncoding, NewlineType};

#[test]
fn test_app_git_integration_diff_jump_popup_revert_and_stage_e2e() {
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }

    let temp_dir =
        std::env::temp_dir().join(format!("vivivi_app_git_e2e_test_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp_dir);
    std::fs::create_dir_all(&temp_dir).unwrap();

    let run_git = |args: &[&str]| {
        let out = Command::new("git")
            .current_dir(&temp_dir)
            .args(args)
            .output()
            .expect("git 実行に失敗");
        assert!(
            out.status.success(),
            "git {:?} 失敗: {}",
            args,
            String::from_utf8_lossy(&out.stderr)
        );
    };

    run_git(&["init", "-b", "main"]);
    run_git(&["config", "user.email", "test@example.com"]);
    run_git(&["config", "user.name", "Test User"]);

    let file_path = temp_dir.join("sample.rs");
    std::fs::write(&file_path, "fn a() {}\nfn b() {}\nfn c() {}\nfn d() {}\n").unwrap();
    run_git(&["add", "sample.rs"]);
    run_git(&["commit", "-m", "init"]);

    // ワークツリー上で 2 箇所（L2 と L4）を変更
    std::fs::write(
        &file_path,
        "fn a() {}\nfn b_mod() {}\nfn c() {}\nfn d_mod() {}\n",
    )
    .unwrap();

    let mut app = App::new("", None, CharEncoding::Utf8, NewlineType::Lf);
    app.open_file(file_path.clone()).unwrap();
    app.refresh_git_sync(Some(temp_dir.clone()));

    // Phase 1: ブランチ・差分サマリー・Hunk 検出
    assert_eq!(
        app.git_snapshot.as_ref().map(|s| s.branch.as_str()),
        Some("main")
    );
    assert_eq!(app.git_hunks.len(), 2);
    assert_eq!(app.git_diff_summary.added, 2);
    assert_eq!(app.git_diff_summary.deleted, 2);

    // Phase 2: `]c` で次の Hunk (L2 -> L4)、`[c` で前の Hunk (L4 -> L2) へジャンプ
    handle_key_event(&mut app, AppKeyEvent::char(']').into_key_event());
    handle_key_event(&mut app, AppKeyEvent::char('c').into_key_event());
    assert_eq!(app.cursor.pos.line, 1);

    handle_key_event(&mut app, AppKeyEvent::char(']').into_key_event());
    handle_key_event(&mut app, AppKeyEvent::char('c').into_key_event());
    assert_eq!(app.cursor.pos.line, 3);

    handle_key_event(&mut app, AppKeyEvent::char('[').into_key_event());
    handle_key_event(&mut app, AppKeyEvent::char('c').into_key_event());
    assert_eq!(app.cursor.pos.line, 1);

    // Phase 2: `:gitdiff` でポップアップが開き、対象 Hunk が取得できること
    app.execute_ex("gitdiff");
    assert!(app.show_git_hunk_popup);
    let (idx, hunk) = app.current_git_hunk().expect("現在 Hunk が取得できるべき");
    assert_eq!(idx, 0);
    assert_eq!(hunk.old_lines, vec!["fn b() {}"]);
    assert_eq!(hunk.new_lines, vec!["fn b_mod() {}"]);

    // Phase 3: `:gitrevert` で L2 の変更のみ HEAD へ復元されること
    app.execute_ex("gitrevert");
    assert_eq!(
        app.buffer.to_string(),
        "fn a() {}\nfn b() {}\nfn c() {}\nfn d_mod() {}\n"
    );
    assert_eq!(app.git_hunks.len(), 1);

    // Phase 3: `:gitadd` で現在ファイルをステージングできること
    app.save_file().unwrap();
    app.execute_ex("gitadd");
    assert!(
        app.status_message
            .as_deref()
            .is_some_and(|m| m.contains("ステージング完了")),
        ":gitadd 成功通知が出るべき: {:?}",
        app.status_message
    );

    let _ = std::fs::remove_dir_all(&temp_dir);
}
