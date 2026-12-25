//! Zed 風 Git 統合 (`vivivi_modes::git`) の公開 API 統合テスト。

use std::process::Command;
use vivivi_modes::git::{
    GitFileStatus, GitHunkKind, GitLineChange, apply_revert_hunk, compute_git_diff,
    fetch_head_file_lines, fetch_repo_snapshot, find_hunk_at_or_nearest, find_next_hunk_index,
    find_prev_hunk_index, normalize_git_path, parse_git_numstat, parse_porcelain_z, stage_file,
    unstage_file,
};

#[test]
fn test_parse_porcelain_z_statuses_ignored_and_dirty_dirs() {
    let repo_root = std::env::temp_dir().join("vivivi_porcelain_dummy_repo");
    let raw =
        b" M src/main.rs\0?? notes.txt\0A  src/new.rs\0!! target/\0R  new_name.rs\0old_name.rs\0";

    let (statuses, ignored, dirty_dirs) = parse_porcelain_z(&repo_root, raw);
    assert_eq!(
        statuses.get(&normalize_git_path(&repo_root.join("src/main.rs"))),
        Some(&GitFileStatus::Modified)
    );
    assert_eq!(
        statuses.get(&normalize_git_path(&repo_root.join("notes.txt"))),
        Some(&GitFileStatus::Untracked)
    );
    assert_eq!(
        statuses.get(&normalize_git_path(&repo_root.join("src/new.rs"))),
        Some(&GitFileStatus::Added)
    );
    assert_eq!(
        statuses.get(&normalize_git_path(&repo_root.join("new_name.rs"))),
        Some(&GitFileStatus::Renamed)
    );
    assert!(ignored.contains(&normalize_git_path(&repo_root.join("target"))));
    assert!(dirty_dirs.contains(&normalize_git_path(&repo_root.join("src"))));
}

#[test]
fn test_status_for_path_inherits_untracked_from_parent_dir() {
    let repo_root = std::env::temp_dir().join("vivivi_untracked_dir_dummy_repo");
    let raw = b"?? src/updater/\0";

    let (file_statuses, ignored_paths, dirty_dirs) = parse_porcelain_z(&repo_root, raw);
    let snap = vivivi_modes::git::GitRepoSnapshot {
        repo_root: normalize_git_path(&repo_root),
        branch: String::new(),
        file_statuses,
        ignored_paths,
        dirty_dirs,
        total_added_lines: 0,
        total_deleted_lines: 0,
    };

    assert_eq!(
        snap.status_for_path(&repo_root.join("src/updater")),
        Some(GitFileStatus::Untracked)
    );
    assert_eq!(
        snap.status_for_path(&repo_root.join("src/updater/check.rs")),
        Some(GitFileStatus::Untracked)
    );
    assert_eq!(
        snap.status_for_path(&repo_root.join("src/updater/nested/mod.rs")),
        Some(GitFileStatus::Untracked)
    );
    assert_eq!(
        snap.status_for_path(&repo_root.join("src")),
        Some(GitFileStatus::Modified)
    );
}

#[test]
fn test_compute_git_diff_hunk_navigation_and_revert() {
    let head: Vec<String> = vec!["a", "b", "c", "d", "e"]
        .into_iter()
        .map(String::from)
        .collect();
    // "b" を "B_MOD" に変更、"d" を削除、末尾に "f" を追加
    let current: Vec<String> = vec!["a", "B_MOD", "c", "e", "f"]
        .into_iter()
        .map(String::from)
        .collect();

    let (changes, hunks, summary) = compute_git_diff(&head, &current);
    assert_eq!(changes[0], GitLineChange::Unchanged);
    assert_eq!(changes[1], GitLineChange::Modified);
    assert_eq!(changes[2], GitLineChange::Unchanged);
    assert_eq!(changes[3], GitLineChange::DeletedAbove);
    assert_eq!(changes[4], GitLineChange::Added);

    assert_eq!(hunks.len(), 3);
    assert_eq!(hunks[0].kind, GitHunkKind::Modified);
    assert_eq!(hunks[1].kind, GitHunkKind::Deleted);
    assert_eq!(hunks[2].kind, GitHunkKind::Added);
    assert_eq!(summary.added, 2);
    assert_eq!(summary.deleted, 2);
    assert_eq!(summary.hunk_count, 3);

    // ナビゲーション
    assert_eq!(find_next_hunk_index(&hunks, 0), Some(0));
    assert_eq!(find_next_hunk_index(&hunks, 1), Some(1));
    assert_eq!(find_next_hunk_index(&hunks, 4), Some(0)); // ラップ
    assert_eq!(find_prev_hunk_index(&hunks, 4), Some(1));
    assert_eq!(find_prev_hunk_index(&hunks, 0), Some(2)); // ラップ
    assert_eq!(find_hunk_at_or_nearest(&hunks, 1), Some(0));

    // Hunk Revert（変更 Hunk 0 を戻すと "B_MOD" -> "b" に戻る）
    let reverted = apply_revert_hunk(&current, &hunks[0]);
    assert_eq!(reverted, vec!["a", "b", "c", "e", "f"]);

    // 純削除 Hunk 1 を戻すと "d" が復元される
    let reverted_del = apply_revert_hunk(&current, &hunks[1]);
    assert_eq!(reverted_del, vec!["a", "B_MOD", "c", "d", "e", "f"]);
}

#[test]
fn test_real_git_repo_snapshot_head_stage_unstage() {
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }

    let temp_dir =
        std::env::temp_dir().join(format!("vivivi_modes_git_real_test_{}", std::process::id()));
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

    let tracked = temp_dir.join("hello.txt");
    std::fs::write(&tracked, "line1\nline2\n").unwrap();
    let mixed_dir = temp_dir.join("Docs");
    std::fs::create_dir_all(&mixed_dir).unwrap();
    let mixed_tracked = mixed_dir.join("README.md");
    std::fs::write(&mixed_tracked, "# Hello\nBody\n").unwrap();
    run_git(&["add", "hello.txt", "Docs/README.md"]);
    run_git(&["commit", "-m", "initial"]);

    // ファイルを変更 & 未追跡ファイル追加
    // tracked: line1\nline2 -> line1\nline2_edited\nline3 (+2 -1)
    // mixed_tracked: # Hello\nBody -> # Hello\nBody edited (+1 -1)
    // untracked: brand new (+1)
    // 合計: +4 -2
    std::fs::write(&tracked, "line1\nline2_edited\nline3\n").unwrap();
    std::fs::write(&mixed_tracked, "# Hello\nBody edited\n").unwrap();
    let untracked = temp_dir.join("new.txt");
    std::fs::write(&untracked, "brand new\n").unwrap();

    let snap = fetch_repo_snapshot(&temp_dir).expect("Git スナップショットが取得できるべき");
    assert_eq!(snap.branch, "main");
    assert_eq!(snap.total_added_lines, 4);
    assert_eq!(snap.total_deleted_lines, 2);
    assert_eq!(
        snap.status_for_path(&tracked),
        Some(GitFileStatus::Modified)
    );
    assert_eq!(
        snap.status_for_path(&mixed_tracked),
        Some(GitFileStatus::Modified)
    );
    assert_eq!(
        snap.status_for_path(&untracked),
        Some(GitFileStatus::Untracked)
    );

    let head_lines =
        fetch_head_file_lines(&snap.repo_root, &tracked).expect("HEAD の行が取得できるべき");
    assert_eq!(head_lines, vec!["line1", "line2"]);

    let mixed_head_lines = fetch_head_file_lines(&snap.repo_root, &mixed_tracked)
        .expect("大文字を含むファイルでも HEAD の行が取得できるべき");
    assert_eq!(mixed_head_lines, vec!["# Hello", "Body"]);

    // ステージング & アンステージング
    stage_file(&snap.repo_root, &untracked).expect("git add に成功するべき");
    let snap2 = fetch_repo_snapshot(&temp_dir).unwrap();
    assert_eq!(
        snap2.status_for_path(&untracked),
        Some(GitFileStatus::Added)
    );

    unstage_file(&snap.repo_root, &untracked).expect("git reset HEAD に成功するべき");
    let snap3 = fetch_repo_snapshot(&temp_dir).unwrap();
    assert_eq!(
        snap3.status_for_path(&untracked),
        Some(GitFileStatus::Untracked)
    );

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_parse_git_numstat_skips_binary_and_sums() {
    let raw =
        b"10\t2\tsrc/a.rs\n-\t-\timg/logo.png\n0\t5\tsrc/b.rs\ninvalid_line\n3\t1\tREADME.md\n";
    assert_eq!(parse_git_numstat(raw), (13, 8));
    assert_eq!(parse_git_numstat(b""), (0, 0));
}

#[test]
fn test_fetch_repo_snapshot_counts_untracked_directory_lines() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let temp_dir = std::env::temp_dir().join(format!(
        "vivivi_git_untracked_dir_{}_{}",
        std::process::id(),
        nanos
    ));
    std::fs::create_dir_all(&temp_dir).unwrap();

    let run_git = |args: &[&str]| {
        let status = Command::new("git")
            .args(args)
            .current_dir(&temp_dir)
            .env("GIT_AUTHOR_NAME", "Test")
            .env("GIT_AUTHOR_EMAIL", "test@example.com")
            .env("GIT_COMMITTER_NAME", "Test")
            .env("GIT_COMMITTER_EMAIL", "test@example.com")
            .status()
            .expect("git 実行に失敗");
        assert!(status.success(), "git {args:?} failed");
    };

    run_git(&["init", "-b", "main"]);
    let tracked = temp_dir.join("base.txt");
    std::fs::write(&tracked, "one\n").unwrap();
    run_git(&["add", "base.txt"]);
    run_git(&["commit", "-m", "init"]);

    // 未追跡ディレクトリ配下に複数ファイルを作成
    let new_dir = temp_dir.join("new_dir/nested");
    std::fs::create_dir_all(&new_dir).unwrap();
    std::fs::write(new_dir.join("a.txt"), "l1\nl2\nl3\n").unwrap();
    std::fs::write(temp_dir.join("new_dir/b.txt"), "x1\nx2\n").unwrap();

    let snap = fetch_repo_snapshot(&temp_dir).expect("snapshot取得");
    assert_eq!(snap.total_added_lines, 5);
    assert_eq!(snap.total_deleted_lines, 0);

    let _ = std::fs::remove_dir_all(&temp_dir);
}
