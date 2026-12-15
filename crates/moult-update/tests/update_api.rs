//! `moult-update` クレートの公開API統合テスト（`.agents/rules/rust_testing.md` 準拠）。

use moult_update::mock::MockReleaseBuilder;
use moult_update::{
    AssetInfo, MoultError, ReleaseInfo, UpdateConfig, UpdateManager, UpdateStatus, cleanup,
    extract_zip, parse_checksum, swap,
};
use tempfile::tempdir;

#[test]
fn test_version_semver_comparison() {
    let cur = semver::Version::parse("0.9.14").unwrap();
    let new_ver = semver::Version::parse("0.9.15").unwrap();
    assert!(new_ver > cur);

    let v_tag = "v0.9.15".trim_start_matches('v');
    let parsed = semver::Version::parse(v_tag).unwrap();
    assert_eq!(parsed, new_ver);
}

#[test]
fn test_parse_checksum() {
    let sha256_content = "\
# Checksums
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  vivivi-windows-x86_64.zip
ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad *vivivi-linux-x86_64.tar.gz
";
    let parsed = parse_checksum(sha256_content, "vivivi-windows-x86_64.zip");
    assert_eq!(
        parsed,
        Some("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".to_string())
    );

    let single_hash = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855\n";
    assert_eq!(
        parse_checksum(single_hash, "any.zip"),
        Some("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".to_string())
    );
}

#[test]
fn test_swap_and_cleanup_lifecycle() {
    let test_dir = tempdir().unwrap();
    let bin_dir = test_dir.path().join("bin");
    let extract_dir = test_dir.path().join("extracted");
    std::fs::create_dir_all(&bin_dir).unwrap();
    std::fs::create_dir_all(&extract_dir).unwrap();

    // 既存のインストール済みバイナリ (GUI & TUI)
    let installed_gui = bin_dir.join("vivivi-gui.exe");
    let installed_tui = bin_dir.join("vivivi.exe");
    std::fs::write(&installed_gui, b"OLD_GUI_V0.9.14").unwrap();
    std::fs::write(&installed_tui, b"OLD_TUI_V0.9.14").unwrap();

    // 展開された新バイナリ
    let new_gui = extract_dir.join("vivivi-gui.exe");
    let new_tui = extract_dir.join("vivivi.exe");
    std::fs::write(&new_gui, b"NEW_GUI_V0.9.15").unwrap();
    std::fs::write(&new_tui, b"NEW_TUI_V0.9.15").unwrap();

    // スワップ実行
    swap::swap_explicit(
        &extract_dir,
        &installed_gui,
        Some(&installed_tui),
        "vivivi-gui.exe",
        Some("vivivi.exe"),
    )
    .unwrap();

    // 検証: 新バイナリに置き換わっていること
    assert_eq!(std::fs::read(&installed_gui).unwrap(), b"NEW_GUI_V0.9.15");
    assert_eq!(std::fs::read(&installed_tui).unwrap(), b"NEW_TUI_V0.9.15");

    // 検証: .old ファイルが作成されていること
    let old_gui = bin_dir.join("vivivi-gui.exe.old");
    let old_tui = bin_dir.join("vivivi.exe.old");
    assert!(old_gui.exists());
    assert!(old_tui.exists());
    assert_eq!(std::fs::read(&old_gui).unwrap(), b"OLD_GUI_V0.9.14");
    assert_eq!(std::fs::read(&old_tui).unwrap(), b"OLD_TUI_V0.9.14");

    // クリーンアップ実行
    let cleaned = cleanup::cleanup_old_files_in_dir(&bin_dir);
    assert_eq!(cleaned, 2);

    // 検証: .old ファイルが完全消去されていること
    assert!(!old_gui.exists());
    assert!(!old_tui.exists());
}

#[test]
fn test_mock_release_builder_and_extract() {
    let test_dir = tempdir().unwrap();
    let builder = MockReleaseBuilder::new("0.9.15", "vivivi-gui.exe")
        .with_pair_bin("vivivi.exe", b"PAIR_TUI_BINARY_DATA")
        .with_target_content(b"TARGET_GUI_BINARY_DATA");

    let (release, zip_path, sha256_hash) = builder.build(test_dir.path()).unwrap();

    assert_eq!(release.version, "0.9.15");
    assert!(zip_path.exists());
    assert_eq!(sha256_hash.len(), 64);

    // ZIP解凍のテスト
    let extract_dir = test_dir.path().join("extracted");
    extract_zip(&zip_path, &extract_dir).unwrap();

    let extracted_gui = extract_dir.join("vivivi-gui.exe");
    let extracted_tui = extract_dir.join("vivivi.exe");
    assert!(extracted_gui.exists());
    assert!(extracted_tui.exists());
    assert_eq!(
        std::fs::read(&extracted_gui).unwrap(),
        b"TARGET_GUI_BINARY_DATA"
    );
    assert_eq!(
        std::fs::read(&extracted_tui).unwrap(),
        b"PAIR_TUI_BINARY_DATA"
    );
}

#[test]
fn test_download_requires_checksum_by_default_and_sets_failed_status() {
    let cfg = UpdateConfig::new("owner", "repo", "1.0.0", "vivivi.exe");
    assert!(cfg.require_checksum);
    let mgr = UpdateManager::new(cfg);

    let release = ReleaseInfo {
        version: "1.1.0".to_string(),
        tag_name: "v1.1.0".to_string(),
        name: "v1.1.0".to_string(),
        body: String::new(),
        html_url: "https://example.invalid/releases/v1.1.0".to_string(),
        assets: vec![],
        published_at: None,
    };
    let asset = AssetInfo {
        name: "vivivi-1.1.0-windows-x86_64.zip".to_string(),
        download_url: "http://127.0.0.1:9/nonexistent.zip".to_string(),
        size: 1024,
    };

    let test_dir = tempdir().unwrap();
    let err = mgr
        .download(&release, &asset, None, Some(test_dir.path()))
        .expect_err("既定ではチェックサム未添付時にエラーとなるべき");

    assert!(
        matches!(err, MoultError::ChecksumMissing(_)),
        "ChecksumMissing を返すべき: {err:?}"
    );
    assert!(
        matches!(mgr.status(), UpdateStatus::Failed(msg) if msg.contains("Checksum missing")),
        "失敗時にステータスが Failed へ遷移するべき: {:?}",
        mgr.status()
    );
}

#[test]
fn test_download_network_failure_sets_failed_status() {
    let cfg =
        UpdateConfig::new("owner", "repo", "1.0.0", "vivivi.exe").with_require_checksum(false);
    let mgr = UpdateManager::new(cfg);

    let release = ReleaseInfo {
        version: "1.1.0".to_string(),
        tag_name: "v1.1.0".to_string(),
        name: "v1.1.0".to_string(),
        body: String::new(),
        html_url: "https://example.invalid/releases/v1.1.0".to_string(),
        assets: vec![],
        published_at: None,
    };
    let asset = AssetInfo {
        name: "vivivi-1.1.0-windows-x86_64.zip".to_string(),
        download_url: "http://127.0.0.1:1/unreachable.zip".to_string(),
        size: 2048,
    };

    let test_dir = tempdir().unwrap();
    let res = mgr.download(&release, &asset, None, Some(test_dir.path()));
    assert!(res.is_err());
    assert!(
        matches!(mgr.status(), UpdateStatus::Failed(_)),
        "DL 失敗時に Downloading のまま残らず Failed へ遷移するべき: {:?}",
        mgr.status()
    );
}

#[test]
fn test_e2e_local_mock_server_full_update_lifecycle_with_etag() {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    let work_dir = tempdir().unwrap();
    let dist_dir = work_dir.path().join("dist");
    let cache_dir = work_dir.path().join("cache");
    let staging_parent = work_dir.path().join("staging");
    let install_dir = work_dir.path().join("install");
    std::fs::create_dir_all(&dist_dir).unwrap();
    std::fs::create_dir_all(&install_dir).unwrap();

    // 既存バイナリを配置
    let installed_gui = install_dir.join("vivivi-gui.exe");
    let installed_tui = install_dir.join("vivivi.exe");
    std::fs::write(&installed_gui, b"OLD_GUI_V1").unwrap();
    std::fs::write(&installed_tui, b"OLD_TUI_V1").unwrap();
    assert!(swap::is_dir_writable(&install_dir));
    assert!(!moult_update::default_platform_asset_filter().is_empty());

    // モック ZIP と SHA-256 を生成
    let builder = MockReleaseBuilder::new("2.0.0", "vivivi-gui.exe")
        .with_pair_bin("vivivi.exe", b"NEW_TUI_V2")
        .with_target_content(b"NEW_GUI_V2");
    let (_rel, zip_path, sha256_hash) = builder.build(&dist_dir).unwrap();
    let zip_bytes = std::fs::read(&zip_path).unwrap();
    let zip_name = "vivivi-2.0.0-windows-x86_64.zip";
    let sha_name = "vivivi-2.0.0-windows-x86_64.zip.sha256";
    let sha_body = format!("{sha256_hash}  {zip_name}\n");

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let base_url = format!("http://127.0.0.1:{port}");
    let release_json = format!(
        r#"{{
            "tag_name": "v2.0.0",
            "name": "vivivi v2.0.0",
            "body": "Release notes for v2.0.0",
            "html_url": "{base_url}/releases/v2.0.0",
            "published_at": "2026-12-14T00:00:00Z",
            "draft": false,
            "prerelease": false,
            "assets": [
                {{
                    "name": "{zip_name}",
                    "browser_download_url": "{base_url}/assets/{zip_name}",
                    "size": {}
                }},
                {{
                    "name": "{sha_name}",
                    "browser_download_url": "{base_url}/assets/{sha_name}",
                    "size": {}
                }}
            ]
        }}"#,
        zip_bytes.len(),
        sha_body.len()
    );
    let prerelease_json = format!(
        r#"[{{
            "tag_name": "v2.1.0-rc.1",
            "name": "vivivi v2.1.0-rc.1",
            "body": "RC release",
            "html_url": "{base_url}/releases/v2.1.0-rc.1",
            "published_at": "2026-12-14T01:00:00Z",
            "draft": false,
            "prerelease": true,
            "assets": [
                {{
                    "name": "{zip_name}",
                    "browser_download_url": "{base_url}/assets/{zip_name}",
                    "size": {}
                }},
                {{
                    "name": "{sha_name}",
                    "browser_download_url": "{base_url}/assets/{sha_name}",
                    "size": {}
                }}
            ]
        }}]"#,
        zip_bytes.len(),
        sha_body.len()
    );

    let etag_304_hits = Arc::new(AtomicUsize::new(0));
    let etag_304_hits_srv = Arc::clone(&etag_304_hits);
    let shutdown = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let shutdown_srv = Arc::clone(&shutdown);
    let zip_bytes_srv = zip_bytes.clone();
    let sha_body_srv = sha_body.clone();
    listener.set_nonblocking(true).unwrap();

    let server_handle = std::thread::spawn(move || {
        while !shutdown_srv.load(Ordering::Relaxed) {
            let mut stream = match listener.accept() {
                Ok((s, _)) => s,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                    continue;
                }
                Err(_) => break,
            };
            let _ = stream.set_nonblocking(false);
            let mut req_buf = [0u8; 4096];
            let n = stream.read(&mut req_buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&req_buf[..n]);
            let first_line = req.lines().next().unwrap_or("");
            let path = first_line.split_whitespace().nth(1).unwrap_or("/");
            let has_matching_etag = req.lines().any(|l| {
                l.to_ascii_lowercase().starts_with("if-none-match:") && l.contains("v2-etag")
            });

            if path == "/repos/owner/repo/releases/latest" {
                if has_matching_etag {
                    etag_304_hits_srv.fetch_add(1, Ordering::Relaxed);
                    let resp = "HTTP/1.1 304 Not Modified\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
                    let _ = stream.write_all(resp.as_bytes());
                } else {
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nETag: \"v2-etag\"\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        release_json.len(),
                        release_json
                    );
                    let _ = stream.write_all(resp.as_bytes());
                }
            } else if path.starts_with("/repos/owner/repo/releases?per_page=") {
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    prerelease_json.len(),
                    prerelease_json
                );
                let _ = stream.write_all(resp.as_bytes());
            } else if path == format!("/assets/{sha_name}") {
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    sha_body_srv.len(),
                    sha_body_srv
                );
                let _ = stream.write_all(resp.as_bytes());
            } else if path == format!("/assets/{zip_name}") {
                let header = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/zip\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    zip_bytes_srv.len()
                );
                let _ = stream.write_all(header.as_bytes());
                let _ = stream.write_all(&zip_bytes_srv);
            } else {
                let _ = stream.write_all(
                    b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                );
            }
            let _ = stream.flush();
        }
    });

    let log_path = work_dir.path().join("logs").join("update.log");
    let cfg = UpdateConfig::new("owner", "repo", "1.0.0", "vivivi-gui.exe")
        .with_pair_bin("vivivi.exe")
        .with_asset_filter("windows-x86_64")
        .with_cache_dir(&cache_dir)
        .with_api_base_url(&base_url)
        .with_log_path(&log_path);
    let mgr = UpdateManager::new(cfg);

    // 1. 初回照会 (200 OK + ETag 保存)
    let first = mgr.check(false).expect("初回照会に成功するべき");
    let (release, target_asset, sha_asset) = match first {
        moult_update::UpdateCheckResult::UpdateAvailable {
            latest_release,
            target_asset,
            sha256_asset,
            ..
        } => (*latest_release, target_asset, sha256_asset),
        other => panic!("UpdateAvailable を期待: {other:?}"),
    };
    assert_eq!(release.version, "2.0.0");
    assert!(sha_asset.is_some());

    // 2. 強制再照会で If-None-Match が送られ 304 Not Modified でキャッシュ再利用されること
    let second = mgr.check(true).expect("304 ETag 再利用に成功するべき");
    assert!(matches!(
        second,
        moult_update::UpdateCheckResult::UpdateAvailable { .. }
    ));
    assert_eq!(etag_304_hits.load(Ordering::Relaxed), 1);

    // 3. スキップ指定バージョンは自動チェックで UpToDate 扱いになること
    mgr.update_runtime_options(86400, false, Some("2.0.0".to_string()));
    let skipped = mgr.check(false).expect("スキップ判定に成功するべき");
    assert!(matches!(
        skipped,
        moult_update::UpdateCheckResult::UpToDate { .. }
    ));

    // 4. プレリリースチャネル有効化で v2.1.0-rc.1 が取得できること
    mgr.update_runtime_options(0, true, None);
    let pre = mgr.check(true).expect("プレリリース照会に成功するべき");
    match pre {
        moult_update::UpdateCheckResult::UpdateAvailable { latest_release, .. } => {
            assert_eq!(latest_release.version, "2.1.0-rc.1");
        }
        other => panic!("プレリリース UpdateAvailable を期待: {other:?}"),
    }

    // 5. ダウンロード → SHA-256 検証 → ZIP 展開
    let extracted = mgr
        .download(
            &release,
            &target_asset,
            sha_asset.as_ref(),
            Some(&staging_parent),
        )
        .expect("DL・SHA-256検証・展開に成功するべき");
    assert!(matches!(mgr.status(), UpdateStatus::ReadyToApply { .. }));

    // 6. スワップ実行 → バイナリ置換確認 → .old リトライ削除＆ステージング掃除
    swap::swap_explicit(
        &extracted,
        &installed_gui,
        Some(&installed_tui),
        "vivivi-gui.exe",
        Some("vivivi.exe"),
    )
    .expect("スワップに成功するべき");
    assert_eq!(std::fs::read(&installed_gui).unwrap(), b"NEW_GUI_V2");
    assert_eq!(std::fs::read(&installed_tui).unwrap(), b"NEW_TUI_V2");

    let removed_old = cleanup::cleanup_old_files_in_dir_with_retry(&install_dir, 2, 10);
    assert_eq!(removed_old, 2);
    let removed_staging = cleanup::cleanup_staging_dir_at(&staging_parent);
    assert!(removed_staging >= 1);

    shutdown.store(true, Ordering::Relaxed);
    let _ = server_handle.join();

    // 7. update.log に主要イベントが時系列で記録されていること
    let log_text = std::fs::read_to_string(&log_path).expect("update.log が生成されているべき");
    assert!(log_text.contains("check: start"));
    assert!(log_text.contains("HTTP 304 Not Modified"));
    assert!(log_text.contains("check: skipped version=2.0.0"));
    assert!(log_text.contains("download: start version=2.0.0"));
    assert!(log_text.contains("download: checksum fetched"));
    assert!(log_text.contains("download: verified & extracted"));
}

#[test]
fn test_download_cancel_restores_update_available_status() {
    let cfg =
        UpdateConfig::new("owner", "repo", "1.0.0", "vivivi.exe").with_require_checksum(false);
    let mgr = UpdateManager::new(cfg);

    let release = ReleaseInfo {
        version: "1.2.0".to_string(),
        tag_name: "v1.2.0".to_string(),
        name: "v1.2.0".to_string(),
        body: String::new(),
        html_url: "https://example.invalid/releases/v1.2.0".to_string(),
        assets: vec![],
        published_at: None,
    };
    let asset = AssetInfo {
        name: "vivivi-1.2.0-windows-x86_64.zip".to_string(),
        download_url: "http://127.0.0.1:1/never_called.zip".to_string(),
        size: 1024,
    };

    let cancel_flag = std::sync::atomic::AtomicBool::new(true);
    let test_dir = tempdir().unwrap();
    let err = moult_update::download_and_extract_cancellable(
        &asset,
        None,
        test_dir.path(),
        None,
        Some(&cancel_flag),
    )
    .expect_err("事前キャンセル時は Cancelled エラーを返すべき");
    assert!(matches!(err, MoultError::Cancelled));

    // UpdateManager::cancel_download() の呼び出し自体が安全に機能すること
    mgr.cancel_download();
    assert_eq!(mgr.status(), UpdateStatus::Idle);
    let _ = release;
}

#[test]
#[ignore = "実ネットワーク通信を行うため手動確認時のみ実行"]
fn test_live_github_releases_tls_connectivity() {
    let cache_dir = tempdir().unwrap();
    let cfg = UpdateConfig::new("tkshnkgwr", "vivivi", "0.0.1", "vivivi-gui.exe")
        .with_cache_dir(cache_dir.path().to_path_buf());
    let result = moult_update::check_for_update(&cfg, true)
        .expect("OS ネイティブ証明書ストア経由で GitHub Releases API へ接続できるべき");
    println!("Live GitHub check result: {result:?}");
}

#[test]
fn test_log_append_and_single_generation_rotation() {
    let dir = tempdir().unwrap();
    let log_path = dir.path().join("nested").join("update.log");
    let old_path = moult_update::log::rotated_log_path(&log_path);

    // 改行を含むメッセージも 1 行へサニタイズされて追記されること
    moult_update::append_log_with_limit(
        &log_path,
        moult_update::LogLevel::Info,
        "first line\nsecond line",
        1024,
    );
    let content1 = std::fs::read_to_string(&log_path).unwrap();
    assert_eq!(content1.lines().count(), 1);
    assert!(content1.contains("[INFO]"));
    assert!(content1.contains("first line second line"));
    assert!(!old_path.exists());

    // 上限サイズ超過で 1 世代ローテーション (*.old) が発生すること
    let payload = "x".repeat(120);
    moult_update::append_log_with_limit(&log_path, moult_update::LogLevel::Warn, &payload, 64);
    assert!(old_path.exists(), "ローテート後の .old が生成されるべき");

    let old_content = std::fs::read_to_string(&old_path).unwrap();
    let cur_content = std::fs::read_to_string(&log_path).unwrap();
    assert!(old_content.contains("first line second line"));
    assert!(cur_content.contains("[WARN]"));
    assert!(cur_content.contains(&payload));

    // タイムスタンプ変換の妥当性（1970-01-01 00:00:00Z）
    assert_eq!(
        moult_update::log::format_utc_timestamp(0),
        "1970-01-01 00:00:00Z"
    );
}
