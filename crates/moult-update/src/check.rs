//! GitHub Releases API 照会およびバージョン判定ロジック

use crate::config::UpdateConfig;
use crate::error::{MoultError, Result};
use semver::Version;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// GitHub Release の情報
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReleaseInfo {
    /// バージョン文字列 (例: "0.9.15")
    pub version: String,
    /// Git タグ名 (例: "v0.9.15")
    pub tag_name: String,
    /// リリースタイトル
    pub name: String,
    /// リリースノート本文 (Markdown)
    pub body: String,
    /// GitHub リリース Web ページ URL
    pub html_url: String,
    /// 添付アセット一覧
    pub assets: Vec<AssetInfo>,
    /// 公開日時
    pub published_at: Option<String>,
}

/// 添付アセットの情報
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AssetInfo {
    /// ファイル名 (例: "vivivi-windows-x86_64.zip")
    pub name: String,
    /// 直接ダウンロード URL
    pub download_url: String,
    /// ファイルサイズ (バイト数)
    pub size: u64,
}

/// アップデート照会結果
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateCheckResult {
    /// 既に最新版を利用中
    UpToDate {
        /// 現在のバージョン
        current_version: String,
    },
    /// 新バージョンが利用可能
    UpdateAvailable {
        /// 現在のバージョン
        current_version: String,
        /// 最新リリースの情報
        latest_release: Box<ReleaseInfo>,
        /// ダウンロード対象のアセット
        target_asset: AssetInfo,
        /// チェックサムアセット (存在する場合)
        sha256_asset: Option<AssetInfo>,
    },
}

#[derive(Debug, Serialize, Deserialize)]
struct CacheEntry {
    timestamp: u64,
    #[serde(default)]
    etag: Option<String>,
    release: ReleaseInfo,
}

#[derive(Debug, Deserialize)]
struct GithubReleaseResponse {
    tag_name: String,
    name: Option<String>,
    body: Option<String>,
    html_url: String,
    published_at: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    assets: Vec<GithubAssetResponse>,
}

#[derive(Debug, Deserialize)]
struct GithubAssetResponse {
    name: String,
    browser_download_url: String,
    size: u64,
}

/// 現在時刻の UNIX エポック秒を取得
fn current_unix_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// キャッシュファイルのパスを取得
fn get_cache_file_path(config: &UpdateConfig) -> PathBuf {
    let dir = config.cache_dir.clone().unwrap_or_else(|| {
        std::env::temp_dir().join(format!(
            "{}_{}_update_cache",
            config.repo_owner, config.repo_name
        ))
    });
    let file_name = if config.include_prerelease {
        "latest_prerelease.json"
    } else {
        "latest_release.json"
    };
    dir.join(file_name)
}

/// キャッシュエントリをそのまま読み込む（TTL 切れでも ETag 再利用のために参照）
fn read_cache_entry(cache_path: &Path) -> Option<CacheEntry> {
    if !cache_path.exists() {
        return None;
    }
    let content = fs::read_to_string(cache_path).ok()?;
    serde_json::from_str(&content).ok()
}

/// キャッシュエントリが TTL 内か判定
fn is_cache_fresh(entry: &CacheEntry, ttl_secs: u64) -> bool {
    if ttl_secs == 0 {
        return false;
    }
    let now = current_unix_timestamp();
    now >= entry.timestamp && (now - entry.timestamp) < ttl_secs
}

/// キャッシュへリリース情報と ETag を保存
fn write_cache(cache_path: &Path, release: &ReleaseInfo, etag: Option<String>) {
    if let Some(parent) = cache_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let entry = CacheEntry {
        timestamp: current_unix_timestamp(),
        etag,
        release: release.clone(),
    };
    if let Ok(content) = serde_json::to_string_pretty(&entry) {
        let _ = fs::write(cache_path, content);
    }
}

/// GitHub API レスポンスから ReleaseInfo を構築
fn parse_github_response(resp: GithubReleaseResponse) -> Result<ReleaseInfo> {
    let raw_ver = resp.tag_name.trim_start_matches('v').trim();
    let version = Version::parse(raw_ver)
        .map_err(|e| MoultError::VersionParse(format!("{}: {}", raw_ver, e)))?
        .to_string();

    let assets = resp
        .assets
        .into_iter()
        .map(|a| AssetInfo {
            name: a.name,
            download_url: a.browser_download_url,
            size: a.size,
        })
        .collect();

    Ok(ReleaseInfo {
        version,
        tag_name: resp.tag_name,
        name: resp.name.unwrap_or_default(),
        body: resp.body.unwrap_or_default(),
        html_url: resp.html_url,
        assets,
        published_at: resp.published_at,
    })
}

/// 内部取得結果（304 Not Modified または新規 ReleaseInfo + ETag）
enum FetchOutcome {
    NotModified,
    Fetched {
        release: ReleaseInfo,
        etag: Option<String>,
    },
}

/// GitHub API を ETag・リトライ付きで呼び出す内部関数
fn fetch_latest_with_etag(
    config: &UpdateConfig,
    if_none_match: Option<&str>,
) -> Result<FetchOutcome> {
    let base = config
        .api_base_url
        .as_deref()
        .unwrap_or("https://api.github.com")
        .trim_end_matches('/');
    let url = if config.include_prerelease {
        format!(
            "{base}/repos/{}/{}/releases?per_page=10",
            config.repo_owner, config.repo_name
        )
    } else {
        format!(
            "{base}/repos/{}/{}/releases/latest",
            config.repo_owner, config.repo_name
        )
    };

    let user_agent = format!("moult-update/{}", env!("CARGO_PKG_VERSION"));
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(30)))
        .build()
        .into();

    let mut last_err: Option<MoultError> = None;
    for attempt in 0..=config.max_retries {
        let mut req = agent
            .get(&url)
            .header("User-Agent", &user_agent)
            .header("Accept", "application/vnd.github.v3+json");
        if let Some(etag) = if_none_match {
            req = req.header("If-None-Match", etag);
        }

        match req.call() {
            Ok(mut response) => {
                if response.status().as_u16() == 304 {
                    return Ok(FetchOutcome::NotModified);
                }
                let etag = response
                    .headers()
                    .get("etag")
                    .and_then(|v| v.to_str().ok())
                    .map(|s| s.to_string());

                if config.include_prerelease {
                    let releases: Vec<GithubReleaseResponse> = response
                        .body_mut()
                        .read_json()
                        .map_err(|e| MoultError::Json(e.to_string()))?;
                    let chosen = releases.into_iter().find(|r| !r.draft).ok_or_else(|| {
                        MoultError::Json("No non-draft releases found".to_string())
                    })?;
                    let _ = chosen.prerelease;
                    let release = parse_github_response(chosen)?;
                    return Ok(FetchOutcome::Fetched { release, etag });
                } else {
                    let github_resp: GithubReleaseResponse = response
                        .body_mut()
                        .read_json()
                        .map_err(|e| MoultError::Json(e.to_string()))?;
                    let release = parse_github_response(github_resp)?;
                    return Ok(FetchOutcome::Fetched { release, etag });
                }
            }
            Err(ureq::Error::StatusCode(304)) => return Ok(FetchOutcome::NotModified),
            Err(ureq::Error::StatusCode(code)) => {
                let err = MoultError::Http(code, format!("HTTP {code}"));
                // 5xx 以外はリトライせず即座にエラー返却
                if code < 500 || attempt == config.max_retries {
                    return Err(err);
                }
                last_err = Some(err);
            }
            Err(other) => {
                let err = MoultError::Network(other.to_string());
                if attempt == config.max_retries {
                    return Err(err);
                }
                last_err = Some(err);
            }
        }

        std::thread::sleep(std::time::Duration::from_millis(200 * (attempt as u64 + 1)));
    }

    Err(last_err.unwrap_or_else(|| MoultError::Network("Unknown network error".to_string())))
}

/// GitHub API を実際に呼び出して最新リリースを取得
pub fn fetch_latest_release_from_github(config: &UpdateConfig) -> Result<ReleaseInfo> {
    match fetch_latest_with_etag(config, None)? {
        FetchOutcome::Fetched { release, .. } => Ok(release),
        FetchOutcome::NotModified => Err(MoultError::Network(
            "Unexpected 304 Not Modified without ETag".to_string(),
        )),
    }
}

/// 最新リリースが存在するか確認し、アップデート判定を実施
pub fn check_for_update(config: &UpdateConfig, force: bool) -> Result<UpdateCheckResult> {
    let cache_path = get_cache_file_path(config);
    let cached_entry = read_cache_entry(&cache_path);

    let release = if !force
        && let Some(ref entry) = cached_entry
        && is_cache_fresh(entry, config.cache_ttl_secs)
    {
        entry.release.clone()
    } else {
        let etag = cached_entry.as_ref().and_then(|e| e.etag.as_deref());
        match fetch_latest_with_etag(config, etag)? {
            FetchOutcome::NotModified => {
                if let Some(entry) = cached_entry {
                    // キャッシュのタイムスタンプのみ更新して再利用
                    write_cache(&cache_path, &entry.release, entry.etag);
                    entry.release
                } else {
                    fetch_latest_release_from_github(config)?
                }
            }
            FetchOutcome::Fetched { release, etag } => {
                write_cache(&cache_path, &release, etag);
                release
            }
        }
    };

    let cur_str = config.current_version.trim_start_matches('v').trim();
    let current_ver = Version::parse(cur_str)
        .map_err(|e| MoultError::VersionParse(format!("{}: {}", cur_str, e)))?;

    let latest_ver = Version::parse(&release.version)
        .map_err(|e| MoultError::VersionParse(format!("{}: {}", release.version, e)))?;

    if latest_ver <= current_ver {
        return Ok(UpdateCheckResult::UpToDate {
            current_version: config.current_version.clone(),
        });
    }

    // 自動チェック時にスキップ指定バージョンと一致する場合は通知を抑止
    if !force
        && let Some(ref skipped) = config.skipped_version
        && skipped.trim_start_matches('v').trim() == release.version
    {
        return Ok(UpdateCheckResult::UpToDate {
            current_version: config.current_version.clone(),
        });
    }

    // 対象アセットの特定
    let filter = config.asset_filter.as_deref().unwrap_or("windows");
    let target_asset = release
        .assets
        .iter()
        .find(|a| {
            let n = a.name.to_lowercase();
            n.contains(&filter.to_lowercase()) && n.ends_with(".zip")
        })
        .or_else(|| {
            // フィルタで見つからない場合、任意の .zip を探索
            release
                .assets
                .iter()
                .find(|a| a.name.to_lowercase().ends_with(".zip"))
        })
        .cloned()
        .ok_or_else(|| MoultError::AssetNotFound {
            pattern: filter.to_string(),
        })?;

    // チェックサムアセットの特定 (例: .sha256 または SHA256SUMS)
    let sha256_asset = release
        .assets
        .iter()
        .find(|a| {
            let n = a.name.to_lowercase();
            n.ends_with(".sha256") || n.contains("sha256")
        })
        .cloned();

    Ok(UpdateCheckResult::UpdateAvailable {
        current_version: config.current_version.clone(),
        latest_release: Box::new(release),
        target_asset,
        sha256_asset,
    })
}
