//! moult-update: 脱皮型自己更新＆Windowsインプレース・スワップエンジン
//!
//! アプリケーション非依存で、GitHub Releases からのバージョン照会、
//! バックグラウンドダウンロード、SHA-256 改ざん検証、Windows ファイルロックを回避した
//! インプレース・リネーム＆スワップ、およびペアバイナリの一括同期を提供します。

pub mod check;
pub mod cleanup;
pub mod config;
pub mod download;
pub mod error;
pub mod log;
pub mod mock;
pub mod swap;

pub use check::{AssetInfo, ReleaseInfo, UpdateCheckResult, check_for_update};
pub use cleanup::{
    cleanup_old_binaries, cleanup_old_binaries_with_log, cleanup_old_files_in_dir,
    cleanup_old_files_in_dir_with_retry, cleanup_staging_dir, cleanup_staging_dir_at,
};
pub use config::{UpdateConfig, default_platform_asset_filter};
pub use download::{
    ProgressCallback, download_and_extract, download_and_extract_cancellable, extract_zip,
    parse_checksum,
};
pub use error::{MoultError, Result};
pub use log::{DEFAULT_MAX_LOG_BYTES, LogLevel, append_log, append_log_with_limit};
pub use swap::{
    check_install_dir_writable, find_binary_in_extracted, is_dir_writable, restart_process,
    restart_process_with_args, spawn_new_process, spawn_new_process_with_args, swap_in_place,
    swap_single_binary,
};

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// OS ネイティブ証明書ストア (`PlatformVerifier`) を有効にした HTTP クライアントを構築します。
///
/// 企業プロキシ / SSL インスペクション環境などで Windows / macOS / Linux の
/// システム証明書ストアに追加されたルート CA 証明書を信頼できるようになります。
pub(crate) fn build_http_agent(timeout_secs: u64) -> ureq::Agent {
    let tls_config = ureq::tls::TlsConfig::builder()
        .root_certs(ureq::tls::RootCerts::PlatformVerifier)
        .build();
    ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(timeout_secs)))
        .tls_config(tls_config)
        .build()
        .into()
}

/// アップデートマネージャーの動作ステータス
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateStatus {
    /// 待機中（未確認）
    Idle,
    /// バージョン照会中
    Checking,
    /// 現在のバージョンが最新
    UpToDate,
    /// 新バージョンが利用可能
    UpdateAvailable(ReleaseInfo),
    /// ダウンロード進行中
    Downloading {
        /// ダウンロード済みバイト数
        downloaded: u64,
        /// 合計予想バイト数
        total: Option<u64>,
    },
    /// ダウンロードおよび展開完了（適用準備完了）
    ReadyToApply {
        /// リリース情報
        release: ReleaseInfo,
        /// 展開済みバイナリの一時ステージングディレクトリ
        staging_dir: PathBuf,
    },
    /// スワップ完了（再起動待ち）
    Applied,
    /// エラー発生
    Failed(String),
}

/// 実行時に動的に変更可能なアップデート設定オーバーライド
#[derive(Debug, Clone)]
struct RuntimeOptions {
    cache_ttl_secs: u64,
    include_prerelease: bool,
    skipped_version: Option<String>,
}

/// 高レベルなアップデート管理エンジン
///
/// # Examples
/// ```
/// use moult_update::{UpdateConfig, UpdateManager, UpdateStatus};
///
/// let cfg = UpdateConfig::new("owner", "repo", "0.1.0", "vivivi");
/// let mgr = UpdateManager::new(cfg);
/// assert_eq!(mgr.status(), UpdateStatus::Idle);
/// ```
pub struct UpdateManager {
    config: UpdateConfig,
    runtime: Mutex<RuntimeOptions>,
    status: Arc<Mutex<UpdateStatus>>,
    cancel_flag: Arc<AtomicBool>,
}

impl UpdateManager {
    /// 新規マネージャーを作成
    pub fn new(config: UpdateConfig) -> Self {
        let runtime = RuntimeOptions {
            cache_ttl_secs: config.cache_ttl_secs,
            include_prerelease: config.include_prerelease,
            skipped_version: config.skipped_version.clone(),
        };
        Self {
            config,
            runtime: Mutex::new(runtime),
            status: Arc::new(Mutex::new(UpdateStatus::Idle)),
            cancel_flag: Arc::new(AtomicBool::new(false)),
        }
    }

    /// 現在の設定を参照
    pub fn config(&self) -> &UpdateConfig {
        &self.config
    }

    /// 動的設定（チェック間隔・プレリリース・スキップバージョン）を反映した有効な [`UpdateConfig`] を返します。
    pub fn effective_config(&self) -> UpdateConfig {
        let rt = self.runtime.lock().unwrap_or_else(|e| e.into_inner());
        let mut cfg = self.config.clone();
        cfg.cache_ttl_secs = rt.cache_ttl_secs;
        cfg.include_prerelease = rt.include_prerelease;
        cfg.skipped_version = rt.skipped_version.clone();
        cfg
    }

    /// 実行時にチェック間隔・プレリリースチャネル・スキップ対象バージョンを更新します。
    pub fn update_runtime_options(
        &self,
        cache_ttl_secs: u64,
        include_prerelease: bool,
        skipped_version: Option<String>,
    ) {
        let mut rt = self.runtime.lock().unwrap_or_else(|e| e.into_inner());
        rt.cache_ttl_secs = cache_ttl_secs;
        rt.include_prerelease = include_prerelease;
        rt.skipped_version = skipped_version;
    }

    /// 進行中のダウンロードにキャンセル要求を出します。
    pub fn cancel_download(&self) {
        self.cancel_flag.store(true, Ordering::Relaxed);
        log::log_if_configured(
            self.config.log_path.as_deref(),
            LogLevel::Info,
            "download: cancellation requested",
        );
    }

    /// 現在のステータスを取得
    pub fn status(&self) -> UpdateStatus {
        self.status
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// ステータス共有ハンドルを取得（UIスレッド等からの監視用）
    pub fn status_handle(&self) -> Arc<Mutex<UpdateStatus>> {
        Arc::clone(&self.status)
    }

    /// 更新があるか確認
    pub fn check(&self, force: bool) -> Result<UpdateCheckResult> {
        *self.status.lock().unwrap_or_else(|e| e.into_inner()) = UpdateStatus::Checking;
        let cfg = self.effective_config();
        match check_for_update(&cfg, force) {
            Ok(UpdateCheckResult::UpdateAvailable {
                latest_release,
                target_asset,
                sha256_asset,
                current_version,
            }) => {
                let res = UpdateCheckResult::UpdateAvailable {
                    current_version,
                    latest_release: latest_release.clone(),
                    target_asset,
                    sha256_asset,
                };
                *self.status.lock().unwrap_or_else(|e| e.into_inner()) =
                    UpdateStatus::UpdateAvailable(*latest_release);
                Ok(res)
            }
            Ok(UpdateCheckResult::UpToDate { current_version }) => {
                *self.status.lock().unwrap_or_else(|e| e.into_inner()) = UpdateStatus::UpToDate;
                Ok(UpdateCheckResult::UpToDate { current_version })
            }
            Err(e) => {
                *self.status.lock().unwrap_or_else(|e| e.into_inner()) =
                    UpdateStatus::Failed(e.to_string());
                Err(e)
            }
        }
    }

    /// 新バージョンのダウンロード＆展開を実行
    ///
    /// `config.require_checksum` が `true`（既定）の場合、チェックサムアセットの未添付・取得失敗・
    /// 対象ファイル名の不一致はいずれもエラーとなり、未検証アーカイブの展開を行いません。
    /// 処理中にエラーが発生した場合は、内部ステータスを [`UpdateStatus::Failed`] に遷移させます。
    pub fn download(
        &self,
        release: &ReleaseInfo,
        target_asset: &AssetInfo,
        sha256_asset: Option<&AssetInfo>,
        staging_parent: Option<&Path>,
    ) -> Result<PathBuf> {
        self.cancel_flag.store(false, Ordering::Relaxed);
        let log_path = self.config.log_path.as_deref();
        log::log_if_configured(
            log_path,
            LogLevel::Info,
            format!(
                "download: start version={} asset={} size={} require_checksum={}",
                release.version, target_asset.name, target_asset.size, self.config.require_checksum
            ),
        );
        let initial_total = (target_asset.size > 0).then_some(target_asset.size);
        *self.status.lock().unwrap_or_else(|e| e.into_inner()) = UpdateStatus::Downloading {
            downloaded: 0,
            total: initial_total,
        };

        let result: Result<PathBuf> = (|| {
            let parent = staging_parent
                .map(PathBuf::from)
                .unwrap_or_else(|| std::env::temp_dir().join("moult_staging"));

            let stage_dir = parent.join(format!("{}_{}", self.config.repo_name, release.version));

            // 期待される SHA-256 チェックサムの取得
            let expected_sha256 = if let Some(sha_asset) = sha256_asset {
                match download::fetch_checksum_content(sha_asset) {
                    Ok(content) => match download::parse_checksum(&content, &target_asset.name) {
                        Some(hash) => {
                            log::log_if_configured(
                                log_path,
                                LogLevel::Info,
                                format!(
                                    "download: checksum fetched from {} (sha256={})",
                                    sha_asset.name, hash
                                ),
                            );
                            Some(hash)
                        }
                        None if self.config.require_checksum => {
                            return Err(MoultError::ChecksumMissing(format!(
                                "No matching SHA-256 entry for '{}' in '{}'",
                                target_asset.name, sha_asset.name
                            )));
                        }
                        None => {
                            log::log_if_configured(
                                log_path,
                                LogLevel::Warn,
                                format!(
                                    "download: no matching SHA-256 entry for '{}' in '{}' (checksum optional)",
                                    target_asset.name, sha_asset.name
                                ),
                            );
                            None
                        }
                    },
                    Err(e) if self.config.require_checksum => return Err(e),
                    Err(e) => {
                        log::log_if_configured(
                            log_path,
                            LogLevel::Warn,
                            format!("download: failed to fetch optional checksum: {e}"),
                        );
                        None
                    }
                }
            } else if self.config.require_checksum {
                return Err(MoultError::ChecksumMissing(format!(
                    "SHA-256 checksum asset is missing for '{}'",
                    target_asset.name
                )));
            } else {
                None
            };

            let status_arc = Arc::clone(&self.status);
            let progress_cb = move |downloaded: u64, total: Option<u64>| {
                *status_arc.lock().unwrap_or_else(|e| e.into_inner()) =
                    UpdateStatus::Downloading { downloaded, total };
            };

            download_and_extract_cancellable(
                target_asset,
                expected_sha256.as_deref(),
                &stage_dir,
                Some(&progress_cb),
                Some(&self.cancel_flag),
            )
        })();

        match result {
            Ok(extract_path) => {
                log::log_if_configured(
                    log_path,
                    LogLevel::Info,
                    format!(
                        "download: verified & extracted version={} staging_dir={}",
                        release.version,
                        extract_path.display()
                    ),
                );
                *self.status.lock().unwrap_or_else(|e| e.into_inner()) =
                    UpdateStatus::ReadyToApply {
                        release: release.clone(),
                        staging_dir: extract_path.clone(),
                    };
                Ok(extract_path)
            }
            Err(MoultError::Cancelled) => {
                log::log_if_configured(
                    log_path,
                    LogLevel::Info,
                    format!("download: cancelled version={}", release.version),
                );
                *self.status.lock().unwrap_or_else(|e| e.into_inner()) =
                    UpdateStatus::UpdateAvailable(release.clone());
                Err(MoultError::Cancelled)
            }
            Err(e) => {
                log::log_if_configured(
                    log_path,
                    LogLevel::Error,
                    format!("download: failed version={}: {e}", release.version),
                );
                *self.status.lock().unwrap_or_else(|e| e.into_inner()) =
                    UpdateStatus::Failed(e.to_string());
                Err(e)
            }
        }
    }

    /// スワップを適用（新バイナリへ置換）
    pub fn apply(&self, staging_dir: &Path) -> Result<()> {
        let log_path = self.config.log_path.as_deref();
        log::log_if_configured(
            log_path,
            LogLevel::Info,
            format!("apply: start staging_dir={}", staging_dir.display()),
        );
        match swap_in_place(staging_dir, &self.config) {
            Ok(()) => {
                log::log_if_configured(log_path, LogLevel::Info, "apply: swap completed");
                *self.status.lock().unwrap_or_else(|e| e.into_inner()) = UpdateStatus::Applied;
                Ok(())
            }
            Err(e) => {
                log::log_if_configured(log_path, LogLevel::Error, format!("apply: failed: {e}"));
                Err(e)
            }
        }
    }

    /// スワップを適用して新プロセスへ即時再起動
    pub fn apply_and_restart(&self, staging_dir: &Path) -> Result<()> {
        self.apply(staging_dir)?;
        log::log_if_configured(
            self.config.log_path.as_deref(),
            LogLevel::Info,
            "restart: spawning updated process (inheriting CLI args)",
        );
        restart_process();
    }

    /// スワップを適用し、指定された起動引数（タブ・ファイル一覧等）を引き継いで即時再起動します。
    pub fn apply_and_restart_with_args(&self, staging_dir: &Path, args: &[OsString]) -> Result<()> {
        self.apply(staging_dir)?;
        log::log_if_configured(
            self.config.log_path.as_deref(),
            LogLevel::Info,
            format!(
                "restart: spawning updated process with {} arg(s)",
                args.len()
            ),
        );
        restart_process_with_args(args);
    }
}
