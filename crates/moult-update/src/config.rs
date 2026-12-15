//! moult-update の設定構造体

use std::path::PathBuf;

/// 現在の OS と CPU アーキテクチャから標準アセットフィルタ文字列（例: `"windows-x86_64"`）を生成します。
pub fn default_platform_asset_filter() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}

/// 自動アップデートの設定パラメータ
#[derive(Debug, Clone)]
pub struct UpdateConfig {
    /// GitHub リポジトリ所有者 (例: "tkshnkgwr")
    pub repo_owner: String,
    /// GitHub リポジトリ名 (例: "vivivi")
    pub repo_name: String,
    /// 現在稼働中のバージョン (例: "0.9.14")
    pub current_version: String,
    /// 更新対象の実行ファイル名 (例: "vivivi-gui.exe" または "vivivi.exe")
    pub target_bin_name: String,
    /// 同時に一括同期するペア実行ファイル名 (例: Some("vivivi.exe"))
    pub pair_bin_name: Option<String>,
    /// アセット選定用フィルタ文字列 (例: "windows-x86_64")
    pub asset_filter: Option<String>,
    /// キャッシュ保存ディレクトリ (未指定時はシステム一時ディレクトリ)
    pub cache_dir: Option<PathBuf>,
    /// キャッシュ有効秒数 (デフォルト: 86400秒 = 24時間)
    pub cache_ttl_secs: u64,
    /// SHA-256 チェックサム検証を必須とするか (デフォルト: true)
    pub require_checksum: bool,
    /// GitHub API ベース URL (未指定時は `"https://api.github.com"`)
    pub api_base_url: Option<String>,
    /// プレリリース版（alpha / beta / rc）も更新対象に含めるか (デフォルト: false)
    pub include_prerelease: bool,
    /// ユーザーがスキップ指定したバージョン (例: Some("1.4.0"))
    pub skipped_version: Option<String>,
    /// 一時的なネットワーク失敗時の最大リトライ回数 (デフォルト: 2)
    pub max_retries: u32,
    /// アップデート処理ログの出力先ファイルパス (未指定時はログ出力なし)
    pub log_path: Option<PathBuf>,
}

impl UpdateConfig {
    /// 新規設定を生成
    pub fn new(
        repo_owner: impl Into<String>,
        repo_name: impl Into<String>,
        current_version: impl Into<String>,
        target_bin_name: impl Into<String>,
    ) -> Self {
        Self {
            repo_owner: repo_owner.into(),
            repo_name: repo_name.into(),
            current_version: current_version.into(),
            target_bin_name: target_bin_name.into(),
            pair_bin_name: None,
            asset_filter: None,
            cache_dir: None,
            cache_ttl_secs: 86400,
            require_checksum: true,
            api_base_url: None,
            include_prerelease: false,
            skipped_version: None,
            max_retries: 2,
            log_path: None,
        }
    }

    /// ペアバイナリ名（GUI/TUIの相方）を設定
    pub fn with_pair_bin(mut self, pair_bin_name: impl Into<String>) -> Self {
        self.pair_bin_name = Some(pair_bin_name.into());
        self
    }

    /// ダウンロード対象アーカイブの判定文字列を設定
    pub fn with_asset_filter(mut self, filter: impl Into<String>) -> Self {
        self.asset_filter = Some(filter.into());
        self
    }

    /// 照会キャッシュの保存先ディレクトリを設定
    pub fn with_cache_dir(mut self, path: impl Into<PathBuf>) -> Self {
        self.cache_dir = Some(path.into());
        self
    }

    /// キャッシュ有効秒数を設定
    pub fn with_cache_ttl_secs(mut self, ttl: u64) -> Self {
        self.cache_ttl_secs = ttl;
        self
    }

    /// SHA-256 チェックサム検証を必須とするかを設定（既定は `true`）
    pub fn with_require_checksum(mut self, require: bool) -> Self {
        self.require_checksum = require;
        self
    }

    /// GitHub API ベース URL を差し替えます（ローカルモックサーバー検証やエンタープライズ向け）
    pub fn with_api_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.api_base_url = Some(base_url.into());
        self
    }

    /// プレリリース版（alpha / beta / rc）を更新対象に含めるかを設定します
    pub fn with_include_prerelease(mut self, include: bool) -> Self {
        self.include_prerelease = include;
        self
    }

    /// 自動通知をスキップするバージョンを設定します
    pub fn with_skipped_version(mut self, version: Option<String>) -> Self {
        self.skipped_version = version;
        self
    }

    /// 一時的ネットワーク失敗時の最大リトライ回数を設定します
    pub fn with_max_retries(mut self, retries: u32) -> Self {
        self.max_retries = retries;
        self
    }

    /// アップデート処理ログの出力先ファイルパスを設定します
    pub fn with_log_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.log_path = Some(path.into());
        self
    }
}
