//! 画像ファイル（SVG および限定ラスター形式）のデコード・テクスチャキャッシュ管理モジュール。
//!
//! 既存の `resvg` パイプライン（[`crate::mermaid::rasterize_svg_to_rgba`]）で SVG を、
//! 軽量構成の `image` クレートで PNG / JPEG / GIF / WebP / BMP / ICO をオンデマンドに読み込み、
//! `egui::TextureHandle` として LRU キャッシュします。

use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use eframe::egui;

/// ラスター画像ファイルの読み込み上限サイズ（32 MiB）。
pub const MAX_IMAGE_FILE_BYTES: usize = 32 * 1024 * 1024;
/// SVG ファイルの読み込み上限サイズ（4 MiB）。
pub const MAX_SVG_FILE_BYTES: usize = 4 * 1024 * 1024;
/// ラスター画像の 1 辺あたりの最大ピクセル数。
pub const MAX_IMAGE_SIDE_PX: u32 = 8192;
/// 保持する画像テクスチャキャッシュの最大件数。
const MAX_IMAGE_CACHE_ENTRIES: usize = 16;

/// プレビュー表示に対応している画像ファイル種別。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFileKind {
    /// SVG ベクター画像（既存 `resvg` で描画）
    Svg,
    /// PNG 画像
    Png,
    /// JPEG 画像
    Jpeg,
    /// GIF 画像（静止画先頭フレーム）
    Gif,
    /// WebP 画像
    Webp,
    /// BMP 画像
    Bmp,
    /// ICO アイコン画像
    Ico,
}

impl ImageFileKind {
    /// SVG ベクター形式かどうかを返します。
    pub fn is_svg(self) -> bool {
        matches!(self, Self::Svg)
    }

    /// ツールバー表示用のフォーマット名を返します。
    pub fn label(self) -> &'static str {
        match self {
            Self::Svg => "SVG",
            Self::Png => "PNG",
            Self::Jpeg => "JPEG",
            Self::Gif => "GIF",
            Self::Webp => "WebP",
            Self::Bmp => "BMP",
            Self::Ico => "ICO",
        }
    }

    /// `image` クレート向けのフォーマットヒントを返します（SVG は `None`）。
    fn to_image_format(self) -> Option<image::ImageFormat> {
        match self {
            Self::Svg => None,
            Self::Png => Some(image::ImageFormat::Png),
            Self::Jpeg => Some(image::ImageFormat::Jpeg),
            Self::Gif => Some(image::ImageFormat::Gif),
            Self::Webp => Some(image::ImageFormat::WebP),
            Self::Bmp => Some(image::ImageFormat::Bmp),
            Self::Ico => Some(image::ImageFormat::Ico),
        }
    }
}

/// パスの拡張子（大文字小文字非区別）から対応画像種別を判定します。
///
/// 未対応または拡張子なしのパスの場合は `None` を返します。
pub fn classify_image_path(path: &Path) -> Option<ImageFileKind> {
    let ext = path.extension()?.to_str()?;
    match ext.to_ascii_lowercase().as_str() {
        "svg" => Some(ImageFileKind::Svg),
        "png" => Some(ImageFileKind::Png),
        "jpg" | "jpeg" => Some(ImageFileKind::Jpeg),
        "gif" => Some(ImageFileKind::Gif),
        "webp" => Some(ImageFileKind::Webp),
        "bmp" => Some(ImageFileKind::Bmp),
        "ico" => Some(ImageFileKind::Ico),
        _ => None,
    }
}

/// 画像ビューアのズームモード。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum ImageZoomMode {
    /// ペイン内に収まるよう自動フィット（既定値）
    #[default]
    Fit,
    /// 原寸（100%）で表示（大きい画像はスクロール可能）
    Actual,
    /// ユーザー指定の任意倍率（0.1 〜 8.0）
    Custom(f32),
}

/// 透過画像背面の背景スタイル。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ImageBackdrop {
    /// 透過が確認しやすい市松模様（既定値）
    #[default]
    Checker,
    /// ダーク単色背景
    Dark,
    /// ライト単色背景
    Light,
}

/// デコード済み RGBA 画像データ。
#[derive(Debug, Clone)]
pub struct DecodedImage {
    /// 実ピクセル幅
    pub width: u32,
    /// 実ピクセル高さ
    pub height: u32,
    /// 論理表示サイズ（px）
    pub logical_size: [f32; 2],
    /// RGBA ピクセル配列（長さ = `width * height * 4`）
    pub rgba: Vec<u8>,
    /// 乗算済みアルファかどうか（`resvg` は `true`、`image` は `false`）
    pub premultiplied: bool,
    /// 元データのバイトサイズ
    pub file_bytes: usize,
}

/// ラスター画像バイト列を RGBA 画像へデコードします。
///
/// 拡張子ヒントと実体フォーマットが不一致の場合は自動判定へフォールバックします。
pub fn decode_raster_image_bytes(
    bytes: &[u8],
    kind: ImageFileKind,
) -> Result<DecodedImage, String> {
    if bytes.is_empty() {
        return Err("画像ファイルが空です".to_string());
    }
    if bytes.len() > MAX_IMAGE_FILE_BYTES {
        return Err(format!(
            "画像ファイルが上限 ({}) を超えています: {}",
            ImageViewerState::format_file_size(MAX_IMAGE_FILE_BYTES),
            ImageViewerState::format_file_size(bytes.len())
        ));
    }

    let dyn_img = match kind.to_image_format() {
        Some(fmt) => image::load_from_memory_with_format(bytes, fmt)
            .or_else(|_| image::load_from_memory(bytes)),
        None => image::load_from_memory(bytes),
    }
    .map_err(|e| format!("画像デコードエラー: {e}"))?;

    let width = dyn_img.width();
    let height = dyn_img.height();
    if width == 0 || height == 0 {
        return Err("画像のサイズが 0px です".to_string());
    }
    if width > MAX_IMAGE_SIDE_PX || height > MAX_IMAGE_SIDE_PX {
        return Err(format!(
            "画像解像度が上限 ({MAX_IMAGE_SIDE_PX}px) を超えています: {width}×{height}"
        ));
    }

    let rgba = dyn_img.to_rgba8().into_raw();
    Ok(DecodedImage {
        width,
        height,
        logical_size: [width as f32, height as f32],
        rgba,
        premultiplied: false,
        file_bytes: bytes.len(),
    })
}

/// SVG 文字列を既存 `resvg` パイプラインで RGBA 画像へラスタライズします。
pub fn decode_svg_str(svg: &str, scale: f32) -> Result<DecodedImage, String> {
    if svg.trim().is_empty() {
        return Err("SVG データが空です".to_string());
    }
    if svg.len() > MAX_SVG_FILE_BYTES {
        return Err(format!(
            "SVG データが上限 ({}) を超えています: {}",
            ImageViewerState::format_file_size(MAX_SVG_FILE_BYTES),
            ImageViewerState::format_file_size(svg.len())
        ));
    }

    let diagram = crate::mermaid::rasterize_svg_to_rgba(svg, scale)?;
    Ok(DecodedImage {
        width: diagram.width,
        height: diagram.height,
        logical_size: diagram.logical_size,
        rgba: diagram.rgba_premultiplied,
        premultiplied: true,
        file_bytes: svg.len(),
    })
}

/// テクスチャキャッシュに保持する 1 画像分のエントリ。
pub struct ImageCacheEntry {
    /// GPU テクスチャハンドル
    pub texture: egui::TextureHandle,
    /// 実ピクセル寸法 `[幅, 高さ]`
    pub pixel_size: [u32; 2],
    /// 論理表示サイズ（px）
    pub logical_size: egui::Vec2,
    /// 元データサイズ（バイト）
    pub file_bytes: usize,
    last_used_seq: u64,
}

/// 中央ペイン画像ビューアの状態およびテクスチャキャッシュ。
#[derive(Default)]
pub struct ImageViewerState {
    /// 現在のズームモード
    pub zoom_mode: ImageZoomMode,
    /// 透過画像背面の背景スタイル
    pub backdrop: ImageBackdrop,
    /// SVG をソーステキスト編集モードで開いているパス集合
    svg_source_paths: HashSet<PathBuf>,
    /// 画像テクスチャ LRU キャッシュ
    entries: HashMap<u64, Result<ImageCacheEntry, String>>,
    access_seq: u64,
}

impl ImageViewerState {
    /// 空の画像ビューア状態を生成します。
    pub fn new() -> Self {
        Self::default()
    }

    /// 指定 SVG パスがソース編集モードかどうかを返します。
    pub fn is_svg_source_mode(&self, path: &Path) -> bool {
        self.svg_source_paths.contains(path)
    }

    /// 指定 SVG パスの「プレビュー表示 / ソース編集モード」を切り替えます。
    pub fn set_svg_source_mode(&mut self, path: PathBuf, source_mode: bool) {
        if source_mode {
            self.svg_source_paths.insert(path);
        } else {
            self.svg_source_paths.remove(&path);
        }
    }

    /// テクスチャキャッシュをすべて破棄します。
    pub fn clear_cache(&mut self) {
        self.entries.clear();
    }

    /// バイト数を読みやすい単位表記（B / KiB / MiB）へ整形します。
    pub fn format_file_size(bytes: usize) -> String {
        if bytes < 1024 {
            format!("{bytes} B")
        } else if bytes < 1024 * 1024 {
            format!("{:.1} KiB", bytes as f64 / 1024.0)
        } else {
            format!("{:.2} MiB", bytes as f64 / (1024.0 * 1024.0))
        }
    }

    /// ラスター画像ファイルをキャッシュ経由で読み込み、テクスチャエントリを返します。
    ///
    /// ファイルサイズおよび更新時刻をキャッシュキーに含めるため、外部変更に自動追従します。
    pub fn get_or_load_raster(
        &mut self,
        ctx: &egui::Context,
        path: &Path,
        kind: ImageFileKind,
    ) -> Result<&ImageCacheEntry, &str> {
        let meta = match std::fs::metadata(path) {
            Ok(m) => m,
            Err(e) => {
                let key = Self::raster_key(path, 0, 0, kind);
                self.entries
                    .insert(key, Err(format!("ファイル情報取得エラー: {e}")));
                return match self.entries.get(&key) {
                    Some(Err(err)) => Err(err.as_str()),
                    _ => Err("ファイル情報取得エラー"),
                };
            }
        };
        let len = meta.len();
        let mtime_ns = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let key = Self::raster_key(path, len, mtime_ns, kind);

        self.access_seq = self.access_seq.wrapping_add(1);
        let seq = self.access_seq;

        if !self.entries.contains_key(&key) {
            self.evict_if_needed();
            let loaded = if len > MAX_IMAGE_FILE_BYTES as u64 {
                Err(format!(
                    "画像ファイルが上限 ({}) を超えています: {}",
                    Self::format_file_size(MAX_IMAGE_FILE_BYTES),
                    Self::format_file_size(len as usize)
                ))
            } else {
                std::fs::read(path)
                    .map_err(|e| format!("画像ファイル読込エラー: {e}"))
                    .and_then(|bytes| decode_raster_image_bytes(&bytes, kind))
                    .map(|img| Self::upload_texture(ctx, key, img, seq))
            };
            self.entries.insert(key, loaded);
        }

        match self.entries.get_mut(&key) {
            Some(Ok(entry)) => {
                entry.last_used_seq = seq;
                Ok(entry)
            }
            Some(Err(err)) => Err(err.as_str()),
            None => Err("画像キャッシュ参照エラー"),
        }
    }

    /// SVG ソース文字列をキャッシュ経由でラスタライズし、テクスチャエントリを返します。
    pub fn get_or_render_svg(
        &mut self,
        ctx: &egui::Context,
        svg_source: &str,
        raster_scale: f32,
    ) -> Result<&ImageCacheEntry, &str> {
        let safe_scale = if raster_scale.is_finite() && raster_scale > 0.0 {
            raster_scale.clamp(0.5, 4.0)
        } else {
            1.0
        };
        let key = Self::svg_key(svg_source, safe_scale);

        self.access_seq = self.access_seq.wrapping_add(1);
        let seq = self.access_seq;

        if !self.entries.contains_key(&key) {
            self.evict_if_needed();
            let rendered = decode_svg_str(svg_source, safe_scale)
                .map(|img| Self::upload_texture(ctx, key, img, seq));
            self.entries.insert(key, rendered);
        }

        match self.entries.get_mut(&key) {
            Some(Ok(entry)) => {
                entry.last_used_seq = seq;
                Ok(entry)
            }
            Some(Err(err)) => Err(err.as_str()),
            None => Err("SVG キャッシュ参照エラー"),
        }
    }

    /// デコード済み画像を `egui` テクスチャとしてアップロードします。
    fn upload_texture(
        ctx: &egui::Context,
        key: u64,
        img: DecodedImage,
        seq: u64,
    ) -> ImageCacheEntry {
        let size = [img.width as usize, img.height as usize];
        let color_image = if img.premultiplied {
            egui::ColorImage::from_rgba_premultiplied(size, &img.rgba)
        } else {
            egui::ColorImage::from_rgba_unmultiplied(size, &img.rgba)
        };
        let texture = ctx.load_texture(
            format!("vivivi_img_{key:016x}"),
            color_image,
            egui::TextureOptions::LINEAR,
        );
        ImageCacheEntry {
            texture,
            pixel_size: [img.width, img.height],
            logical_size: egui::Vec2::new(img.logical_size[0], img.logical_size[1]),
            file_bytes: img.file_bytes,
            last_used_seq: seq,
        }
    }

    /// ラスター画像用キャッシュキーを計算します。
    fn raster_key(path: &Path, len: u64, mtime_ns: u128, kind: ImageFileKind) -> u64 {
        let mut hasher = DefaultHasher::new();
        0u8.hash(&mut hasher);
        path.hash(&mut hasher);
        len.hash(&mut hasher);
        mtime_ns.hash(&mut hasher);
        kind.label().hash(&mut hasher);
        hasher.finish()
    }

    /// SVG 用キャッシュキーを計算します。
    fn svg_key(svg_source: &str, raster_scale: f32) -> u64 {
        let mut hasher = DefaultHasher::new();
        1u8.hash(&mut hasher);
        svg_source.hash(&mut hasher);
        ((raster_scale * 100.0).round() as u32).hash(&mut hasher);
        hasher.finish()
    }

    /// キャッシュ上限超過時にエラーエントリまたは最も古いエントリを退避します。
    fn evict_if_needed(&mut self) {
        if self.entries.len() < MAX_IMAGE_CACHE_ENTRIES {
            return;
        }
        if let Some(&err_key) = self
            .entries
            .iter()
            .find(|(_, v)| v.is_err())
            .map(|(k, _)| k)
        {
            self.entries.remove(&err_key);
            return;
        }
        if let Some(&oldest_key) = self
            .entries
            .iter()
            .filter_map(|(k, v)| v.as_ref().ok().map(|e| (k, e.last_used_seq)))
            .min_by_key(|(_, seq)| *seq)
            .map(|(k, _)| k)
        {
            self.entries.remove(&oldest_key);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn test_classify_image_path_supported_and_unsupported() {
        assert_eq!(
            classify_image_path(Path::new("logo.svg")),
            Some(ImageFileKind::Svg)
        );
        assert_eq!(
            classify_image_path(Path::new("photo.PNG")),
            Some(ImageFileKind::Png)
        );
        assert_eq!(
            classify_image_path(Path::new("a/b/c.jpg")),
            Some(ImageFileKind::Jpeg)
        );
        assert_eq!(
            classify_image_path(Path::new("a/b/c.JPEG")),
            Some(ImageFileKind::Jpeg)
        );
        assert_eq!(
            classify_image_path(Path::new("anim.gif")),
            Some(ImageFileKind::Gif)
        );
        assert_eq!(
            classify_image_path(Path::new("pic.webp")),
            Some(ImageFileKind::Webp)
        );
        assert_eq!(
            classify_image_path(Path::new("old.bmp")),
            Some(ImageFileKind::Bmp)
        );
        assert_eq!(
            classify_image_path(Path::new("favicon.ico")),
            Some(ImageFileKind::Ico)
        );
        assert_eq!(classify_image_path(Path::new("notes.md")), None);
        assert_eq!(classify_image_path(Path::new("src/main.rs")), None);
        assert_eq!(classify_image_path(Path::new("README")), None);
    }

    #[test]
    fn test_decode_svg_str_valid_and_errors() {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="24"><rect width="32" height="24" fill="#ff0000"/></svg>"##;
        let decoded = decode_svg_str(svg, 1.0).expect("正常な SVG がデコードできること");
        assert_eq!(decoded.width, 32);
        assert_eq!(decoded.height, 24);
        assert!(decoded.premultiplied);
        assert_eq!(decoded.rgba.len(), 32 * 24 * 4);

        assert!(decode_svg_str("   ", 1.0).is_err());
        assert!(decode_svg_str("<svg broken", 1.0).is_err());
        let oversized = " ".repeat(MAX_SVG_FILE_BYTES + 1);
        assert!(decode_svg_str(&oversized, 1.0).is_err());
    }

    #[test]
    fn test_decode_raster_image_bytes_png_bmp_jpeg_and_guards() {
        let img = image::RgbaImage::from_fn(4, 3, |x, y| {
            image::Rgba([(x * 60) as u8, (y * 80) as u8, 200, 255])
        });
        let rgb_img = image::RgbImage::from_fn(4, 3, |x, y| {
            image::Rgb([(x * 60) as u8, (y * 80) as u8, 200])
        });

        for (fmt, kind) in [
            (image::ImageFormat::Png, ImageFileKind::Png),
            (image::ImageFormat::Bmp, ImageFileKind::Bmp),
            (image::ImageFormat::Jpeg, ImageFileKind::Jpeg),
        ] {
            let mut buf = Cursor::new(Vec::new());
            if fmt == image::ImageFormat::Jpeg {
                rgb_img
                    .write_to(&mut buf, fmt)
                    .expect("JPEG エンコード成功");
            } else {
                img.write_to(&mut buf, fmt).expect("エンコード成功");
            }
            let decoded =
                decode_raster_image_bytes(buf.get_ref(), kind).expect("デコード成功すること");
            assert_eq!(decoded.width, 4);
            assert_eq!(decoded.height, 3);
            assert!(!decoded.premultiplied);
            assert_eq!(decoded.rgba.len(), 4 * 3 * 4);
        }

        // 拡張子ヒント不一致（実体 PNG に JPEG ヒント）でもフォールバックで読めること
        let mut png_buf = Cursor::new(Vec::new());
        img.write_to(&mut png_buf, image::ImageFormat::Png)
            .expect("PNG エンコード成功");
        let fallback = decode_raster_image_bytes(png_buf.get_ref(), ImageFileKind::Jpeg)
            .expect("フォールバックデコードが成功すること");
        assert_eq!(fallback.width, 4);

        // 異常系
        assert!(decode_raster_image_bytes(&[], ImageFileKind::Png).is_err());
        assert!(decode_raster_image_bytes(b"not an image", ImageFileKind::Png).is_err());
    }
}
