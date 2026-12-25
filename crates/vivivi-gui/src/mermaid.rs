//! Mermaid 図の SVG 生成・ラスタライズ・テクスチャキャッシュモジュール。
//!
//! `mermaid-rs-renderer`（純粋 Rust）と `resvg` を用い、外部ブラウザや Node.js に依存せず
//! 完全オフライン・数ミリ秒で Mermaid コードブロックを `egui` テクスチャへ変換します。
//! フォント DB は初回描画時にのみ遅延初期化するため、アプリ起動速度への影響はありません。

use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, OnceLock};

use eframe::egui;
use resvg::{tiny_skia, usvg};

use crate::theme::GuiPalette;

/// ラスタライズ後の最大辺ピクセル数（異常に巨大な図による OOM・フリーズ防止）。
pub const MAX_RASTER_SIDE_PX: u32 = 4096;

/// テクスチャキャッシュの最大保持エントリ数（VRAM 肥大化防止）。
const MAX_CACHE_ENTRIES: usize = 48;

/// 1 ブロックあたりの最大許容ソースバイト数（異常巨大入力ガード）。
const MAX_SOURCE_BYTES: usize = 128 * 1024;

/// 遅延初期化されるフォント DB と優先ファミリー名。
struct MermaidFontResources {
    db: Arc<usvg::fontdb::Database>,
    primary_family: Option<String>,
}

static MERMAID_FONTS: OnceLock<MermaidFontResources> = OnceLock::new();

/// `vivivi-gui` の優先フォント候補を `usvg::fontdb::Database` へ遅延ロードします。
///
/// Windows システムフォント全体の走査を避け、[`crate::fonts::collect_candidate_paths`] が
/// 収集した PlemolJP / BIZ UDゴシック / Consolas / MS Gothic のみを読み込むことで、
/// 高速起動と日本語ラベルの文字化け防止を両立します。
fn font_resources() -> &'static MermaidFontResources {
    MERMAID_FONTS.get_or_init(|| {
        let mut db = usvg::fontdb::Database::new();
        let candidates = crate::fonts::collect_candidate_paths();
        let mut loaded_families: Vec<String> = Vec::new();

        for (tag, path) in &candidates {
            let before = db.len();
            if db.load_font_file(path).is_ok() && db.len() > before {
                // 新規ロードされたフェイスのファミリー名を抽出
                for face in db.faces().skip(before) {
                    if let Some((fam, _)) = face.families.first()
                        && !loaded_families.contains(fam)
                    {
                        loaded_families.push(fam.clone());
                    }
                }
                // PlemolJP 等の日本語等幅フォントが 1 つ入ったら十分（残りのフォールバックのみ継続）
                if tag.contains("PlemolJP") && !loaded_families.is_empty() {
                    break;
                }
            }
        }

        // フォールバックとして BIZ UDゴシック / MS Gothic も登録（未ロードの場合）
        if loaded_families.is_empty() {
            for (_, path) in &candidates {
                let before = db.len();
                if db.load_font_file(path).is_ok() && db.len() > before {
                    for face in db.faces().skip(before) {
                        if let Some((fam, _)) = face.families.first()
                            && !loaded_families.contains(fam)
                        {
                            loaded_families.push(fam.clone());
                        }
                    }
                }
            }
        }

        let primary_family = loaded_families.first().cloned();
        if let Some(ref fam) = primary_family {
            db.set_sans_serif_family(fam.clone());
            db.set_serif_family(fam.clone());
            db.set_monospace_family(fam.clone());
        }

        MermaidFontResources {
            db: Arc::new(db),
            primary_family,
        }
    })
}

/// `egui::Color32` を `#RRGGBB` 形式の CSS カラー文字列へ変換します。
fn color_to_hex(c: egui::Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
}

/// [`GuiPalette`] から `mermaid-rs-renderer` 用の [`mermaid_rs_renderer::Theme`] を構築します。
fn build_mermaid_theme(pal: &GuiPalette) -> mermaid_rs_renderer::Theme {
    let mut theme = mermaid_rs_renderer::Theme::modern();

    let font_res = font_resources();
    if let Some(ref primary) = font_res.primary_family {
        theme.font_family = format!("\"{primary}\", sans-serif");
    } else {
        theme.font_family = "sans-serif".to_string();
    }
    theme.font_size = 14.0;

    let node_fill = if pal.is_dark {
        GuiPalette::blend(pal.bg_panel, pal.bg_statusline, 0.75)
    } else {
        GuiPalette::blend(pal.bg_editor, pal.bg_panel, 0.45)
    };
    let secondary_fill = if pal.is_dark {
        GuiPalette::blend(pal.bg_panel, pal.bg_selection, 0.55)
    } else {
        GuiPalette::blend(pal.bg_panel, pal.bg_selection, 0.35)
    };
    let cluster_bg = if pal.is_dark {
        GuiPalette::blend(pal.bg_editor, pal.bg_panel, 0.6)
    } else {
        GuiPalette::blend(pal.bg_editor, pal.bg_panel, 0.7)
    };
    let note_bg = if pal.is_dark {
        GuiPalette::blend(pal.bg_panel, pal.accent_yellow, 0.22)
    } else {
        GuiPalette::blend(pal.bg_editor, pal.accent_yellow, 0.20)
    };

    theme.background = color_to_hex(pal.bg_panel);
    theme.primary_color = color_to_hex(node_fill);
    theme.primary_text_color = color_to_hex(pal.fg_text);
    theme.primary_border_color = color_to_hex(pal.accent_blue);
    theme.line_color = color_to_hex(pal.accent_cyan);
    theme.secondary_color = color_to_hex(secondary_fill);
    theme.tertiary_color = color_to_hex(pal.bg_editor);
    theme.edge_label_background = color_to_hex(pal.bg_panel);
    theme.cluster_background = color_to_hex(cluster_bg);
    theme.cluster_border = color_to_hex(pal.border);
    theme.text_color = color_to_hex(pal.fg_text);

    theme.sequence_actor_fill = color_to_hex(node_fill);
    theme.sequence_actor_border = color_to_hex(pal.accent_blue);
    theme.sequence_actor_line = color_to_hex(pal.fg_dimmed);
    theme.sequence_note_fill = color_to_hex(note_bg);
    theme.sequence_note_border = color_to_hex(pal.accent_yellow);
    theme.sequence_activation_fill = color_to_hex(secondary_fill);
    theme.sequence_activation_border = color_to_hex(pal.accent_purple);

    theme.pie_title_text_color = color_to_hex(pal.fg_text);
    theme.pie_section_text_color = color_to_hex(pal.fg_text);
    theme.pie_legend_text_color = color_to_hex(pal.fg_text);
    theme.pie_stroke_color = color_to_hex(pal.border);
    theme.pie_outer_stroke_color = color_to_hex(pal.border);

    theme
}

/// 先頭の `%%{...}%%` 初期化ディレクティブ行を取り除いたソースを返します（フォールバック用）。
fn strip_leading_init_directives(code: &str) -> Option<String> {
    let mut stripped = false;
    let mut out = Vec::new();
    for line in code.lines() {
        let trimmed = line.trim();
        if !stripped && trimmed.starts_with("%%{") && trimmed.ends_with("}%%") {
            stripped = true;
            continue;
        }
        out.push(line);
    }
    if stripped { Some(out.join("\n")) } else { None }
}

/// Mermaid ソース文字列を現在のテーマ配色に応じた SVG 文字列へ変換します。
///
/// # エラー
/// - ソースが空または最大サイズ（128 KiB）を超える場合
/// - `mermaid-rs-renderer` による構文解析に失敗した場合
///
/// # Examples
/// ```
/// use vivivi_app::theme::Theme;
/// use vivivi_gui::mermaid::render_mermaid_to_svg;
/// use vivivi_gui::GuiPalette;
///
/// let pal = GuiPalette::from_theme(&Theme::builtin_tokyo_night());
/// let svg = render_mermaid_to_svg("flowchart LR\n  A[開始] --> B[終了]", &pal).unwrap();
/// assert!(svg.contains("<svg"));
/// ```
pub fn render_mermaid_to_svg(code: &str, pal: &GuiPalette) -> Result<String, String> {
    if code.trim().is_empty() {
        return Err("Mermaid コードが空です".to_string());
    }
    if code.len() > MAX_SOURCE_BYTES {
        return Err(format!(
            "Mermaid コードが大きすぎます（{} バイト > 上限 {} バイト）",
            code.len(),
            MAX_SOURCE_BYTES
        ));
    }

    let parsed = match mermaid_rs_renderer::parse_mermaid(code) {
        Ok(p) => p,
        Err(first_err) => {
            if let Some(cleaned) = strip_leading_init_directives(code) {
                mermaid_rs_renderer::parse_mermaid(&cleaned)
                    .map_err(|_| format!("Mermaid 構文エラー: {first_err}"))?
            } else {
                return Err(format!("Mermaid 構文エラー: {first_err}"));
            }
        }
    };

    let theme = build_mermaid_theme(pal);
    let config = mermaid_rs_renderer::LayoutConfig::default();
    let layout = mermaid_rs_renderer::compute_layout(&parsed.graph, &theme, &config);
    let svg = mermaid_rs_renderer::render_svg(&layout, &theme, &config);
    if !svg.contains("<svg") {
        return Err("SVG の生成結果が空です".to_string());
    }
    Ok(svg)
}

/// SVG 文字列をラスタライズした結果（Premultiplied RGBA）。
#[derive(Debug, Clone)]
pub struct RasterizedDiagram {
    /// ラスタライズ後の画像幅（物理ピクセル）
    pub width: u32,
    /// ラスタライズ後の画像高さ（物理ピクセル）
    pub height: u32,
    /// SVG 本来の論理サイズ `[width, height]`（ポイント単位）
    pub logical_size: [f32; 2],
    /// Premultiplied RGBA バイト列（長さ = `width * height * 4`）
    pub rgba_premultiplied: Vec<u8>,
}

/// ラスタライズ倍率を有限値かつ安全な範囲（0.5〜4.0）へ正規化します。
fn sanitize_scale(scale: f32) -> f32 {
    if scale.is_finite() {
        scale.clamp(0.5, 4.0)
    } else {
        1.0
    }
}

/// SVG 文字列を指定スケールで Premultiplied RGBA ビットマップへラスタライズします。
///
/// 長辺は自動的に [`MAX_RASTER_SIDE_PX`]（4096px）以下へクランプされます。
///
/// # エラー
/// - SVG パース失敗、サイズ 0、またはピクセルバッファ確保失敗時
///
/// # Examples
/// ```
/// use vivivi_app::theme::Theme;
/// use vivivi_gui::mermaid::{rasterize_svg_to_rgba, render_mermaid_to_svg};
/// use vivivi_gui::GuiPalette;
///
/// let pal = GuiPalette::from_theme(&Theme::builtin_tokyo_night());
/// let svg = render_mermaid_to_svg("flowchart TD\n  A --> B", &pal).unwrap();
/// let img = rasterize_svg_to_rgba(&svg, 1.0).unwrap();
/// assert!(img.width > 0 && img.height > 0);
/// assert_eq!(img.rgba_premultiplied.len(), (img.width * img.height * 4) as usize);
/// ```
pub fn rasterize_svg_to_rgba(svg: &str, scale: f32) -> Result<RasterizedDiagram, String> {
    let font_res = font_resources();
    let mut opts = usvg::Options {
        fontdb: Arc::clone(&font_res.db),
        ..Default::default()
    };
    if let Some(ref primary) = font_res.primary_family {
        opts.font_family = primary.clone();
    }

    let tree = usvg::Tree::from_str(svg, &opts).map_err(|e| format!("SVG 解析エラー: {e}"))?;
    let svg_size = tree.size();
    let logical_w = svg_size.width().max(1.0);
    let logical_h = svg_size.height().max(1.0);

    let safe_scale = sanitize_scale(scale);
    let max_dim = logical_w.max(logical_h) * safe_scale;
    let clamped_scale = if max_dim > MAX_RASTER_SIDE_PX as f32 {
        safe_scale * (MAX_RASTER_SIDE_PX as f32 / max_dim)
    } else {
        safe_scale
    };

    let width = ((logical_w * clamped_scale).ceil() as u32).clamp(1, MAX_RASTER_SIDE_PX);
    let height = ((logical_h * clamped_scale).ceil() as u32).clamp(1, MAX_RASTER_SIDE_PX);

    let mut pixmap = tiny_skia::Pixmap::new(width, height)
        .ok_or_else(|| format!("画像バッファの確保に失敗しました ({width}x{height})"))?;

    let sx = width as f32 / logical_w;
    let sy = height as f32 / logical_h;
    let transform = tiny_skia::Transform::from_scale(sx, sy);
    resvg::render(&tree, transform, &mut pixmap.as_mut());

    Ok(RasterizedDiagram {
        width,
        height,
        logical_size: [logical_w, logical_h],
        rgba_premultiplied: pixmap.take(),
    })
}

/// 拡大表示モーダルのズームモード。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MermaidZoomMode {
    /// モーダル幅に合わせて自動フィット
    Fit,
    /// SVG 原寸（100%）で表示（大きい図はスクロール可能）
    Actual,
    /// ユーザー指定の任意倍率（0.25 〜 4.0）
    Custom(f32),
}

/// クリック拡大・原寸表示モーダルの状態。
#[derive(Debug, Clone)]
pub struct MermaidViewerState {
    /// モーダルが開いているか
    pub open: bool,
    /// 表示タイトル
    pub title: String,
    /// 表示対象の Mermaid ソースコード
    pub code: String,
    /// 現在のズームモード
    pub zoom_mode: MermaidZoomMode,
}

impl Default for MermaidViewerState {
    fn default() -> Self {
        Self {
            open: false,
            title: String::new(),
            code: String::new(),
            zoom_mode: MermaidZoomMode::Actual,
        }
    }
}

/// キャッシュ済みの Mermaid テクスチャエントリ。
pub struct MermaidCacheEntry {
    /// GPU 上へアップロード済みのテクスチャハンドル
    pub texture: egui::TextureHandle,
    /// SVG 本来の論理サイズ（ポイント単位）
    pub logical_size: egui::Vec2,
    /// LRU 退避用の最終参照連番
    last_used_seq: u64,
}

/// GUI プレビュー用の Mermaid テクスチャキャッシュおよび拡大ビューア状態。
#[derive(Default)]
pub struct MermaidCache {
    entries: HashMap<u64, Result<MermaidCacheEntry, String>>,
    /// ブロック単位で「生コード表示」へ切り替えているコードハッシュ集合
    show_code_blocks: HashSet<u64>,
    access_seq: u64,
    /// クリック拡大・原寸表示モーダル状態
    pub viewer: MermaidViewerState,
}

impl MermaidCache {
    /// 新しい空の [`MermaidCache`] を生成します。
    pub fn new() -> Self {
        Self::default()
    }

    /// Mermaid コード文字列の安定したハッシュ値を計算します。
    pub fn code_hash(code: &str) -> u64 {
        let mut hasher = DefaultHasher::new();
        code.hash(&mut hasher);
        hasher.finish()
    }

    /// キャッシュキー（コード + パレット主要色 + DPI スケール）を計算します。
    fn cache_key(code: &str, pal: &GuiPalette, raster_scale: f32) -> u64 {
        let mut hasher = DefaultHasher::new();
        code.hash(&mut hasher);
        pal.bg_panel.to_array().hash(&mut hasher);
        pal.bg_editor.to_array().hash(&mut hasher);
        pal.fg_text.to_array().hash(&mut hasher);
        pal.accent_blue.to_array().hash(&mut hasher);
        pal.accent_cyan.to_array().hash(&mut hasher);
        pal.is_dark.hash(&mut hasher);
        let safe_scale = sanitize_scale(raster_scale);
        ((safe_scale * 100.0).round() as u32).hash(&mut hasher);
        hasher.finish()
    }

    /// 指定ブロックが生コード表示モードかどうかを返します。
    pub fn is_showing_code(&self, code: &str) -> bool {
        self.show_code_blocks.contains(&Self::code_hash(code))
    }

    /// 指定ブロックの「図表示 / コード表示」を切り替えます。
    pub fn set_show_code(&mut self, code: &str, show_code: bool) {
        let hash = Self::code_hash(code);
        if show_code {
            self.show_code_blocks.insert(hash);
        } else {
            self.show_code_blocks.remove(&hash);
        }
    }

    /// 拡大・原寸表示モーダルを開きます。
    pub fn open_viewer(&mut self, title: impl Into<String>, code: impl Into<String>) {
        self.viewer.open = true;
        self.viewer.title = title.into();
        self.viewer.code = code.into();
        self.viewer.zoom_mode = MermaidZoomMode::Actual;
    }

    /// 拡大・原寸表示モーダルを閉じます。
    pub fn close_viewer(&mut self) {
        self.viewer.open = false;
    }

    /// キャッシュからテクスチャを取得し、未生成なら SVG 生成・ラスタライズして登録します。
    pub fn get_or_render(
        &mut self,
        ctx: &egui::Context,
        code: &str,
        pal: &GuiPalette,
        raster_scale: f32,
    ) -> Result<(&egui::TextureHandle, egui::Vec2), &str> {
        let key = Self::cache_key(code, pal, raster_scale);
        self.access_seq = self.access_seq.wrapping_add(1);
        let seq = self.access_seq;

        if !self.entries.contains_key(&key) {
            self.evict_if_needed();
            let rendered = render_mermaid_to_svg(code, pal)
                .and_then(|svg| rasterize_svg_to_rgba(&svg, raster_scale))
                .map(|diagram| {
                    let color_image = egui::ColorImage::from_rgba_premultiplied(
                        [diagram.width as usize, diagram.height as usize],
                        &diagram.rgba_premultiplied,
                    );
                    let texture = ctx.load_texture(
                        format!("vivivi_mermaid_{key:016x}"),
                        color_image,
                        egui::TextureOptions::LINEAR,
                    );
                    MermaidCacheEntry {
                        texture,
                        logical_size: egui::Vec2::new(
                            diagram.logical_size[0],
                            diagram.logical_size[1],
                        ),
                        last_used_seq: seq,
                    }
                });
            self.entries.insert(key, rendered);
        }

        match self.entries.get_mut(&key) {
            Some(Ok(entry)) => {
                entry.last_used_seq = seq;
                Ok((&entry.texture, entry.logical_size))
            }
            Some(Err(err)) => Err(err.as_str()),
            None => Err("Mermaid キャッシュ参照エラー"),
        }
    }

    /// 生 SVG 文字列をキャッシュ経由でラスタライズし、テクスチャを返します。
    pub fn get_or_render_svg(
        &mut self,
        ctx: &egui::Context,
        svg: &str,
        raster_scale: f32,
    ) -> Result<(&egui::TextureHandle, egui::Vec2), &str> {
        let mut hasher = DefaultHasher::new();
        "raw_svg".hash(&mut hasher);
        svg.hash(&mut hasher);
        let safe_scale = sanitize_scale(raster_scale);
        ((safe_scale * 100.0).round() as u32).hash(&mut hasher);
        let key = hasher.finish();

        self.access_seq = self.access_seq.wrapping_add(1);
        let seq = self.access_seq;

        if !self.entries.contains_key(&key) {
            self.evict_if_needed();
            let rendered = rasterize_svg_to_rgba(svg, safe_scale).map(|diagram| {
                let color_image = egui::ColorImage::from_rgba_premultiplied(
                    [diagram.width as usize, diagram.height as usize],
                    &diagram.rgba_premultiplied,
                );
                let texture = ctx.load_texture(
                    format!("vivivi_inline_svg_{key:016x}"),
                    color_image,
                    egui::TextureOptions::LINEAR,
                );
                MermaidCacheEntry {
                    texture,
                    logical_size: egui::Vec2::new(diagram.logical_size[0], diagram.logical_size[1]),
                    last_used_seq: seq,
                }
            });
            self.entries.insert(key, rendered);
        }

        match self.entries.get_mut(&key) {
            Some(Ok(entry)) => {
                entry.last_used_seq = seq;
                Ok((&entry.texture, entry.logical_size))
            }
            Some(Err(err)) => Err(err.as_str()),
            None => Err("SVG キャッシュ参照エラー"),
        }
    }

    /// キャッシュ上限超過時に最も古いエントリを退避します。
    fn evict_if_needed(&mut self) {
        if self.entries.len() < MAX_CACHE_ENTRIES {
            return;
        }
        // エラーエントリを優先削除し、なければ最も古いテクスチャを削除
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

    #[test]
    fn test_strip_leading_init_directives() {
        let src = "%%{init: {'theme': 'dark'}}%%\nflowchart LR\n  A --> B";
        let stripped = strip_leading_init_directives(src).unwrap();
        assert_eq!(stripped, "flowchart LR\n  A --> B");
        assert!(strip_leading_init_directives("flowchart LR\n  A --> B").is_none());
    }

    #[test]
    fn test_render_and_rasterize_japanese_flowchart_and_sequence() {
        let pal = GuiPalette::from_theme(&vivivi_app::theme::Theme::builtin_tokyo_night());
        let flow = "flowchart TD\n  A[入力処理] --> B{判定}\n  B -->|成功| C[完了]";
        let svg = render_mermaid_to_svg(flow, &pal).expect("flowchart SVG 生成に成功すること");
        assert!(svg.contains("<svg"));
        let raster = rasterize_svg_to_rgba(&svg, 1.5).expect("ラスタライズに成功すること");
        assert!(raster.width > 10 && raster.height > 10);
        assert_eq!(
            raster.rgba_premultiplied.len(),
            (raster.width * raster.height * 4) as usize
        );

        let seq = "sequenceDiagram\n  participant U as ユーザー\n  participant A as アプリ\n  U->>A: プレビュー表示\n  A-->>U: SVG描画";
        let seq_svg = render_mermaid_to_svg(seq, &pal).expect("sequenceDiagram SVG 生成に成功");
        assert!(seq_svg.contains("<svg"));
    }

    #[test]
    fn test_invalid_or_empty_mermaid_returns_error() {
        let pal = GuiPalette::from_theme(&vivivi_app::theme::Theme::builtin_tokyo_night());
        assert!(render_mermaid_to_svg("   ", &pal).is_err());
        let huge = "a".repeat(MAX_SOURCE_BYTES + 1);
        assert!(render_mermaid_to_svg(&huge, &pal).is_err());
    }
}
