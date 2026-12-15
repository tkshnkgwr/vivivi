//! Markdown プレビューにおける Mermaid 図描画・拡大ビューア統合テスト。

use egui::{Event, Key, Modifiers};
use vivivi_app::App;
use vivivi_app::theme::Theme;
use vivivi_app::tui::ui::markdown::{MdBlock, parse_markdown};
use vivivi_core::{CharEncoding, NewlineType};
use vivivi_gui::mermaid::{
    MermaidCache, MermaidZoomMode, rasterize_svg_to_rgba, render_mermaid_to_svg,
};
use vivivi_gui::{GuiPalette, ViviviGuiApp};

/// 実リポジトリの README.md / docs/ja/ARCHITECTURE.md に含まれる Mermaid ブロックが
/// すべて SVG 生成・RGBA ラスタライズまで成功することを検証します。
#[test]
fn test_mermaid_svg_and_raster_for_repo_docs() {
    let pal = GuiPalette::from_theme(&Theme::builtin_tokyo_night());
    let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .expect("ワークスペースルートが取得できること");

    let mut tested_blocks = 0usize;
    for rel in ["README.md", "docs/ja/ARCHITECTURE.md"] {
        let path = repo_root.join(rel);
        let content = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("{} の読み込みに失敗: {e}", path.display()));
        let lines: Vec<String> = content.lines().map(String::from).collect();
        for block in parse_markdown(&lines) {
            if let MdBlock::CodeBlock { lang, lines } = block
                && lang.eq_ignore_ascii_case("mermaid")
            {
                let code = lines.join("\n");
                let svg = render_mermaid_to_svg(&code, &pal)
                    .unwrap_or_else(|e| panic!("{rel} の Mermaid SVG 生成失敗: {e}"));
                assert!(svg.contains("<svg"));
                let img = rasterize_svg_to_rgba(&svg, 1.0)
                    .unwrap_or_else(|e| panic!("{rel} の Mermaid ラスタライズ失敗: {e}"));
                assert!(img.width > 0 && img.height > 0);
                tested_blocks += 1;
            }
        }
    }
    assert!(
        tested_blocks >= 2,
        "リポジトリ内の実 Mermaid ブロックが 2 件以上検証されること"
    );
}

/// ダーク・ライト双方のテーマで背景色が追従して SVG 生成されることを検証します。
#[test]
fn test_mermaid_theme_colors_follow_palette() {
    let dark_pal = GuiPalette::from_theme(&Theme::builtin_tokyo_night());
    let light_pal = GuiPalette::from_theme(&Theme::builtin_vivivi_light());
    let code = "flowchart LR\n  A[入力] --> B[出力]";

    let dark_svg = render_mermaid_to_svg(code, &dark_pal).unwrap();
    let light_svg = render_mermaid_to_svg(code, &light_pal).unwrap();
    assert_ne!(
        dark_svg, light_svg,
        "ダークテーマとライトテーマで生成 SVG 配色が切り替わること"
    );
}

/// `:mdpreview` での実フレーム描画、キャッシュ動作、拡大ビューアの Esc 単独クローズを検証します。
#[test]
fn test_mermaid_preview_modal_renders_and_cache_works() {
    let md = "\
# テスト設計\n\
\n\
```mermaid\n\
flowchart TD\n\
    Start[開始] --> Next[処理]\n\
    Next --> End[完了]\n\
```\n\
\n\
```mermaid\n\
invalid ??? diagram syntax\n\
```\n";

    let core = App::new(md, None, CharEncoding::Utf8, NewlineType::Lf);
    let mut gui = ViviviGuiApp::from_core(core);
    gui.core.execute_ex("mdpreview");
    assert!(gui.core.show_help);
    assert!(gui.core.help_markdown_preview);

    let ctx = egui::Context::default();
    let mut raw_input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1280.0, 800.0),
        )),
        ..Default::default()
    };
    raw_input.viewports.insert(
        egui::ViewportId::ROOT,
        egui::ViewportInfo {
            native_pixels_per_point: Some(1.5),
            ..Default::default()
        },
    );

    // 正常 Mermaid と不正 Mermaid の混在プレビューがパニックせず描画でき、テクスチャが生成されること
    let mut out = ctx.run_ui(raw_input.clone(), |ui| {
        gui.render_modals(ui.ctx());
    });
    assert!(
        !out.textures_delta.set.is_empty(),
        "Mermaid 図のテクスチャが生成されること"
    );
    out.textures_delta.clear();
    assert!(gui.core.show_help);

    // MermaidCache 単体でのトグル・拡大ビューア状態管理
    let mut cache = MermaidCache::new();
    let sample = "flowchart LR\n  A --> B";
    assert!(!cache.is_showing_code(sample));
    cache.set_show_code(sample, true);
    assert!(cache.is_showing_code(sample));
    cache.open_viewer("テスト図", sample);
    assert!(cache.viewer.open);
    assert_eq!(cache.viewer.zoom_mode, MermaidZoomMode::Actual);
    cache.close_viewer();
    assert!(!cache.viewer.open);

    // プレビューが開いた状態で Escape を押すとプレビューが閉じること（通常動作維持）
    gui.process_egui_events(
        &[Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
        Modifiers::NONE,
    );
    assert!(!gui.core.show_help);
}
