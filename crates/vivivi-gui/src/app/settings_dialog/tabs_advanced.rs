//! 設定ダイアログ後半カテゴリ（4. 入力・編集 / 5. 独自ツール / 6. キーマップ）描画モジュール。

use eframe::egui;

use super::super::ViviviGuiApp;

impl ViviviGuiApp {
    /// 4. 入力・編集
    pub(super) fn render_category_editing(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        let is_ja = self.settings_is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        super::super::panels::ui_icons::ui_icon_heading(
            ui,
            super::super::panels::ui_icons::UiIcon::Pencil,
            tr("4. 入力・編集設定", "4. Editing & Search"),
        );
        ui.label(
            egui::RichText::new(tr(
                "タブ幅・インデント・罫線保護・保存時整形、および検索のマッチング挙動を設定します。",
                "Configure tab width, indentation, box-drawing protection, trimming, and search matching.",
            ))
            .color(pal.fg_dimmed),
        );
        ui.separator();

        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                egui::RichText::new(tr("【タブ・インデント・編集補助】", "Tabs, Indent & Editing"))
                    .strong(),
            );
            ui.spacing_mut().slider_width = 180.0;
            egui::Grid::new("editing_grid")
                .num_columns(2)
                .spacing([24.0, 8.0])
                .show(ui, |ui| {
                    Self::nowrap_label(ui, tr("タブ幅:", "Tab Width:"));
                    ui.add(
                        egui::Slider::new(
                            &mut self.settings_dialog.draft_config.editing.tab_width,
                            1..=16,
                        )
                        .text(tr("マス", "cols")),
                    );
                    ui.end_row();
                });

            ui.add_space(4.0);
            ui.checkbox(
                &mut self.settings_dialog.draft_config.editing.expand_tab,
                tr("タブ文字入力を半角スペースに展開する", "Expand Tab key to spaces"),
            );
            ui.label(
                egui::RichText::new(tr(
                    "  ※ ON にすると Tab キー入力を現在のタブ幅ぶんの半角スペースへ変換します（:set et / noet）。",
                    "  * Inserts spaces matching Tab Width when pressing Tab (:set et / noet).",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
            ui.checkbox(
                &mut self.settings_dialog.draft_config.editing.keisen_protect,
                tr(
                    "罫線保護編集を行う（枠線内の文字挿入・削除時に自動空白伸縮）",
                    "Protect Keisen box borders while editing inside",
                ),
            );
            ui.label(
                egui::RichText::new(tr(
                    "  ※ 罫線モード（F5）の枠線内を編集する際、右側の縦罫線がズレないよう空白を自動伸縮して表の形を保ちます。",
                    "  * Adjusts padding spaces automatically in Keisen mode (F5) so right borders stay aligned.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
            ui.checkbox(
                &mut self.settings_dialog.draft_config.editing.match_paren,
                tr("カーソル位置の対応括弧を強調表示する (%)", "Highlight matching brackets (%)"),
            );
            ui.label(
                egui::RichText::new(tr(
                    "  ※ () / {} / [] や全角括弧にカーソルがあるとき、対になる括弧を強調表示します（% キーでジャンプ）。",
                    "  * Highlights matching (), {}, [], and full-width brackets (% jumps to the pair).",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
            ui.checkbox(
                &mut self.settings_dialog.draft_config.editing.dabbrev_ignorecase,
                tr(
                    "動的補完（Ctrl-L / Ctrl-M）で大文字小文字を同一視する",
                    "Ignore case in Dabbrev completion (Ctrl-L / Ctrl-M)",
                ),
            );
            ui.label(
                egui::RichText::new(tr(
                    "  ※ バッファ内の既存単語を補完する際、先頭文字の大小を区別せず候補を抽出します。",
                    "  * Matches buffer words regardless of letter casing during dynamic completion.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
            ui.checkbox(
                &mut self.settings_dialog.draft_config.editing.trim_on_save,
                tr(
                    "ファイル保存時に行末の空白を自動削除する（:set trim）",
                    "Trim trailing whitespace on save (:set trim)",
                ),
            );
            ui.label(
                egui::RichText::new(tr(
                    "  ※ :w 実行時に各行末尾の不要な半角・全角スペースやタブを除去して保存します。",
                    "  * Removes trailing spaces, tabs, and full-width spaces automatically when running :w.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
        });

        ui.add_space(8.0);
        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new(tr("【検索オプション】", "Search Options")).strong());
            ui.checkbox(
                &mut self.settings_dialog.draft_config.editing.ignorecase,
                tr(
                    "検索時に英大文字・小文字を同一視する（:set ic）",
                    "Ignore case when searching (:set ic)",
                ),
            );
            ui.checkbox(
                &mut self.settings_dialog.draft_config.editing.smartcase,
                tr(
                    "大文字が含まれる場合のみ大文字・小文字を厳密に区別する（:set scs）",
                    "Override ignorecase if pattern has uppercase (:set scs)",
                ),
            );
            ui.add_space(2.0);
            ui.label(
                egui::RichText::new(tr(
                    "  ※ 両方 ON にすると、小文字のみの検索語（例: /foo）は大小無視、大文字を含む検索語（例: /Foo）のみ厳密に一致させます。",
                    "  * With both enabled, /foo ignores case while /Foo matches case-sensitively.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
        });
    }

    /// 5-1. 独自ツール: 演出・省電力・Grep
    pub(super) fn render_category_tools_general(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        let is_ja = self.settings_is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        super::super::panels::ui_icons::ui_icon_heading(
            ui,
            super::super::panels::ui_icons::UiIcon::Wrench,
            tr(
                "5. 独自ツール — 演出・省電力・Grep",
                "5. Tools — Effects, Power & Grep",
            ),
        );
        ui.label(
            egui::RichText::new(tr(
                "OpenViVi 由来の削除演出、省電力制御、IME 自動復元、および Grep 検索の除外設定を行います。",
                "Configure delete particle physics, idle power saving, IME auto-restore, and Grep excludes.",
            ))
            .color(pal.fg_dimmed),
        );
        ui.separator();

        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                egui::RichText::new(tr("【GUI 演出・省電力・IME 連携】", "GUI Effects, Power & IME"))
                    .strong(),
            );
            ui.checkbox(
                &mut self
                    .settings_dialog
                    .draft_config
                    .appearance
                    .gui
                    .enable_gravity_drop,
                tr(
                    "文字削除時の物理重力落下アニメーション（OpenViVi 演出）",
                    "Gravity-drop particle animation on delete (OpenViVi)",
                ),
            );
            ui.label(
                egui::RichText::new(tr(
                    "  ※ Normal モードの 'x' や削除操作時に、消えた文字が画面下へ物理演算で落下します（:set particles / noparticles）。",
                    "  * Deleted characters fall off the screen with physics (:set particles / noparticles).",
                ))
                .small()
                .color(pal.fg_dimmed),
            );

            ui.add_space(4.0);
            ui.checkbox(
                &mut self
                    .settings_dialog
                    .draft_config
                    .appearance
                    .gui
                    .reactive_idle_sleep,
                tr(
                    "アイドル時 CPU 0% 省電力リアクティブ制御",
                    "Reactive idle sleep (0% CPU when idle)",
                ),
            );
            ui.label(
                egui::RichText::new(tr(
                    "  ※ キー入力・カーソル点滅・アニメーションがない待機時の再描画を止め、CPU 消費と発熱を抑えます。",
                    "  * Stops repainting while idle with no input or animation to reduce CPU usage.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );

            ui.add_space(4.0);
            ui.checkbox(
                &mut self
                    .settings_dialog
                    .draft_config
                    .appearance
                    .gui
                    .ime_auto_restore,
                tr(
                    "Insert モード復帰時に前回の IME 状態を自動復元する",
                    "Auto-restore previous IME state when entering Insert mode",
                ),
            );
            ui.label(
                egui::RichText::new(tr(
                    "  ※ Esc で Normal モードへ戻ると誤入力防止のため IME を自動 OFF にします。本設定が ON なら次回 Insert/Replace 移行時に直前の ON 状態を復元します。",
                    "  * Disables IME on Esc to Normal mode; restores it automatically on next Insert/Replace.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
        });

        ui.add_space(8.0);
        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new(tr("【Grep 検索除外設定】", "Grep Exclude Patterns")).strong());
            ui.label(
                egui::RichText::new(tr(
                    "カンマ区切りで除外フォルダ名またはファイルパターン（ワイルドカード * / ? 対応）を指定します。",
                    "Comma-separated folder names or glob patterns (* / ?) to exclude from search.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
            ui.add_space(4.0);
            if ui
                .add(
                    egui::TextEdit::singleline(&mut self.settings_dialog.grep_exclude_buf)
                        .desired_width(f32::INFINITY)
                        .hint_text(tr(
                            "例: target, node_modules, build, dist, *.min.js",
                            "e.g. target, node_modules, build, dist, *.min.js",
                        )),
                )
                .changed()
            {
                self.settings_dialog
                    .draft_config
                    .tools
                    .grep_exclude_patterns = self
                    .settings_dialog
                    .grep_exclude_buf
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
            }
            ui.add_space(3.0);
            ui.label(
                egui::RichText::new(tr(
                    "  ※ ここで指定した除外パターンは、Ex コマンド (:grep) と左サイドバーの Grep 検索パネルの両方に適用されます。",
                    "  * Applies to both :grep Ex commands and the sidebar Grep search panel.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
            ui.label(
                egui::RichText::new(tr(
                    "  ※ ビルド成果物や依存フォルダ（target, node_modules, .git 等）を除外すると、大規模プロジェクトでも高速に検索できます。",
                    "  * Excluding build output and dependencies keeps searches fast in large repos.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
        });
    }

    /// 5-2. 独自ツール: ローマ字検索 (Migemo)
    pub(super) fn render_category_tools_migemo(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        let is_ja = self.settings_is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        super::super::panels::ui_icons::ui_icon_heading(
            ui,
            super::super::panels::ui_icons::UiIcon::Wrench,
            tr(
                "5. 独自ツール — ローマ字日本語検索 (Migemo)",
                "5. Tools — Romaji Japanese Search (Migemo)",
            ),
        );
        ui.label(
            egui::RichText::new(tr(
                "IME をオフにしたまま、ローマ字入力だけで漢字・ひらがな・カタカナ・記号を直接検索する機能の詳細と辞書配置ガイドです。",
                "Search Japanese kanji, kana, and symbols using plain ASCII romaji without turning on an IME.",
            ))
            .color(pal.fg_dimmed),
        );
        ui.separator();

        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new(tr("【基本操作と検索例】", "Basic Usage & Examples")).strong());
            egui::Grid::new("migemo_ops_grid")
                .num_columns(2)
                .spacing([18.0, 4.0])
                .show(ui, |ui| {
                    Self::nowrap_label(
                        ui,
                        egui::RichText::new("g/  (Normal)")
                            .family(egui::FontFamily::Monospace)
                            .color(pal.accent_cyan),
                    );
                    ui.label(tr(
                        "ローマ字検索プロンプトを開始（Enter で実行、Esc でキャンセル）",
                        "Start romaji search prompt (Enter to run, Esc to cancel)",
                    ));
                    ui.end_row();
                    Self::nowrap_label(
                        ui,
                        egui::RichText::new(tr(":migemo <語>", ":migemo <query>"))
                            .family(egui::FontFamily::Monospace)
                            .color(pal.accent_cyan),
                    );
                    ui.label(tr(
                        "Ex コマンドから直接 Migemo 検索を実行",
                        "Run a Migemo search directly from the Ex command line",
                    ));
                    ui.end_row();
                    Self::nowrap_label(
                        ui,
                        egui::RichText::new("n / N")
                            .family(egui::FontFamily::Monospace)
                            .color(pal.accent_cyan),
                    );
                    ui.label(tr(
                        "次の一致箇所 / 前の一致箇所へジャンプ（通常検索と共通）",
                        "Jump to next / previous match (shared with normal search)",
                    ));
                    ui.end_row();
                });
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(tr(
                    "• 検索例: g/nihon → 日本/にほん/ニホン、g/kakko → 括弧/「」/（）/()、g/yajirushi → 矢印/→/←/=>",
                    "• Examples: g/nihon matches Japanese kanji/kana; g/kakko matches brackets; g/yajirushi matches arrows.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
            ui.label(
                egui::RichText::new(tr(
                    "• 促音（tt → っ）、拗音（kya/shu/cha）、撥音（nn → ん）に対応し、ヒット行へ自動スクロールします。",
                    "• Supports doubled consonants (tt), digraphs (kya/shu/cha), and syllabic n (nn).",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
        });

        ui.add_space(6.0);
        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                egui::RichText::new(tr(
                    "【内蔵辞書（初期状態で即利用可能）】",
                    "Built-in Dictionary (Ready Out of the Box)",
                ))
                .strong(),
            );
            ui.label(
                egui::RichText::new(tr(
                    "• ライセンス安全（MIT）な軽量内蔵辞書（約128語＋括弧・矢印・約物記号）をバイナリに同梱しています。",
                    "• Bundles a lightweight MIT-licensed dictionary (~128 words plus brackets, arrows, and symbols).",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
            ui.label(
                egui::RichText::new(tr(
                    "• 外部辞書を入れなくても、導入直後から基本語彙や記号類のローマ字検索が動作します。",
                    "• Basic vocabulary and symbol search work immediately with no external setup.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
        });

        ui.add_space(6.0);
        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                egui::RichText::new(tr(
                    "【外部 SKK 辞書の配置・設定ファイル】",
                    "External SKK Dictionary Setup",
                ))
                .strong(),
            );
            ui.label(
                egui::RichText::new(tr(
                    "• 設定ファイルへのパス記述は不要です。下記の場所に辞書ファイルを置くだけで、起動時に自動検出・内蔵辞書と自動マージされます。",
                    "• No config path needed. Place an SKK dictionary below to auto-detect and merge at startup.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
            ui.add_space(3.0);
            ui.label(
                egui::RichText::new(tr(
                    "  配置先 1 (推奨): %USERPROFILE%\\.vivivi\\SKK-JISYO.L  (または SKK-JISYO.M / SKK-JISYO)",
                    "  Location 1 (recommended): %USERPROFILE%\\.vivivi\\SKK-JISYO.L (or .M / SKK-JISYO)",
                ))
                .small()
                .family(egui::FontFamily::Monospace)
                .color(pal.accent_cyan),
            );
            ui.label(
                egui::RichText::new(tr(
                    "  配置先 2 (任意): カレントディレクトリまたは dict\\ 配下の SKK-JISYO.L / SKK-JISYO.M",
                    "  Location 2 (optional): ./SKK-JISYO.L or dict\\SKK-JISYO.L / SKK-JISYO.M",
                ))
                .small()
                .family(egui::FontFamily::Monospace)
                .color(pal.accent_cyan),
            );
            ui.add_space(3.0);
            ui.label(
                egui::RichText::new(tr(
                    "• 推奨辞書: SKK-JISYO.L（大辞書 約10万語）／軽量版 SKK-JISYO.M（中辞書 約1.7万語）",
                    "• Recommended: SKK-JISYO.L (~100k entries) or lightweight SKK-JISYO.M (~17k entries).",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
            ui.label(
                egui::RichText::new(tr(
                    "• 文字コードは UTF-8 / EUC-JP / Shift_JIS（CP932）を自動判別します。",
                    "• Encoding is auto-detected (UTF-8 / EUC-JP / Shift_JIS / CP932).",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
            ui.label(
                egui::RichText::new(tr(
                    "• 配布元: https://github.com/skk-dev/dict （詳細は :help migemo を参照）",
                    "• Source: https://github.com/skk-dev/dict (see :help migemo for details).",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
        });
    }

    /// 5-3. 独自ツール: インテリジェント入力支援・マクロ
    pub(super) fn render_category_tools_assist(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        let is_ja = self.settings_is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        super::super::panels::ui_icons::ui_icon_heading(
            ui,
            super::super::panels::ui_icons::UiIcon::Wrench,
            tr(
                "5. 独自ツール — 入力支援・マクロ",
                "5. Tools — Input Assist & Macros",
            ),
        );
        ui.label(
            egui::RichText::new(tr(
                "コーディングや文章作成を高速化する 5 つの入力支援機能の操作方法・具体例・登録コマンドです。",
                "Overview, triggers, and examples for five built-in intelligent editing helpers.",
            ))
            .color(pal.fg_dimmed),
        );
        ui.separator();

        let assist_items = [
            (
                tr("動的補完 (Dabbrev)", "Dynamic Completion (Dabbrev)"),
                tr(
                    "Insert: Ctrl-L (次候補) / Ctrl-M (前候補)",
                    "Insert: Ctrl-L (next) / Ctrl-M (prev)",
                ),
                tr(
                    "編集中バッファに既出の単語をカーソル近傍から距離優先で検索し、入力中の先頭語に一致する候補を循環補完します（大小無視は「4. 入力・編集」で切替）。",
                    "Cycles matching words from the current buffer prioritized by distance. Toggle case-insensitivity in 4. Editing.",
                ),
            ),
            (
                tr("ダイナミックマクロ", "Dynamic Macro"),
                "Alt-M / :dmacro",
                tr(
                    "直前のキー操作履歴から繰り返しパターンを自動推定し、1キーで再実行します。定型行の修正や同じ整形作業を連続して行う際に便利です。",
                    "Detects repeating patterns from recent keystrokes and replays them with one key without prior recording.",
                ),
            ),
            (
                tr("字句編集予測 (LexEdit)", "Lexical Prediction (LexEdit)"),
                "Insert: Ctrl-J / :lexedit",
                tr(
                    "バッファ内の文脈と直前のトークン列を解析し、次に入力される可能性が高い語句や記号を予測補完します。",
                    "Analyzes surrounding buffer context and preceding tokens to predict the next likely token or symbol.",
                ),
            ),
            (
                tr("静的略語展開 (Abbrev)", "Static Abbreviations (Abbrev)"),
                tr(
                    "Insert: Ctrl-;  /  登録: :abbrev <略語> <展開後>",
                    "Insert: Ctrl-;  /  Define: :abbrev <short> <full>",
                ),
                tr(
                    "登録済みの短いキー語を定型文へ展開します。例: :ab addr user@example.com 登録後、addr 末尾で Ctrl-; で展開。引数なし :ab で件数確認。",
                    "Expands short keywords into snippets. Example: :ab addr user@example.com, then press Ctrl-; after addr. Run :ab for count.",
                ),
            ),
            (
                "Zen-Coding (Emmet)",
                "Insert: Ctrl-, / Alt-,  /  :zen",
                tr(
                    "短縮記法を HTML / XML タグ構造へ即時展開します。例: ul>li*3 を入力して展開すると <ul><li></li>...</ul> を生成（Normal 時の Ctrl-, は設定画面）。",
                    "Expands shorthand like ul>li*3 into nested HTML/XML tags (Normal-mode Ctrl-, opens Preferences).",
                ),
            ),
        ];

        for (title, trigger, desc) in assist_items {
            ui.group(|ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(title).strong());
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(trigger)
                            .small()
                            .family(egui::FontFamily::Monospace)
                            .color(pal.accent_cyan),
                    );
                });
                ui.label(egui::RichText::new(desc).small().color(pal.fg_dimmed));
            });
            ui.add_space(4.0);
        }

        ui.label(
            egui::RichText::new(tr(
                "※ 各機能の詳細例は :help dabbrev / :help tools でも確認できます。静的略語の登録は現在セッション中のみ有効です。",
                "* See :help dabbrev and :help tools for more examples. Abbreviations last for the current session.",
            ))
            .small()
            .color(pal.fg_dimmed),
        );
    }

    /// 6-1. キーマップ: プリセット・基本操作
    pub(super) fn render_category_keymap_basic(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        let is_ja = self.settings_is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        super::super::panels::ui_icons::ui_icon_heading(
            ui,
            super::super::panels::ui_icons::UiIcon::Keyboard,
            tr(
                "6. キーマップ — プリセット・基本操作",
                "6. Keymap — Presets & Basics",
            ),
        );
        ui.label(
            egui::RichText::new(tr(
                "操作プリセットの切り替えおよび Vi 基本移動・編集キーのリファレンスです。",
                "Switch keymap presets and review core Vi navigation and editing bindings.",
            ))
            .color(pal.fg_dimmed),
        );
        ui.separator();

        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            let vi_label = tr("Vi（標準 Vim キーバインド）", "Vi (Standard Vim bindings)");
            let win_label = tr(
                "Windows（Ctrl+C/V/X/A/Z 優先）",
                "Windows (Prefer Ctrl+C/V/X/A/Z)",
            );
            ui.horizontal(|ui| {
                Self::nowrap_label(ui, tr("キーマッププリセット:", "Keymap Preset:"));
                let preset_label = if self
                    .settings_dialog
                    .draft_config
                    .keymap
                    .preset
                    .eq_ignore_ascii_case("windows")
                {
                    win_label
                } else {
                    vi_label
                };
                egui::ComboBox::from_id_salt("keymap_preset_combo")
                    .selected_text(preset_label)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut self.settings_dialog.draft_config.keymap.preset,
                            "vi".to_string(),
                            vi_label,
                        );
                        ui.selectable_value(
                            &mut self.settings_dialog.draft_config.keymap.preset,
                            "windows".to_string(),
                            win_label,
                        );
                    });
            });
            ui.add_space(3.0);
            ui.label(
                egui::RichText::new(tr(
                    "• Vi: Vim 標準のキー操作を優先します。Windows: Ctrl+C/V/X/A/Z をコピー・貼付・切取・全選択・元に戻すとして扱います。",
                    "• Vi: standard Vim keys. Windows: maps Ctrl+C/V/X/A/Z to Copy, Paste, Cut, Select All, and Undo.",
                ))
                .small()
                .color(pal.fg_dimmed),
            );
        });

        ui.add_space(8.0);
        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new(tr("【基本操作キー一覧】", "Basic Keybindings")).strong());
            egui::Grid::new("keymap_basic_grid")
                .striped(true)
                .num_columns(3)
                .spacing([20.0, 6.0])
                .show(ui, |ui| {
                    Self::nowrap_label(ui, egui::RichText::new(tr("モード", "Mode")).strong());
                    Self::nowrap_label(ui, egui::RichText::new(tr("キー", "Keys")).strong());
                    Self::nowrap_label(ui, egui::RichText::new(tr("説明", "Description")).strong());
                    ui.end_row();

                    let keymaps = [
                        (
                            "Normal",
                            "h, j, k, l",
                            tr("左・下・上・右カーソル移動", "Move left, down, up, right"),
                        ),
                        (
                            "Normal",
                            "gg / G",
                            tr(
                                "ファイル先頭 / 末尾行へジャンプ",
                                "Jump to top / bottom of file",
                            ),
                        ),
                        (
                            "Normal",
                            "i, a, o",
                            tr(
                                "Insert モード移行（カーソル位置・直後・次行）",
                                "Enter Insert mode (here, after, new line)",
                            ),
                        ),
                        (
                            "Normal",
                            "v, V, Ctrl-v",
                            tr(
                                "Visual モード（文字・行・矩形選択）",
                                "Visual mode (char, line, block)",
                            ),
                        ),
                        (
                            "Normal",
                            ":",
                            tr("Ex コマンドライン入力へ移行", "Enter Ex command line"),
                        ),
                        (
                            "Normal",
                            "u / Ctrl-r",
                            tr("アンドゥ（元に戻す） / リドゥ（やり直し）", "Undo / Redo"),
                        ),
                        (
                            "Normal",
                            "x / dd",
                            tr(
                                "1文字削除（落下演出） / 1行削除",
                                "Delete char (particles) / line",
                            ),
                        ),
                        (
                            "Normal",
                            "yy / p / P",
                            tr(
                                "行ヤンク / カーソル後・前に貼付",
                                "Yank line / Paste after or before",
                            ),
                        ),
                        (
                            "Insert",
                            "Ctrl-[ / Esc",
                            tr("Normal モードへ復帰", "Return to Normal mode"),
                        ),
                    ];

                    for (mode, keys, desc) in keymaps {
                        Self::nowrap_label(ui, mode);
                        Self::nowrap_label(
                            ui,
                            egui::RichText::new(keys)
                                .family(egui::FontFamily::Monospace)
                                .color(pal.accent_cyan),
                        );
                        ui.label(desc);
                        ui.end_row();
                    }
                });
        });
    }

    /// 6-2. キーマップ: 検索・ツール・入力支援
    pub(super) fn render_category_keymap_tools(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        let is_ja = self.settings_is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        super::super::panels::ui_icons::ui_icon_heading(
            ui,
            super::super::panels::ui_icons::UiIcon::Keyboard,
            tr(
                "6. キーマップ — 検索・ツール・入力支援",
                "6. Keymap — Search, Tools & Assist",
            ),
        );
        ui.label(
            egui::RichText::new(tr(
                "検索、画面分割、独自ツール、および Insert モード入力支援のショートカット一覧です。",
                "Shortcuts for search, splits, built-in tools, and Insert-mode helpers.",
            ))
            .color(pal.fg_dimmed),
        );
        ui.separator();

        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            egui::Grid::new("keymap_tools_grid")
                .striped(true)
                .num_columns(3)
                .spacing([20.0, 6.0])
                .show(ui, |ui| {
                    Self::nowrap_label(ui, egui::RichText::new(tr("モード", "Mode")).strong());
                    Self::nowrap_label(
                        ui,
                        egui::RichText::new(tr("キー / コマンド", "Key / Command")).strong(),
                    );
                    Self::nowrap_label(ui, egui::RichText::new(tr("説明", "Description")).strong());
                    ui.end_row();

                    let keymaps = [
                        (
                            "Normal",
                            "g/",
                            tr("Migemo ローマ字日本語検索", "Migemo romaji Japanese search"),
                        ),
                        (
                            "Normal",
                            "F1 / :help",
                            tr("オンラインヘルプビューア起動", "Open built-in help viewer"),
                        ),
                        (
                            "Normal",
                            "F2 / F8",
                            tr("アウトラインツリーの開閉", "Toggle outline tree"),
                        ),
                        (
                            "Normal",
                            "F5",
                            tr(
                                "罫線モード（描画・保護編集）切替",
                                "Toggle Keisen box-drawing mode",
                            ),
                        ),
                        (
                            "Normal",
                            "F6",
                            tr(
                                "クリップボード履歴モーダル表示",
                                "Open clipboard history modal",
                            ),
                        ),
                        (
                            "Normal",
                            "F7 / :recent",
                            tr(
                                "最近使ったファイル・お気に入り表示",
                                "Open recent & favorites modal",
                            ),
                        ),
                        (
                            "Normal",
                            "F11",
                            tr(
                                "Zen モード（集中執筆・音響）切替 (GUI)",
                                "Toggle Zen focus mode (GUI)",
                            ),
                        ),
                        (
                            "Normal",
                            ":filer",
                            tr("2ペイン・ファイラー起動", "Open 2-pane filer"),
                        ),
                        (
                            "Normal",
                            ":preferences",
                            tr(
                                "設定ダイアログ表示 (Ctrl+,)",
                                "Open Preferences dialog (Ctrl+,)",
                            ),
                        ),
                        (
                            "GUI",
                            "Ctrl+,",
                            tr(
                                "設定ダイアログを開く（Insert時はZen-Coding）",
                                "Open Preferences (Zen-Coding in Insert)",
                            ),
                        ),
                        (
                            "GUI",
                            "Ctrl+e / Ctrl+w",
                            tr(
                                "サイドバー開閉 / 分割ウィンドウ操作プレフィックス",
                                "Toggle sidebar / Split window prefix",
                            ),
                        ),
                        (
                            "Normal",
                            "gt / gT",
                            tr("次のタブ / 前のタブへ切替", "Next / previous tab"),
                        ),
                        (
                            "Insert",
                            "Ctrl-l / Ctrl-m",
                            tr(
                                "動的補完 (Dabbrev) 次 / 前候補",
                                "Dabbrev next / previous candidate",
                            ),
                        ),
                        (
                            "Insert",
                            "Alt-m",
                            tr("ダイナミックマクロ実行", "Run Dynamic Macro"),
                        ),
                        (
                            "Insert",
                            "Ctrl-j",
                            tr("字句編集予測 (LexEdit)", "Lexical prediction (LexEdit)"),
                        ),
                        (
                            "Insert",
                            "Ctrl-;",
                            tr("静的略語展開 (Abbrev)", "Expand static abbreviation"),
                        ),
                        (
                            "Insert",
                            "Ctrl-, / Alt-,",
                            tr("Zen-Coding (Emmet) 展開", "Expand Zen-Coding (Emmet)"),
                        ),
                    ];

                    for (mode, keys, desc) in keymaps {
                        Self::nowrap_label(ui, mode);
                        Self::nowrap_label(
                            ui,
                            egui::RichText::new(keys)
                                .family(egui::FontFamily::Monospace)
                                .color(pal.accent_cyan),
                        );
                        ui.label(desc);
                        ui.end_row();
                    }
                });
        });
    }
}
