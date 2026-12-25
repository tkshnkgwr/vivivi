//! UI 用の単色線画ベクターアイコン描画モジュール。
//!
//! 外部画像や SVG 依存を追加せず、`egui::Painter` で高 DPI 環境でもくっきり描画される
//! 統一感のある単色アウトラインアイコン（サイドバー・トップバー・Zen モード・設定画面）を提供します。

use eframe::egui;
use egui::{Color32, CornerRadius, Pos2, Rect, Stroke, Vec2};

/// アプリ内の各 UI 要素で使用する単色線画アイコン種別。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UiIcon {
    /// フォルダ輪郭（Files タブ）
    Folder,
    /// 虫眼鏡（検索タブ・検索ボタン）
    Search,
    /// 階層ライン 3 段（Outline タブ）
    Outline,
    /// 左ペイン枠（Sidebar トグル、`active` 時は左ペインを薄塗り）
    Sidebar { active: bool },
    /// 右帯枠（Minimap トグル、`active` 時は右帯を薄塗り）
    Minimap { active: bool },
    /// スピーカー＋音波（Zen 集中音響 ON）
    VolumeOn,
    /// スピーカー＋×印（Zen 集中音響 OFF / ミュート）
    VolumeMuted,
    /// 歯車（一般設定）
    Gear,
    /// 水平スライダー 3 本（表示・外観設定）
    Sliders,
    /// 目の輪郭＋瞳（不可視文字設定）
    Eye,
    /// 斜め鉛筆（入力・編集設定）
    Pencil,
    /// スパナ（独自ツール設定）
    Wrench,
    /// キーボード枠＋キー配列（キーマップ設定）
    Keyboard,
    /// 円弧＋矢印（更新確認・デフォルト復元）
    Refresh,
    /// 角丸枠＋右上矢印（リリースページ／手動ダウンロード）
    ExternalLink,
    /// 丸チェック（更新準備完了）
    CheckCircle,
    /// 三角ビックリ（警告・エラー）
    AlertTriangle,
    /// ストップウォッチ（Zen ポモドーロタイマー）
    Stopwatch,
    /// フロッピーディスク（保存して閉じる）
    Save,
    /// イナズマ（適用・即時反映）
    Zap,
    /// ×印（キャンセル・閉じる）
    Close,
    /// 上下2本のループ矢印（Files 更新・同期）
    Sync,
    /// 上下向き内側シェブロン＋中央線（Files 全て折りたたむ）
    CollapseAll,
    /// Git ブランチ（縦幹線＋分岐＋3ノード）
    GitBranch,
    /// 鍵閉じ（読み込み専用）
    Lock,
    /// 鍵開き（編集を許可）
    Unlock,
    /// 文書（ファイル・PDF出力・生Markdown）
    FileText,
    /// ゴミ箱（削除）
    Trash,
    /// プラス（ステージ追加）
    Plus,
    /// プリンタ（印刷）
    Printer,
    /// クリップボード（貼り付け）
    Clipboard,
    /// 上向き矢印（新バージョン利用可能・親ディレクトリ）
    ArrowUp,
    /// 下向き矢印＋トレイ（ダウンロード）
    Download,
    /// 右向き三角＋縦棒（スキップ）
    SkipForward,
    /// 横棒マイナス（アンステージング等）
    Minus,
    /// 箱・立方体（アーカイブ）
    Package,
    /// 五芒星アウトライン（お気に入り）
    Star,
    /// 左右対向矢印（左右入替）
    SwapHorizontal,
    /// 四隅コーナー（原寸 100%）
    Maximize,
    /// 簡易ノード図（Mermaid 見出し）
    Diagram,
    /// 雲アウトライン（クラウドプレースホルダ）
    Cloud,
    /// 鎖リンク（シンボリックリンク）
    Link,
    /// 重なる 2 枚の文書（コピー）
    Copy,
    /// ハサミ（切り取り）
    Scissors,
    /// 枠＋内部ライン（すべて選択）
    SelectAll,
    /// 右向き三角（再生）
    Play,
    /// 縦棒 2 本（一時停止）
    Pause,
    /// 電球（操作ヒント・ガイド）
    Lightbulb,
    /// 十字星・キラキラ（準備完了・Zen 開始）
    Sparkles,
}

/// ステータスバー先頭アイコンの配色トーン。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StatusIconTone {
    /// 情報・進行中（シアン系）
    Info,
    /// 成功・完了（グリーン系）
    Success,
    /// 警告・注意（イエロー系）
    Warning,
    /// 危険・保護（レッド系）
    Danger,
}

/// ステータスメッセージ先頭の絵文字プレフィックスを単色線画アイコン種別と本文に分離します。
pub(crate) fn split_status_message_icon(msg: &str) -> (Option<(UiIcon, StatusIconTone)>, &str) {
    const PREFIXES: &[(&str, UiIcon, StatusIconTone)] = &[
        ("🔄 ", UiIcon::Sync, StatusIconTone::Info),
        ("✓ ", UiIcon::CheckCircle, StatusIconTone::Success),
        ("⬆ ", UiIcon::ArrowUp, StatusIconTone::Info),
        ("✨ ", UiIcon::Sparkles, StatusIconTone::Success),
        ("⚠️ ", UiIcon::AlertTriangle, StatusIconTone::Warning),
        ("⚠ ", UiIcon::AlertTriangle, StatusIconTone::Warning),
        ("🔒 ", UiIcon::Lock, StatusIconTone::Danger),
        ("📦 ", UiIcon::Package, StatusIconTone::Info),
        ("📁 ", UiIcon::Folder, StatusIconTone::Info),
        ("🌐 ", UiIcon::ExternalLink, StatusIconTone::Info),
        ("🔀 ", UiIcon::GitBranch, StatusIconTone::Info),
        ("➕ ", UiIcon::Plus, StatusIconTone::Success),
        ("➖ ", UiIcon::Minus, StatusIconTone::Warning),
        ("🍅 ", UiIcon::Stopwatch, StatusIconTone::Info),
        ("🧘 ", UiIcon::Sparkles, StatusIconTone::Info),
        ("🎧 ", UiIcon::VolumeOn, StatusIconTone::Info),
    ];
    for &(prefix, icon, tone) in PREFIXES {
        if let Some(rest) = msg.strip_prefix(prefix) {
            return (Some((icon, tone)), rest);
        }
    }
    (None, msg)
}

/// 指定矩形内に単色線画アイコンを描画します。
pub(crate) fn paint_ui_icon(painter: &egui::Painter, rect: Rect, icon: UiIcon, color: Color32) {
    let side = rect.width().min(rect.height());
    let c = rect.center();
    let s = (side * 0.085).clamp(1.1, 1.8);
    let stroke = Stroke::new(s, color);
    let r = side * 0.38;
    let p = |x: f32, y: f32| Pos2::new(c.x + x * r, c.y + y * r);

    match icon {
        UiIcon::Folder => {
            let pts = vec![
                p(-0.95, -0.55),
                p(-0.95, 0.72),
                p(0.95, 0.72),
                p(0.95, -0.30),
                p(0.05, -0.30),
                p(-0.18, -0.68),
                p(-0.82, -0.68),
                p(-0.95, -0.55),
            ];
            painter.add(egui::Shape::line(pts, stroke));
        }
        UiIcon::Search => {
            painter.circle_stroke(p(-0.18, -0.18), r * 0.56, stroke);
            painter.line_segment([p(0.24, 0.24), p(0.88, 0.88)], stroke);
        }
        UiIcon::Outline => {
            painter.line_segment([p(-0.88, -0.62), p(0.88, -0.62)], stroke);
            painter.line_segment([p(-0.36, 0.0), p(0.88, 0.0)], stroke);
            painter.line_segment([p(-0.36, 0.62), p(0.88, 0.62)], stroke);
            painter.line_segment([p(-0.68, -0.62), p(-0.68, 0.62)], stroke);
        }
        UiIcon::Sidebar { active } => {
            let outer = Rect::from_min_max(p(-0.95, -0.78), p(0.95, 0.78));
            if active {
                let left = Rect::from_min_max(outer.min, Pos2::new(p(-0.28, 0.0).x, outer.max.y));
                painter.rect_filled(
                    left,
                    CornerRadius::same(2),
                    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 64),
                );
            }
            painter.rect_stroke(
                outer,
                CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.line_segment([p(-0.28, -0.78), p(-0.28, 0.78)], stroke);
        }
        UiIcon::Minimap { active } => {
            let outer = Rect::from_min_max(p(-0.95, -0.78), p(0.95, 0.78));
            if active {
                let right = Rect::from_min_max(Pos2::new(p(0.28, 0.0).x, outer.min.y), outer.max);
                painter.rect_filled(
                    right,
                    CornerRadius::same(2),
                    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 64),
                );
            }
            painter.rect_stroke(
                outer,
                CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.line_segment([p(0.28, -0.78), p(0.28, 0.78)], stroke);
        }
        UiIcon::VolumeOn => {
            let body = vec![
                p(-0.92, -0.32),
                p(-0.48, -0.32),
                p(-0.04, -0.74),
                p(-0.04, 0.74),
                p(-0.48, 0.32),
                p(-0.92, 0.32),
                p(-0.92, -0.32),
            ];
            painter.add(egui::Shape::line(body, stroke));
            // 音波 2 本（簡易折れ線アーク）
            let wave1 = vec![p(0.28, -0.30), p(0.44, 0.0), p(0.28, 0.30)];
            let wave2 = vec![p(0.56, -0.58), p(0.84, -0.22), p(0.84, 0.22), p(0.56, 0.58)];
            painter.add(egui::Shape::line(wave1, stroke));
            painter.add(egui::Shape::line(wave2, stroke));
        }
        UiIcon::VolumeMuted => {
            let body = vec![
                p(-0.92, -0.32),
                p(-0.48, -0.32),
                p(-0.04, -0.74),
                p(-0.04, 0.74),
                p(-0.48, 0.32),
                p(-0.92, 0.32),
                p(-0.92, -0.32),
            ];
            painter.add(egui::Shape::line(body, stroke));
            painter.line_segment([p(0.26, -0.32), p(0.88, 0.32)], stroke);
            painter.line_segment([p(0.88, -0.32), p(0.26, 0.32)], stroke);
        }
        UiIcon::Gear => {
            painter.circle_stroke(c, r * 0.58, stroke);
            painter.circle_stroke(c, r * 0.24, stroke);
            for i in 0..8 {
                let ang = (i as f32) * std::f32::consts::FRAC_PI_4;
                let (sn, cs) = ang.sin_cos();
                let a = Pos2::new(c.x + cs * r * 0.62, c.y + sn * r * 0.62);
                let b = Pos2::new(c.x + cs * r * 0.96, c.y + sn * r * 0.96);
                painter.line_segment([a, b], stroke);
            }
        }
        UiIcon::Sliders => {
            let rows = [
                (-0.60_f32, -0.28_f32),
                (0.0_f32, 0.36_f32),
                (0.60_f32, -0.45_f32),
            ];
            let knob_r = r * 0.23;
            for (y, kx) in rows {
                let left_end = kx - 0.23;
                let right_start = kx + 0.23;
                if left_end > -0.95 {
                    painter.line_segment([p(-0.95, y), p(left_end, y)], stroke);
                }
                if right_start < 0.95 {
                    painter.line_segment([p(right_start, y), p(0.95, y)], stroke);
                }
                painter.circle_stroke(p(kx, y), knob_r, stroke);
            }
        }
        UiIcon::Eye => {
            let top = vec![
                p(-0.95, 0.0),
                p(-0.50, -0.52),
                p(0.0, -0.66),
                p(0.50, -0.52),
                p(0.95, 0.0),
            ];
            let bot = vec![
                p(-0.95, 0.0),
                p(-0.50, 0.52),
                p(0.0, 0.66),
                p(0.50, 0.52),
                p(0.95, 0.0),
            ];
            painter.add(egui::Shape::line(top, stroke));
            painter.add(egui::Shape::line(bot, stroke));
            painter.circle_stroke(c, r * 0.28, stroke);
        }
        UiIcon::Pencil => {
            let body = vec![
                p(-0.82, 0.82),
                p(-0.66, 0.28),
                p(0.46, -0.84),
                p(0.84, -0.46),
                p(-0.28, 0.66),
                p(-0.82, 0.82),
            ];
            painter.add(egui::Shape::line(body, stroke));
            painter.line_segment([p(0.24, -0.62), p(0.62, -0.24)], stroke);
        }
        UiIcon::Wrench => {
            // 右上ヘッド（C字）と左下ハンドル
            let arc = vec![
                p(0.76, -0.18),
                p(0.82, -0.46),
                p(0.42, -0.30),
                p(0.30, -0.42),
                p(0.46, -0.82),
                p(0.18, -0.76),
                p(-0.08, -0.34),
                p(-0.82, 0.42),
                p(-0.42, 0.82),
                p(0.34, 0.08),
                p(0.76, -0.18),
            ];
            painter.add(egui::Shape::line(arc, stroke));
        }
        UiIcon::Keyboard => {
            let outer = Rect::from_min_max(p(-0.96, -0.62), p(0.96, 0.62));
            painter.rect_stroke(
                outer,
                CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            for x in [-0.58_f32, -0.19, 0.19, 0.58] {
                painter.line_segment([p(x - 0.08, -0.22), p(x + 0.08, -0.22)], stroke);
            }
            painter.line_segment([p(-0.56, 0.22), p(0.56, 0.22)], stroke);
        }
        UiIcon::Refresh => {
            let segs = 12;
            let start = -0.35_f32;
            let end = std::f32::consts::TAU - 0.95;
            let mut pts = Vec::with_capacity(segs + 1);
            for i in 0..=segs {
                let t = (i as f32) / (segs as f32);
                let ang = start + (end - start) * t;
                let (sn, cs) = ang.sin_cos();
                pts.push(Pos2::new(c.x + cs * r * 0.78, c.y + sn * r * 0.78));
            }
            painter.add(egui::Shape::line(pts, stroke));
            // 矢印先端
            let tip = p(0.74, -0.28);
            painter.line_segment([tip, p(0.38, -0.32)], stroke);
            painter.line_segment([tip, p(0.78, -0.68)], stroke);
        }
        UiIcon::ExternalLink => {
            let box_pts = vec![
                p(-0.10, -0.78),
                p(-0.84, -0.78),
                p(-0.84, 0.84),
                p(0.78, 0.84),
                p(0.78, 0.10),
            ];
            painter.add(egui::Shape::line(box_pts, stroke));
            painter.line_segment([p(-0.08, 0.08), p(0.84, -0.84)], stroke);
            painter.line_segment([p(0.26, -0.84), p(0.84, -0.84)], stroke);
            painter.line_segment([p(0.84, -0.84), p(0.84, -0.26)], stroke);
        }
        UiIcon::CheckCircle => {
            painter.circle_stroke(c, r * 0.84, stroke);
            let check = vec![p(-0.42, 0.04), p(-0.10, 0.36), p(0.46, -0.30)];
            painter.add(egui::Shape::line(check, stroke));
        }
        UiIcon::AlertTriangle => {
            let tri = vec![p(0.0, -0.84), p(0.92, 0.76), p(-0.92, 0.76), p(0.0, -0.84)];
            painter.add(egui::Shape::line(tri, stroke));
            painter.line_segment([p(0.0, -0.28), p(0.0, 0.24)], stroke);
            painter.circle_filled(p(0.0, 0.50), (s * 0.72).max(1.0), color);
        }
        UiIcon::Stopwatch => {
            // 上部ボタン＋ネック＋文字盤＋針
            painter.line_segment([p(-0.28, -0.92), p(0.28, -0.92)], stroke);
            painter.line_segment([p(0.0, -0.92), p(0.0, -0.62)], stroke);
            let dial_center = p(0.0, 0.14);
            painter.circle_stroke(dial_center, r * 0.76, stroke);
            let hands = vec![p(0.0, -0.26), dial_center, p(0.32, 0.34)];
            painter.add(egui::Shape::line(hands, stroke));
        }
        UiIcon::Save => {
            // フロッピーディスク輪郭（右上角カット）＋上部シャッター＋下部ラベル
            let outer = vec![
                p(-0.82, -0.82),
                p(0.46, -0.82),
                p(0.82, -0.46),
                p(0.82, 0.82),
                p(-0.82, 0.82),
                p(-0.82, -0.82),
            ];
            painter.add(egui::Shape::line(outer, stroke));
            let shutter = Rect::from_min_max(p(-0.46, -0.82), p(0.30, -0.34));
            painter.rect_stroke(
                shutter,
                CornerRadius::same(1),
                stroke,
                egui::StrokeKind::Inside,
            );
            let label_box = Rect::from_min_max(p(-0.52, 0.12), p(0.52, 0.82));
            painter.rect_stroke(
                label_box,
                CornerRadius::same(1),
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        UiIcon::Zap => {
            // イナズマ（折れ線閉ループ）
            let bolt = vec![
                p(0.16, -0.88),
                p(-0.62, 0.10),
                p(-0.02, 0.10),
                p(-0.16, 0.88),
                p(0.62, -0.10),
                p(0.02, -0.10),
                p(0.16, -0.88),
            ];
            painter.add(egui::Shape::line(bolt, stroke));
        }
        UiIcon::Close => {
            // ×印（対角 2 本線）
            painter.line_segment([p(-0.64, -0.64), p(0.64, 0.64)], stroke);
            painter.line_segment([p(0.64, -0.64), p(-0.64, 0.64)], stroke);
        }
        UiIcon::Sync => {
            // 上下 2 本の半円弧＋矢頭（案B：同期・更新ループ）
            let segs = 10;
            let mut top_arc = Vec::with_capacity(segs + 1);
            for i in 0..=segs {
                let t = (i as f32) / (segs as f32);
                let ang = std::f32::consts::PI * (1.06 - 0.80 * t);
                let (sn, cs) = ang.sin_cos();
                top_arc.push(Pos2::new(c.x + cs * r * 0.78, c.y - sn * r * 0.78));
            }
            painter.add(egui::Shape::line(top_arc, stroke));
            let top_tip = p(0.62, -0.44);
            painter.line_segment([top_tip, p(0.28, -0.42)], stroke);
            painter.line_segment([top_tip, p(0.62, -0.78)], stroke);

            let mut bot_arc = Vec::with_capacity(segs + 1);
            for i in 0..=segs {
                let t = (i as f32) / (segs as f32);
                let ang = std::f32::consts::PI * (0.06 - 0.80 * t);
                let (sn, cs) = ang.sin_cos();
                bot_arc.push(Pos2::new(c.x + cs * r * 0.78, c.y - sn * r * 0.78));
            }
            painter.add(egui::Shape::line(bot_arc, stroke));
            let bot_tip = p(-0.62, 0.44);
            painter.line_segment([bot_tip, p(-0.28, 0.42)], stroke);
            painter.line_segment([bot_tip, p(-0.62, 0.78)], stroke);
        }
        UiIcon::CollapseAll => {
            // 上下から中央へ寄るシェブロン 2 本＋中央の区切り線
            let top_chevron = vec![p(-0.46, -0.78), p(0.0, -0.30), p(0.46, -0.78)];
            painter.add(egui::Shape::line(top_chevron, stroke));
            painter.line_segment([p(-0.76, 0.0), p(0.76, 0.0)], stroke);
            let bot_chevron = vec![p(-0.46, 0.78), p(0.0, 0.30), p(0.46, 0.78)];
            painter.add(egui::Shape::line(bot_chevron, stroke));
        }
        UiIcon::GitBranch => {
            // 縦幹線＋右上分岐＋3つの丸ノード
            let node_r = r * 0.24;
            let top_left = p(-0.46, -0.58);
            let bot_left = p(-0.46, 0.58);
            let top_right = p(0.50, -0.46);
            painter.circle_stroke(top_left, node_r, stroke);
            painter.circle_stroke(bot_left, node_r, stroke);
            painter.circle_stroke(top_right, node_r, stroke);
            painter.line_segment([p(-0.46, -0.34), p(-0.46, 0.34)], stroke);
            let branch = vec![
                p(-0.46, 0.34),
                p(-0.46, 0.14),
                p(-0.18, -0.02),
                p(0.32, -0.02),
                p(0.50, -0.22),
            ];
            painter.add(egui::Shape::line(branch, stroke));
        }
        UiIcon::Lock => {
            let body = Rect::from_min_max(p(-0.68, -0.10), p(0.68, 0.80));
            painter.rect_stroke(
                body,
                CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            let shackle = vec![
                p(-0.40, -0.10),
                p(-0.40, -0.52),
                p(-0.22, -0.78),
                p(0.22, -0.78),
                p(0.40, -0.52),
                p(0.40, -0.10),
            ];
            painter.add(egui::Shape::line(shackle, stroke));
            painter.circle_filled(p(0.0, 0.35), (s * 0.85).max(1.1), color);
        }
        UiIcon::Unlock => {
            let body = Rect::from_min_max(p(-0.68, -0.10), p(0.68, 0.80));
            painter.rect_stroke(
                body,
                CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            let shackle = vec![
                p(-0.40, -0.10),
                p(-0.40, -0.52),
                p(-0.22, -0.78),
                p(0.22, -0.78),
                p(0.40, -0.52),
            ];
            painter.add(egui::Shape::line(shackle, stroke));
            painter.circle_filled(p(0.0, 0.35), (s * 0.85).max(1.1), color);
        }
        UiIcon::FileText => {
            let doc = vec![
                p(-0.64, -0.84),
                p(0.24, -0.84),
                p(0.64, -0.44),
                p(0.64, 0.84),
                p(-0.64, 0.84),
                p(-0.64, -0.84),
            ];
            painter.add(egui::Shape::line(doc, stroke));
            painter.line_segment([p(0.24, -0.84), p(0.24, -0.44)], stroke);
            painter.line_segment([p(0.24, -0.44), p(0.64, -0.44)], stroke);
            painter.line_segment([p(-0.34, 0.04), p(0.34, 0.04)], stroke);
            painter.line_segment([p(-0.34, 0.40), p(0.34, 0.40)], stroke);
        }
        UiIcon::Trash => {
            painter.line_segment([p(-0.76, -0.48), p(0.76, -0.48)], stroke);
            let lid = vec![
                p(-0.28, -0.48),
                p(-0.28, -0.78),
                p(0.28, -0.78),
                p(0.28, -0.48),
            ];
            painter.add(egui::Shape::line(lid, stroke));
            let bin = vec![
                p(-0.56, -0.48),
                p(-0.46, 0.78),
                p(0.46, 0.78),
                p(0.56, -0.48),
            ];
            painter.add(egui::Shape::line(bin, stroke));
            painter.line_segment([p(-0.16, -0.14), p(-0.14, 0.46)], stroke);
            painter.line_segment([p(0.16, -0.14), p(0.14, 0.46)], stroke);
        }
        UiIcon::Plus => {
            painter.line_segment([p(0.0, -0.68), p(0.0, 0.68)], stroke);
            painter.line_segment([p(-0.68, 0.0), p(0.68, 0.0)], stroke);
        }
        UiIcon::Printer => {
            let body = Rect::from_min_max(p(-0.82, -0.18), p(0.82, 0.44));
            painter.rect_stroke(
                body,
                CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            let top = Rect::from_min_max(p(-0.48, -0.78), p(0.48, -0.18));
            painter.rect_stroke(top, CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
            let paper = Rect::from_min_max(p(-0.48, 0.24), p(0.48, 0.80));
            painter.rect_stroke(
                paper,
                CornerRadius::same(1),
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        UiIcon::Clipboard => {
            let board = Rect::from_min_max(p(-0.66, -0.58), p(0.66, 0.82));
            painter.rect_stroke(
                board,
                CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            let clip = Rect::from_min_max(p(-0.30, -0.82), p(0.30, -0.44));
            painter.rect_stroke(
                clip,
                CornerRadius::same(1),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.line_segment([p(-0.34, 0.02), p(0.34, 0.02)], stroke);
            painter.line_segment([p(-0.34, 0.38), p(0.20, 0.38)], stroke);
        }
        UiIcon::ArrowUp => {
            painter.line_segment([p(0.0, 0.78), p(0.0, -0.74)], stroke);
            let head = vec![p(-0.56, -0.20), p(0.0, -0.78), p(0.56, -0.20)];
            painter.add(egui::Shape::line(head, stroke));
        }
        UiIcon::Download => {
            painter.line_segment([p(0.0, -0.82), p(0.0, 0.32)], stroke);
            let head = vec![p(-0.46, -0.14), p(0.0, 0.34), p(0.46, -0.14)];
            painter.add(egui::Shape::line(head, stroke));
            let tray = vec![p(-0.80, 0.36), p(-0.80, 0.78), p(0.80, 0.78), p(0.80, 0.36)];
            painter.add(egui::Shape::line(tray, stroke));
        }
        UiIcon::SkipForward => {
            let tri = vec![
                p(-0.74, -0.66),
                p(0.26, 0.0),
                p(-0.74, 0.66),
                p(-0.74, -0.66),
            ];
            painter.add(egui::Shape::line(tri, stroke));
            painter.line_segment([p(0.58, -0.66), p(0.58, 0.66)], stroke);
        }
        UiIcon::Minus => {
            painter.line_segment([p(-0.68, 0.0), p(0.68, 0.0)], stroke);
        }
        UiIcon::Package => {
            let hex = vec![
                p(0.0, -0.86),
                p(0.78, -0.44),
                p(0.78, 0.44),
                p(0.0, 0.86),
                p(-0.78, 0.44),
                p(-0.78, -0.44),
                p(0.0, -0.86),
            ];
            painter.add(egui::Shape::line(hex, stroke));
            painter.line_segment([p(-0.78, -0.44), p(0.0, 0.0)], stroke);
            painter.line_segment([p(0.78, -0.44), p(0.0, 0.0)], stroke);
            painter.line_segment([p(0.0, 0.0), p(0.0, 0.86)], stroke);
        }
        UiIcon::Star => {
            let mut pts = Vec::with_capacity(11);
            for i in 0..=10 {
                let rad = if i % 2 == 0 { 0.88 } else { 0.38 };
                let ang = -std::f32::consts::FRAC_PI_2 + (i as f32) * std::f32::consts::PI / 5.0;
                let (sn, cs) = ang.sin_cos();
                pts.push(p(cs * rad, sn * rad));
            }
            painter.add(egui::Shape::line(pts, stroke));
        }
        UiIcon::SwapHorizontal => {
            painter.line_segment([p(-0.78, -0.34), p(0.78, -0.34)], stroke);
            let top_head = vec![p(0.38, -0.72), p(0.78, -0.34), p(0.38, 0.04)];
            painter.add(egui::Shape::line(top_head, stroke));
            painter.line_segment([p(0.78, 0.36), p(-0.78, 0.36)], stroke);
            let bot_head = vec![p(-0.38, -0.02), p(-0.78, 0.36), p(-0.38, 0.74)];
            painter.add(egui::Shape::line(bot_head, stroke));
        }
        UiIcon::Maximize => {
            let tl = vec![p(-0.80, -0.34), p(-0.80, -0.80), p(-0.34, -0.80)];
            let tr = vec![p(0.34, -0.80), p(0.80, -0.80), p(0.80, -0.34)];
            let br = vec![p(0.80, 0.34), p(0.80, 0.80), p(0.34, 0.80)];
            let bl = vec![p(-0.34, 0.80), p(-0.80, 0.80), p(-0.80, 0.34)];
            painter.add(egui::Shape::line(tl, stroke));
            painter.add(egui::Shape::line(tr, stroke));
            painter.add(egui::Shape::line(br, stroke));
            painter.add(egui::Shape::line(bl, stroke));
        }
        UiIcon::Diagram => {
            let top = Rect::from_min_max(p(-0.34, -0.82), p(0.34, -0.30));
            let bl = Rect::from_min_max(p(-0.84, 0.30), p(-0.16, 0.82));
            let br = Rect::from_min_max(p(0.16, 0.30), p(0.84, 0.82));
            painter.rect_stroke(top, CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
            painter.rect_stroke(bl, CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
            painter.rect_stroke(br, CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
            painter.line_segment([p(0.0, -0.30), p(0.0, 0.0)], stroke);
            painter.line_segment([p(-0.50, 0.0), p(0.50, 0.0)], stroke);
            painter.line_segment([p(-0.50, 0.0), p(-0.50, 0.30)], stroke);
            painter.line_segment([p(0.50, 0.0), p(0.50, 0.30)], stroke);
        }
        UiIcon::Cloud => {
            let pts = vec![
                p(-0.54, 0.56),
                p(0.58, 0.56),
                p(0.82, 0.42),
                p(0.86, 0.12),
                p(0.68, -0.10),
                p(0.42, -0.12),
                p(0.32, -0.44),
                p(0.04, -0.62),
                p(-0.28, -0.56),
                p(-0.46, -0.28),
                p(-0.74, -0.16),
                p(-0.86, 0.14),
                p(-0.76, 0.44),
                p(-0.54, 0.56),
            ];
            painter.add(egui::Shape::line(pts, stroke));
        }
        UiIcon::Link => {
            let left = Rect::from_min_max(p(-0.88, -0.26), p(0.06, 0.38));
            let right = Rect::from_min_max(p(-0.06, -0.38), p(0.88, 0.26));
            painter.rect_stroke(
                left,
                CornerRadius::same(4),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.rect_stroke(
                right,
                CornerRadius::same(4),
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        UiIcon::Copy => {
            let front = Rect::from_min_max(p(-0.28, -0.32), p(0.76, 0.84));
            painter.rect_stroke(
                front,
                CornerRadius::same(1),
                stroke,
                egui::StrokeKind::Inside,
            );
            let back = vec![
                p(0.28, -0.32),
                p(0.28, -0.82),
                p(-0.74, -0.82),
                p(-0.74, 0.32),
                p(-0.28, 0.32),
            ];
            painter.add(egui::Shape::line(back, stroke));
        }
        UiIcon::Scissors => {
            painter.circle_stroke(p(-0.54, -0.48), r * 0.28, stroke);
            painter.circle_stroke(p(-0.54, 0.48), r * 0.28, stroke);
            painter.line_segment([p(-0.30, -0.32), p(0.82, 0.52)], stroke);
            painter.line_segment([p(-0.30, 0.32), p(0.82, -0.52)], stroke);
        }
        UiIcon::SelectAll => {
            let outer = Rect::from_min_max(p(-0.82, -0.82), p(0.82, 0.82));
            painter.rect_stroke(
                outer,
                CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.line_segment([p(-0.46, -0.36), p(0.46, -0.36)], stroke);
            painter.line_segment([p(-0.46, 0.0), p(0.46, 0.0)], stroke);
            painter.line_segment([p(-0.46, 0.36), p(0.24, 0.36)], stroke);
        }
        UiIcon::Play => {
            let tri = vec![
                p(-0.52, -0.70),
                p(0.68, 0.0),
                p(-0.52, 0.70),
                p(-0.52, -0.70),
            ];
            painter.add(egui::Shape::line(tri, stroke));
        }
        UiIcon::Pause => {
            painter.line_segment([p(-0.38, -0.68), p(-0.38, 0.68)], stroke);
            painter.line_segment([p(0.38, -0.68), p(0.38, 0.68)], stroke);
        }
        UiIcon::Lightbulb => {
            let bulb = vec![
                p(-0.28, 0.36),
                p(-0.56, 0.06),
                p(-0.60, -0.32),
                p(-0.38, -0.70),
                p(0.0, -0.84),
                p(0.38, -0.70),
                p(0.60, -0.32),
                p(0.56, 0.06),
                p(0.28, 0.36),
                p(-0.28, 0.36),
            ];
            painter.add(egui::Shape::line(bulb, stroke));
            painter.line_segment([p(-0.24, 0.60), p(0.24, 0.60)], stroke);
            painter.line_segment([p(-0.16, 0.82), p(0.16, 0.82)], stroke);
        }
        UiIcon::Sparkles => {
            let star = vec![
                p(-0.12, -0.82),
                p(0.06, -0.18),
                p(0.64, 0.02),
                p(0.06, 0.22),
                p(-0.12, 0.86),
                p(-0.30, 0.22),
                p(-0.88, 0.02),
                p(-0.30, -0.18),
                p(-0.12, -0.82),
            ];
            painter.add(egui::Shape::line(star, stroke));
            painter.line_segment([p(0.62, -0.84), p(0.62, -0.36)], stroke);
            painter.line_segment([p(0.38, -0.60), p(0.86, -0.60)], stroke);
        }
    }
}

/// 単色線画アイコンを独立したウィジェットとして描画します。
pub(crate) fn ui_icon(
    ui: &mut egui::Ui,
    icon: UiIcon,
    size: f32,
    color: Color32,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        paint_ui_icon(ui.painter(), rect, icon, color);
    }
    resp
}

/// 単色線画アイコン付きの見出し（`ui.heading` 相当）を描画します。
pub(crate) fn ui_icon_heading(ui: &mut egui::Ui, icon: UiIcon, title: &str) {
    let color = ui.visuals().strong_text_color();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui_icon(ui, icon, 18.0, color);
        ui.heading(title);
    });
}

/// 単色線画アイコン付きの標準ボタンを描画します。
/// `label` が空文字の場合はアイコンのみのコンパクトなボタンになります。
pub(crate) fn ui_icon_button(ui: &mut egui::Ui, icon: UiIcon, label: &str) -> egui::Response {
    ui_icon_button_colored(ui, icon, label, None, None)
}

/// 単色線画アイコン付きのボタンを、任意の背景色・前景色指定で描画します。
pub(crate) fn ui_icon_button_colored(
    ui: &mut egui::Ui,
    icon: UiIcon,
    label: &str,
    bg_override: Option<Color32>,
    fg_override: Option<Color32>,
) -> egui::Response {
    let pad = ui.spacing().button_padding;
    let icon_size = 14.0_f32;
    let gap = if label.is_empty() { 0.0 } else { 6.0 };
    let font_id = egui::TextStyle::Button.resolve(ui.style());
    let galley_color = fg_override.unwrap_or_else(|| ui.visuals().text_color());
    let galley = if label.is_empty() {
        None
    } else {
        Some(
            ui.painter()
                .layout_no_wrap(label.to_string(), font_id, galley_color),
        )
    };
    let text_w = galley.as_ref().map(|g| g.size().x).unwrap_or(0.0);
    let text_h = galley.as_ref().map(|g| g.size().y).unwrap_or(icon_size);
    let desired = Vec2::new(
        pad.x * 2.0 + icon_size + gap + text_w,
        (pad.y * 2.0 + text_h.max(icon_size)).max(ui.spacing().interact_size.y),
    );
    let (rect, resp) = ui.allocate_exact_size(desired, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact(&resp);
        let bg = bg_override.unwrap_or(visuals.weak_bg_fill);
        let stroke =
            if bg_override.is_some() && !resp.hovered() && !resp.is_pointer_button_down_on() {
                Stroke::NONE
            } else {
                visuals.bg_stroke
            };
        ui.painter().rect(
            rect,
            visuals.corner_radius,
            bg,
            stroke,
            egui::StrokeKind::Inside,
        );
        let fg = fg_override.unwrap_or_else(|| visuals.text_color());
        let icon_center_x = if label.is_empty() {
            rect.center().x
        } else {
            rect.left() + pad.x + icon_size * 0.5
        };
        let icon_rect = Rect::from_center_size(
            Pos2::new(icon_center_x, rect.center().y),
            Vec2::splat(icon_size),
        );
        paint_ui_icon(ui.painter(), icon_rect, icon, fg);
        if let Some(g) = galley {
            let text_pos = Pos2::new(icon_rect.right() + gap, rect.center().y - g.size().y * 0.5);
            ui.painter().galley(text_pos, g, fg);
        }
    }
    resp
}

/// 単色線画アイコン付きの選択可能ラベル（タブ・トグル・設定カテゴリ用）を描画します。
/// `label` が空文字の場合はアイコンのみのコンパクトなトグルボタンになります。
pub(crate) fn ui_icon_selectable(
    ui: &mut egui::Ui,
    selected: bool,
    icon: UiIcon,
    label: &str,
) -> egui::Response {
    let pad = ui.spacing().button_padding;
    let icon_size = 14.0_f32;
    let gap = if label.is_empty() { 0.0 } else { 5.0 };
    let font_id = egui::TextStyle::Button.resolve(ui.style());
    let galley = if label.is_empty() {
        None
    } else {
        Some(
            ui.painter()
                .layout_no_wrap(label.to_string(), font_id, ui.visuals().text_color()),
        )
    };
    let text_w = galley.as_ref().map(|g| g.size().x).unwrap_or(0.0);
    let text_h = galley.as_ref().map(|g| g.size().y).unwrap_or(icon_size);
    let desired = Vec2::new(
        (pad.x * 2.0 + icon_size + gap + text_w).max(ui.available_width().min(0.0)),
        (pad.y * 2.0 + text_h.max(icon_size)).max(ui.spacing().interact_size.y),
    );
    let width = if ui.layout().horizontal_justify() {
        ui.available_width().max(desired.x)
    } else {
        desired.x
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, desired.y), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact_selectable(&resp, selected);
        let bg = if selected {
            visuals.weak_bg_fill
        } else if resp.hovered() {
            visuals.bg_fill
        } else {
            Color32::TRANSPARENT
        };
        let stroke = if selected || resp.hovered() {
            visuals.bg_stroke
        } else {
            Stroke::NONE
        };
        ui.painter().rect(
            rect,
            visuals.corner_radius,
            bg,
            stroke,
            egui::StrokeKind::Inside,
        );
        let fg = visuals.text_color();
        let icon_center_x = if label.is_empty() {
            rect.center().x
        } else {
            rect.left() + pad.x + icon_size * 0.5
        };
        let icon_rect = Rect::from_center_size(
            Pos2::new(icon_center_x, rect.center().y),
            Vec2::splat(icon_size),
        );
        paint_ui_icon(ui.painter(), icon_rect, icon, fg);
        if let Some(g) = galley {
            let text_pos = Pos2::new(icon_rect.right() + gap, rect.center().y - g.size().y * 0.5);
            ui.painter().galley(text_pos, g, fg);
        }
    }
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_status_message_icon_update_messages() {
        assert_eq!(
            split_status_message_icon("🔄 アップデートを確認中..."),
            (
                Some((UiIcon::Sync, StatusIconTone::Info)),
                "アップデートを確認中..."
            )
        );
        assert_eq!(
            split_status_message_icon("✓ 最新バージョンです (v1.14.0)"),
            (
                Some((UiIcon::CheckCircle, StatusIconTone::Success)),
                "最新バージョンです (v1.14.0)"
            )
        );
        assert_eq!(
            split_status_message_icon("⬆ 新バージョン v1.15.0 が利用可能です"),
            (
                Some((UiIcon::ArrowUp, StatusIconTone::Info)),
                "新バージョン v1.15.0 が利用可能です"
            )
        );
        assert_eq!(
            split_status_message_icon("✨ v1.15.0 の準備が完了しました"),
            (
                Some((UiIcon::Sparkles, StatusIconTone::Success)),
                "v1.15.0 の準備が完了しました"
            )
        );
    }

    #[test]
    fn test_split_status_message_icon_other_prefixes_and_plain() {
        assert_eq!(
            split_status_message_icon("⚠️ 警告メッセージ"),
            (
                Some((UiIcon::AlertTriangle, StatusIconTone::Warning)),
                "警告メッセージ"
            )
        );
        assert_eq!(
            split_status_message_icon("⚠ 警告メッセージ"),
            (
                Some((UiIcon::AlertTriangle, StatusIconTone::Warning)),
                "警告メッセージ"
            )
        );
        assert_eq!(
            split_status_message_icon("🔒 読み込み専用です"),
            (
                Some((UiIcon::Lock, StatusIconTone::Danger)),
                "読み込み専用です"
            )
        );
        assert_eq!(split_status_message_icon("ready"), (None, "ready"));
        assert_eq!(split_status_message_icon("更新完了"), (None, "更新完了"));
    }
}
