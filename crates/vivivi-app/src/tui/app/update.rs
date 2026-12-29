//! 自動アップデート (`moult-update`) 連携メソッドモジュール。

use std::ffi::OsString;
use std::sync::atomic::Ordering;

use super::App;

impl App {
    /// いずれかのタブまたはアクティブバッファ（Hexモード含む）に未保存変更があるかを判定します。
    pub fn has_any_unsaved_changes(&self) -> bool {
        let hex_modified = self.hex_doc.as_ref().is_some_and(|d| d.is_dirty());
        if self.buffer.is_modified() || hex_modified {
            return true;
        }
        self.tabs
            .iter()
            .enumerate()
            .any(|(i, t)| i != self.active_tab && t.buffer.is_modified())
    }

    /// `config.general` のアップデート関連設定を `update_manager` へ即時同期します。
    pub fn sync_update_config(&self) {
        self.update_manager.update_runtime_options(
            self.config
                .general
                .update_check_interval_hours
                .saturating_mul(3600),
            self.config.general.update_prerelease,
            self.config.general.skipped_update_version.clone(),
        );
    }

    /// 再起動時に引き継ぐファイルパス引数一覧（現在開いている全タブ）を収集します。
    ///
    /// いずれのタブにもファイルパスがない場合は、プロセス起動時の CLI 引数へフォールバックします。
    pub fn collect_restart_args(&self) -> Vec<OsString> {
        let mut paths: Vec<std::path::PathBuf> = Vec::new();
        for (i, tab) in self.tabs.iter().enumerate() {
            let p = if i == self.active_tab {
                self.file_path.as_ref()
            } else {
                tab.file_path.as_ref()
            };
            if let Some(path) = p
                && !paths.iter().any(|existing| existing == path)
            {
                paths.push(path.clone());
            }
        }
        if !paths.is_empty() {
            return paths.into_iter().map(OsString::from).collect();
        }
        std::env::args_os().skip(1).collect()
    }

    /// 現在利用可能なリリース情報（存在する場合）を返します。
    pub fn available_release_info(&self) -> Option<moult_update::ReleaseInfo> {
        match self.update_manager.status() {
            moult_update::UpdateStatus::UpdateAvailable(rel) => Some(rel),
            moult_update::UpdateStatus::ReadyToApply { release, .. } => Some(release),
            _ => self
                .update_target
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .as_ref()
                .map(|(rel, _, _)| rel.clone()),
        }
    }

    /// 更新があるかバックグラウンドで照会します。
    ///
    /// `force` が `true`（手動確認）の場合は、最新判定や通信エラーも UI へ通知対象とします。
    pub fn check_for_updates(&self, force: bool) {
        self.sync_update_config();
        if force {
            self.update_notify_enabled.store(true, Ordering::Relaxed);
        }
        let mgr = std::sync::Arc::clone(&self.update_manager);
        let target_lock = std::sync::Arc::clone(&self.update_target);
        let _ = std::thread::Builder::new()
            .name("vivivi-update-check".to_string())
            .spawn(move || {
                if let Ok(moult_update::UpdateCheckResult::UpdateAvailable {
                    latest_release,
                    target_asset,
                    sha256_asset,
                    ..
                }) = mgr.check(force)
                {
                    *target_lock.lock().unwrap_or_else(|e| e.into_inner()) =
                        Some((*latest_release, target_asset, sha256_asset));
                }
            });
    }

    /// 新バージョンのダウンロード＆展開をバックグラウンドで開始します。
    pub fn download_update(&self) -> bool {
        let target = self
            .update_target
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        if let Some((release, target_asset, sha256_asset)) = target {
            self.update_notify_enabled.store(true, Ordering::Relaxed);
            let mgr = std::sync::Arc::clone(&self.update_manager);
            let staging_lock = std::sync::Arc::clone(&self.update_staging_dir);
            let _ = std::thread::Builder::new()
                .name("vivivi-update-download".to_string())
                .spawn(move || {
                    if let Ok(extracted) =
                        mgr.download(&release, &target_asset, sha256_asset.as_ref(), None)
                    {
                        *staging_lock.lock().unwrap_or_else(|e| e.into_inner()) = Some(extracted);
                    }
                });
            true
        } else {
            false
        }
    }

    /// 進行中のダウンロードをキャンセルします。
    pub fn cancel_update_download(&mut self) {
        self.update_manager.cancel_download();
        self.status_message = Some(
            self.tr(
                "アップデートのダウンロードをキャンセルしました",
                "Update download cancelled",
            )
            .to_string(),
        );
    }

    /// 現在利用可能なバージョンをスキップ対象として設定に記録します。
    pub fn skip_available_update(&mut self) -> Result<String, String> {
        let Some(rel) = self.available_release_info() else {
            return Err(self
                .tr(
                    "スキップできる更新バージョンがありません",
                    "No update available to skip",
                )
                .to_string());
        };
        let ver = rel.version.clone();
        if let Some(log_path) = self.update_manager.config().log_path.as_deref() {
            moult_update::append_log(
                log_path,
                moult_update::LogLevel::Info,
                &format!("skip: user skipped update version={ver}"),
            );
        }
        self.config.general.skipped_update_version = Some(ver.clone());
        self.sync_update_config();
        #[cfg(not(test))]
        {
            let _ = self
                .config
                .save_to(&crate::config::AppConfig::default_config_path());
        }
        *self
            .update_manager
            .status_handle()
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = moult_update::UpdateStatus::UpToDate;
        let msg = if self.is_ja() {
            format!("v{ver} の自動更新通知をスキップしました")
        } else {
            format!("Skipped update notification for v{ver}")
        };
        self.status_message = Some(msg.clone());
        Ok(msg)
    }

    /// 利用可能リリースの GitHub ページ（またはリポジトリの Releases 一覧）を OS 既定ブラウザで開きます。
    pub fn open_release_page(&self) -> Result<String, String> {
        let url = self
            .available_release_info()
            .map(|r| r.html_url)
            .filter(|u| !u.is_empty())
            .unwrap_or_else(|| {
                let cfg = self.update_manager.config();
                format!(
                    "https://github.com/{}/{}/releases",
                    cfg.repo_owner, cfg.repo_name
                )
            });

        if !(url.starts_with("https://") || url.starts_with("http://"))
            || url.chars().any(|c| {
                c.is_control() || matches!(c, '&' | '|' | '^' | '<' | '>' | '"' | '\'' | ';' | '`')
            })
        {
            return Err(
                "不正または安全でないリリース URL のためブラウザ起動を中止しました".to_string(),
            );
        }

        #[cfg(target_os = "windows")]
        let spawn_res = std::process::Command::new("cmd")
            .args(["/C", "start", "", &url])
            .spawn();
        #[cfg(target_os = "macos")]
        let spawn_res = std::process::Command::new("open").arg(&url).spawn();
        #[cfg(all(unix, not(target_os = "macos")))]
        let spawn_res = std::process::Command::new("xdg-open").arg(&url).spawn();

        spawn_res
            .map(|_| url)
            .map_err(|e| format!("ブラウザの起動に失敗しました: {e}"))
    }

    /// ダウンロード完了した新バイナリをスワップ適用して即時再起動します。
    ///
    /// 未保存の変更がある場合は安全のため処理を中断し、`E37` エラーを返します。
    pub fn apply_update_and_restart(&self) -> Result<(), String> {
        self.apply_update_and_restart_forced(false)
    }

    /// ダウンロード完了した新バイナリをスワップ適用して新プロセスを起動します（`exit(0)` を呼ばず呼び出し側のクリーン終了に委ねます）。
    ///
    /// TUI の `crossterm` 端末復元（RAII）など、終了前の後処理を実行してからプロセスを終了させたい場合に使用します。
    pub fn apply_update_for_graceful_restart_forced(&self, force: bool) -> Result<(), String> {
        if !force && self.has_any_unsaved_changes() {
            if let Some(log_path) = self.update_manager.config().log_path.as_deref() {
                moult_update::append_log(
                    log_path,
                    moult_update::LogLevel::Warn,
                    "restart: blocked by E37 unsaved changes (graceful TUI restart)",
                );
            }
            return Err(
                "E37: 未保存の変更があります。保存してから再起動してください（強制実行は :restart!）"
                    .to_string(),
            );
        }
        let staging = self
            .update_staging_dir
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        if let Some(staging_dir) = staging {
            let restart_args = self.collect_restart_args();
            self.update_manager
                .apply(&staging_dir)
                .map_err(|e| match e {
                    moult_update::MoultError::PermissionDenied(dir) => format!(
                        "配置先 ({dir}) に書き込み権限がありません。手動ダウンロード (:updateweb) から更新してください"
                    ),
                    other => format!("アップデート適用エラー: {other}"),
                })?;
            match moult_update::spawn_new_process_with_args(&restart_args) {
                Ok(_) => {
                    if let Some(log_path) = self.update_manager.config().log_path.as_deref() {
                        moult_update::append_log(
                            log_path,
                            moult_update::LogLevel::Info,
                            &format!(
                                "restart: spawned updated process (graceful, {} arg(s))",
                                restart_args.len()
                            ),
                        );
                    }
                    Ok(())
                }
                Err(e) => {
                    if let Some(log_path) = self.update_manager.config().log_path.as_deref() {
                        moult_update::append_log(
                            log_path,
                            moult_update::LogLevel::Error,
                            &format!("restart: failed to spawn updated process: {e}"),
                        );
                    }
                    Err(format!("新プロセス起動エラー: {e}"))
                }
            }
        } else {
            Err("更新バイナリがまだ準備できていません".to_string())
        }
    }

    /// ダウンロード完了した新バイナリをスワップ適用して即時再起動します（強制オプション指定可能）。
    ///
    /// `force` が `false` の場合、いずれかのタブに未保存変更があると `E37` エラーでブロックします。
    pub fn apply_update_and_restart_forced(&self, force: bool) -> Result<(), String> {
        if !force && self.has_any_unsaved_changes() {
            if let Some(log_path) = self.update_manager.config().log_path.as_deref() {
                moult_update::append_log(
                    log_path,
                    moult_update::LogLevel::Warn,
                    "restart: blocked by E37 unsaved changes",
                );
            }
            return Err(
                "E37: 未保存の変更があります。保存してから再起動してください（強制実行は :restart!）"
                    .to_string(),
            );
        }
        let staging = self
            .update_staging_dir
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        if let Some(staging_dir) = staging {
            let restart_args = self.collect_restart_args();
            self.update_manager
                .apply_and_restart_with_args(&staging_dir, &restart_args)
                .map_err(|e| match e {
                    moult_update::MoultError::PermissionDenied(dir) => format!(
                        "配置先 ({dir}) に書き込み権限がありません。手動ダウンロード (:updateweb) から更新してください"
                    ),
                    other => format!("アップデート適用エラー: {other}"),
                })
        } else {
            Err("更新バイナリがまだ準備できていません".to_string())
        }
    }

    /// 現在のアップデートステータスを取得します。
    pub fn update_status(&self) -> moult_update::UpdateStatus {
        self.update_manager.status()
    }

    /// バックグラウンドのアップデート状態変化を監視し、必要に応じて `status_message` へ通知を反映します。
    ///
    /// 状態が前回ポーリングから変化した場合は `true` を返します。
    pub fn poll_update_status(&mut self) -> bool {
        let current = self.update_manager.status();
        if self.last_polled_update_status.as_ref() == Some(&current) {
            return false;
        }
        self.last_polled_update_status = Some(current.clone());

        let is_ja = self.is_ja();
        let notify = self.update_notify_enabled.load(Ordering::Relaxed);
        match current {
            moult_update::UpdateStatus::UpToDate if notify => {
                self.update_notify_enabled.store(false, Ordering::Relaxed);
                let ver = &self.update_manager.config().current_version;
                self.status_message = Some(if is_ja {
                    format!("✓ 最新バージョンです (v{ver})")
                } else {
                    format!("Up to date (v{ver})")
                });
            }
            moult_update::UpdateStatus::UpdateAvailable(ref rel) if notify => {
                self.update_notify_enabled.store(false, Ordering::Relaxed);
                let ver = &rel.version;
                self.status_message = Some(if is_ja {
                    format!("⬆ 新バージョン v{ver} が利用可能です（:update でダウンロード）")
                } else {
                    format!("Update v{ver} available (:update to download)")
                });
            }
            moult_update::UpdateStatus::ReadyToApply { ref release, .. } => {
                self.update_notify_enabled.store(false, Ordering::Relaxed);
                let ver = &release.version;
                self.status_message = Some(if is_ja {
                    format!("✨ v{ver} の準備が完了しました（:restart で適用・再起動）")
                } else {
                    format!("v{ver} ready (:restart to apply)")
                });
            }
            moult_update::UpdateStatus::Failed(ref err) if notify => {
                self.update_notify_enabled.store(false, Ordering::Relaxed);
                self.status_message = Some(if is_ja {
                    format!("アップデートエラー: {err}")
                } else {
                    format!("Update error: {err}")
                });
            }
            _ => {}
        }

        true
    }
}
