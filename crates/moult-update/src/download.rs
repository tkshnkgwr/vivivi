//! アセットのストリーミングダウンロード、SHA-256 チェックサム検証、ZIP展開

use crate::check::AssetInfo;
use crate::error::{MoultError, Result};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

/// ダウンロード進捗の通知用コールバックトレイト
pub trait ProgressCallback: Fn(u64, Option<u64>) + Send + Sync {}
impl<F: Fn(u64, Option<u64>) + Send + Sync> ProgressCallback for F {}

/// チェックサム文字列を取得（SHA256SUMS や .sha256 ファイルの内容から対象ファイル名のハッシュを抽出）
pub fn parse_checksum(content: &str, target_filename: &str) -> Option<String> {
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }

        // 行フォーマット1: "<hash>  <filename>" または "<hash> *<filename>"
        if parts.len() >= 2 {
            let hash = parts[0];
            let fname = parts[1].trim_start_matches('*');
            if fname.eq_ignore_ascii_case(target_filename) {
                return Some(hash.to_lowercase());
            }
        }

        // 行フォーマット2: ファイル全体がハッシュ値のみ（単体 .sha256 ファイル）
        if parts.len() == 1 && parts[0].len() == 64 {
            return Some(parts[0].to_lowercase());
        }
    }
    None
}

/// チェックサムアセットの内容をダウンロードして取得
pub fn fetch_checksum_content(sha256_asset: &AssetInfo) -> Result<String> {
    let agent = crate::build_http_agent(30);
    let mut response = agent
        .get(&sha256_asset.download_url)
        .header(
            "User-Agent",
            &format!("moult-update/{}", env!("CARGO_PKG_VERSION")),
        )
        .call()
        .map_err(|e| MoultError::Network(format!("Failed to fetch checksum: {}", e)))?;

    response
        .body_mut()
        .read_to_string()
        .map_err(|e| MoultError::Network(format!("Failed to read checksum content: {}", e)))
}

/// アセットを一時ディレクトリへダウンロードし、SHA-256 検証を実施後、ZIP解凍する
pub fn download_and_extract(
    asset: &AssetInfo,
    expected_sha256: Option<&str>,
    dest_dir: &Path,
    on_progress: Option<&dyn ProgressCallback>,
) -> Result<PathBuf> {
    download_and_extract_cancellable(asset, expected_sha256, dest_dir, on_progress, None)
}

/// キャンセルフラグ付きでアセットを一時ディレクトリへダウンロードし、SHA-256 検証後に ZIP 解凍します。
pub fn download_and_extract_cancellable(
    asset: &AssetInfo,
    expected_sha256: Option<&str>,
    dest_dir: &Path,
    on_progress: Option<&dyn ProgressCallback>,
    cancel_flag: Option<&AtomicBool>,
) -> Result<PathBuf> {
    if cancel_flag.is_some_and(|f| f.load(Ordering::Relaxed)) {
        return Err(MoultError::Cancelled);
    }

    fs::create_dir_all(dest_dir)?;

    /// ダウンロード途中の失敗や早期リターン時に未検証アーカイブを残さないための RAII ガード。
    struct TempFileGuard {
        path: PathBuf,
        armed: bool,
    }
    impl Drop for TempFileGuard {
        fn drop(&mut self) {
            if self.armed {
                let _ = fs::remove_file(&self.path);
            }
        }
    }

    let archive_path = dest_dir.join(&asset.name);
    let mut archive_guard = TempFileGuard {
        path: archive_path.clone(),
        armed: true,
    };
    let mut file = File::create(&archive_path)?;

    let agent = crate::build_http_agent(120);
    let response = agent
        .get(&asset.download_url)
        .header(
            "User-Agent",
            &format!("moult-update/{}", env!("CARGO_PKG_VERSION")),
        )
        .call()
        .map_err(|e| MoultError::Network(format!("Failed to download {}: {}", asset.name, e)))?;

    let total_size = response
        .headers()
        .get("Content-Length")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok())
        .or(if asset.size > 0 {
            Some(asset.size)
        } else {
            None
        });

    let mut reader = response.into_body().into_reader();
    let mut buffer = [0u8; 16384]; // 16KB チャンク
    let mut downloaded: u64 = 0;
    let mut hasher = Sha256::new();

    loop {
        if cancel_flag.is_some_and(|f| f.load(Ordering::Relaxed)) {
            drop(file);
            let _ = fs::remove_file(&archive_path);
            return Err(MoultError::Cancelled);
        }

        let bytes_read = reader
            .read(&mut buffer)
            .map_err(|e| MoultError::Network(format!("Download stream read error: {}", e)))?;

        if bytes_read == 0 {
            break;
        }

        file.write_all(&buffer[..bytes_read])?;
        hasher.update(&buffer[..bytes_read]);
        downloaded += bytes_read as u64;

        if let Some(cb) = on_progress {
            cb(downloaded, total_size);
        }
    }

    file.flush()?;
    drop(file);

    // SHA-256 チェックサムの照合
    let digest = hasher.finalize();
    let mut calculated_hash = String::with_capacity(digest.len() * 2);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut calculated_hash, "{b:02x}");
    }
    if let Some(expected) = expected_sha256 {
        let clean_expected = expected.trim().to_lowercase();
        if clean_expected != calculated_hash {
            let _ = fs::remove_file(&archive_path);
            return Err(MoultError::ChecksumMismatch {
                expected: clean_expected,
                actual: calculated_hash,
            });
        }
    }

    // ZIP 展開
    let extract_dir = dest_dir.join("extracted");
    extract_zip(&archive_path, &extract_dir)?;

    // 元アーカイブは RAII ガード（Drop）により確実に削除される
    archive_guard.armed = true;
    drop(archive_guard);

    Ok(extract_dir)
}

/// ZIP 展開時の合計最大バイト数上限（Zip Bomb 防御: 512 MiB）。
const MAX_ZIP_EXTRACTED_BYTES: u64 = 512 * 1024 * 1024;

/// ZIP 展開時の最大エントリ数上限（Zip Bomb 防御）。
const MAX_ZIP_ENTRY_COUNT: usize = 4096;

/// ZIP アーカイブを安全に解凍（Zip Slip ＆ Zip Bomb 脆弱性保護）
pub fn extract_zip(archive_path: &Path, extract_to: &Path) -> Result<()> {
    fs::create_dir_all(extract_to)?;

    let file = File::open(archive_path)?;
    let reader = BufReader::new(file);
    let mut archive = zip::ZipArchive::new(reader)
        .map_err(|e| MoultError::Zip(format!("Failed to read zip archive: {}", e)))?;

    if archive.len() > MAX_ZIP_ENTRY_COUNT {
        return Err(MoultError::Zip(format!(
            "Zip archive contains too many entries: {} > {}",
            archive.len(),
            MAX_ZIP_ENTRY_COUNT
        )));
    }

    let mut total_extracted: u64 = 0;

    for i in 0..archive.len() {
        let entry = archive
            .by_index(i)
            .map_err(|e| MoultError::Zip(format!("Failed to inspect zip entry {}: {}", i, e)))?;

        let enclosed_name = entry
            .enclosed_name()
            .ok_or_else(|| {
                MoultError::Zip(format!("Malicious zip path traversal: {:?}", entry.name()))
            })?
            .to_path_buf();

        let out_path = extract_to.join(enclosed_name);

        if entry.is_dir() {
            fs::create_dir_all(&out_path)?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)?;
            }
            let remaining = MAX_ZIP_EXTRACTED_BYTES.saturating_sub(total_extracted);
            let mut limited = entry.take(remaining.saturating_add(1));
            let mut out_file = File::create(&out_path)?;
            let written = std::io::copy(&mut limited, &mut out_file)
                .map_err(|e| MoultError::Zip(format!("Failed to extract {:?}: {}", out_path, e)))?;
            total_extracted = total_extracted.saturating_add(written);
            if total_extracted > MAX_ZIP_EXTRACTED_BYTES {
                drop(out_file);
                let _ = fs::remove_file(&out_path);
                return Err(MoultError::Zip(format!(
                    "Zip archive exceeded maximum extracted size limit ({} bytes)",
                    MAX_ZIP_EXTRACTED_BYTES
                )));
            }
        }
    }

    Ok(())
}
