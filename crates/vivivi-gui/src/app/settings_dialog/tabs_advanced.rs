//! 設定ダイアログ後半カテゴリ（4. 入力・編集 / 5. 独自ツール / 6. キーマップ）描画モジュール。

use eframe::egui;

use super::super::ViviviGuiApp;

impl ViviviGuiApp {
    /// 4. 入力・編集 (Editing)
    pub(super) fn render_category_editing(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        super::super::panels::ui_icons::ui_icon_heading(
            ui,
            super::super::panels::ui_icons::UiIcon::Pencil,
            "4. 入力・編集設定 (Editing)",
        );
        ui.label(
            egui::RichText::new(
                "タブ幅・インデント・罫線保護・保存時整形、および検索のマッチング挙動を設定します。",
            )
            .color(pal.fg_dimmed),
        );
        ui.separator();

        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new("【タブ・インデント・編集補助】").strong());
            ui.spacing_mut().slider_width = 180.0;
            egui::Grid::new("editing_grid")
                .num_columns(2)
                .spacing([24.0, 8.0])
                .show(ui, |ui| {
                    Self::nowrap_label(ui, "タブ幅 (Tab Stop):");
                    ui.add(
                        egui::Slider::new(
                            &mut self.settings_dialog.draft_config.editing.tab_width,
                            1..=16,
                        )
                        .text("マス"),
                    );
                    ui.end_row();
                });

            ui.add_space(4.0);
            ui.checkbox(
                &mut self.settings_dialog.draft_config.editing.expand_tab,
                "タブ文字入力を半角スペースに展開する (Expand Tab)",
            );
            ui.label(
                egui::RichText::new(
                    "  ※ ON にすると Tab キー入力を現在のタブ幅ぶんの半角スペースへ変換します（:set et / noet）。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
            ui.checkbox(
                &mut self.settings_dialog.draft_config.editing.keisen_protect,
                "罫線保護編集を行う (枠線内の文字挿入・削除時に自動空白伸縮)",
            );
            ui.label(
                egui::RichText::new(
                    "  ※ 罫線モード（F5）の枠線内を編集する際、右側の縦罫線がズレないよう空白を自動伸縮して表の形を保ちます。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
            ui.checkbox(
                &mut self.settings_dialog.draft_config.editing.match_paren,
                "カーソル位置の対応括弧を強調表示する (%)",
            );
            ui.label(
                egui::RichText::new(
                    "  ※ () / {} / [] や全角括弧にカーソルがあるとき、対になる括弧を強調表示します（% キーでジャンプ）。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
            ui.checkbox(
                &mut self.settings_dialog.draft_config.editing.dabbrev_ignorecase,
                "動的補完 (dabbrev / Ctrl-L, Ctrl-M) で大文字小文字を同一視する",
            );
            ui.label(
                egui::RichText::new(
                    "  ※ バッファ内の既存単語を補完する際、先頭文字の大小を区別せず候補を抽出します。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
            ui.checkbox(
                &mut self.settings_dialog.draft_config.editing.trim_on_save,
                "ファイル保存時に行末の空白を自動削除する (trim_on_save / :set trim)",
            );
            ui.label(
                egui::RichText::new(
                    "  ※ :w 実行時に各行末尾の不要な半角・全角スペースやタブを除去して保存します。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
        });

        ui.add_space(8.0);
        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new("【検索オプション】").strong());
            ui.checkbox(
                &mut self.settings_dialog.draft_config.editing.ignorecase,
                "検索時に英大文字・小文字を同一視する (ignorecase / :set ic)",
            );
            ui.checkbox(
                &mut self.settings_dialog.draft_config.editing.smartcase,
                "大文字が含まれる場合のみ大文字・小文字を厳密に区別する (smartcase / :set scs)",
            );
            ui.add_space(2.0);
            ui.label(
                egui::RichText::new(
                    "  ※ 両方 ON にすると、小文字のみの検索語（例: /foo）は大文字小文字を無視し、大文字を含む検索語（例: /Foo）のみ厳密に一致させます。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
        });
    }

    /// 5-1. 独自ツール (Tools): 演出・省電力・Grep
    pub(super) fn render_category_tools_general(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        super::super::panels::ui_icons::ui_icon_heading(
            ui,
            super::super::panels::ui_icons::UiIcon::Wrench,
            "5. 独自ツール — 演出・省電力・Grep",
        );
        ui.label(
            egui::RichText::new(
                "OpenViVi 由来の削除演出、省電力制御、IME 自動復元、および Grep 検索の除外設定を行います。",
            )
            .color(pal.fg_dimmed),
        );
        ui.separator();

        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new("【GUI 演出・省電力・IME 連携】").strong());
            ui.checkbox(
                &mut self
                    .settings_dialog
                    .draft_config
                    .appearance
                    .gui
                    .enable_gravity_drop,
                "文字削除時の物理重力落下アニメーション (Particles / OpenViVi演出)",
            );
            ui.label(
                egui::RichText::new(
                    "  ※ Normal モードの 'x' や削除操作時に、消えた文字が画面下へ物理演算で落下します（:set particles / noparticles）。",
                )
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
                "アイドル時 CPU 0% 省電力リアクティブ制御 (Reactive Sleep)",
            );
            ui.label(
                egui::RichText::new(
                    "  ※ キー入力・カーソル点滅・アニメーションがない待機時の再描画を止め、CPU 消費と発熱を抑えます。",
                )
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
                "Insert モード復帰時に前回の IME 状態を自動復元する (IME Auto-Restore)",
            );
            ui.label(
                egui::RichText::new(
                    "  ※ Esc で Normal モードへ戻ると誤入力防止のため IME を自動 OFF にします。本設定が ON なら、次回 Insert/Replace 移行時に直前の ON 状態を復元します。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
        });

        ui.add_space(8.0);
        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new("【Grep 検索除外設定】").strong());
            ui.label(
                egui::RichText::new(
                    "カンマ区切りで除外フォルダ名またはファイルパターン（ワイルドカード * / ? 対応）を指定します。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
            ui.add_space(4.0);
            if ui
                .add(
                    egui::TextEdit::singleline(&mut self.settings_dialog.grep_exclude_buf)
                        .desired_width(f32::INFINITY)
                        .hint_text("例: target, node_modules, build, dist, *.min.js"),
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
                egui::RichText::new(
                    "  ※ ここで指定した除外パターンは、Ex コマンド (:grep) と左サイドバーの Grep 検索パネルの両方に適用されます。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
            ui.label(
                egui::RichText::new(
                    "  ※ ビルド成果物や依存フォルダ（target, node_modules, .git 等）を除外すると、大規模プロジェクトでも高速に検索できます。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
        });
    }

    /// 5-2. 独自ツール (Tools): ローマ字検索 (Migemo)
    pub(super) fn render_category_tools_migemo(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        super::super::panels::ui_icons::ui_icon_heading(
            ui,
            super::super::panels::ui_icons::UiIcon::Wrench,
            "5. 独自ツール — ローマ字日本語検索 (Migemo)",
        );
        ui.label(
            egui::RichText::new(
                "IME をオフにしたまま、ローマ字入力だけで漢字・ひらがな・カタカナ・記号を直接検索する機能の詳細と辞書配置ガイドです。",
            )
            .color(pal.fg_dimmed),
        );
        ui.separator();

        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new("【基本操作と検索例】").strong());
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
                    ui.label("ローマ字検索プロンプトを開始（Enter で実行、Esc でキャンセル）");
                    ui.end_row();
                    Self::nowrap_label(
                        ui,
                        egui::RichText::new(":migemo <語>")
                            .family(egui::FontFamily::Monospace)
                            .color(pal.accent_cyan),
                    );
                    ui.label("Ex コマンドから直接 Migemo 検索を実行");
                    ui.end_row();
                    Self::nowrap_label(
                        ui,
                        egui::RichText::new("n / N")
                            .family(egui::FontFamily::Monospace)
                            .color(pal.accent_cyan),
                    );
                    ui.label("次の一致箇所 / 前の一致箇所へジャンプ（通常検索と共通）");
                    ui.end_row();
                });
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(
                    "• 検索例: g/nihon → 日本/にほん/ニホン、g/kakko → 括弧/「」/（）/()、g/yajirushi → 矢印/→/←/=>",
                )
                .small()
                .color(pal.fg_dimmed),
            );
            ui.label(
                egui::RichText::new(
                    "• 促音（tt → っ）、拗音（kya/shu/cha）、撥音（nn → ん）に対応し、ヒット行へ自動スクロールします。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
        });

        ui.add_space(6.0);
        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new("【内蔵辞書（初期状態で即利用可能）】").strong());
            ui.label(
                egui::RichText::new(
                    "• ライセンス安全（MIT）な軽量内蔵辞書（約128語＋括弧・矢印・約物記号）をバイナリに同梱しています。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
            ui.label(
                egui::RichText::new(
                    "• 外部辞書を入れなくても、導入直後から基本語彙や記号類のローマ字検索が動作します。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
        });

        ui.add_space(6.0);
        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new("【外部 SKK 辞書の配置・設定ファイル】").strong());
            ui.label(
                egui::RichText::new(
                    "• 設定ファイルへのパス記述は不要です。下記の場所に辞書ファイルを置くだけで、起動時に自動検出・内蔵辞書と自動マージされます。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
            ui.add_space(3.0);
            ui.label(
                egui::RichText::new(
                    "  配置先 1 (推奨): %USERPROFILE%\\.vivivi\\SKK-JISYO.L  (または SKK-JISYO.M / SKK-JISYO)",
                )
                .small()
                .family(egui::FontFamily::Monospace)
                .color(pal.accent_cyan),
            );
            ui.label(
                egui::RichText::new(
                    "  配置先 2 (任意): カレントディレクトリまたは dict\\ 配下の SKK-JISYO.L / SKK-JISYO.M",
                )
                .small()
                .family(egui::FontFamily::Monospace)
                .color(pal.accent_cyan),
            );
            ui.add_space(3.0);
            ui.label(
                egui::RichText::new(
                    "• 推奨辞書: SKK-JISYO.L（大辞書 約10万語）／軽量版 SKK-JISYO.M（中辞書 約1.7万語）",
                )
                .small()
                .color(pal.fg_dimmed),
            );
            ui.label(
                egui::RichText::new(
                    "• 文字コードは UTF-8 / EUC-JP / Shift_JIS（CP932）を自動判別します。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
            ui.label(
                egui::RichText::new(
                    "• 配布元: https://github.com/skk-dev/dict （詳細は :help migemo を参照）",
                )
                .small()
                .color(pal.fg_dimmed),
            );
        });
    }

    /// 5-3. 独自ツール (Tools): インテリジェント入力支援・マクロ
    pub(super) fn render_category_tools_assist(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        super::super::panels::ui_icons::ui_icon_heading(
            ui,
            super::super::panels::ui_icons::UiIcon::Wrench,
            "5. 独自ツール — 入力支援・マクロ",
        );
        ui.label(
            egui::RichText::new(
                "コーディングや文章作成を高速化する 5 つの入力支援機能の操作方法・具体例・登録コマンドです。",
            )
            .color(pal.fg_dimmed),
        );
        ui.separator();

        let assist_items = [
            (
                "動的補完 (Dabbrev)",
                "Insert: Ctrl-L (次候補) / Ctrl-M (前候補)",
                "編集中バッファに既出の単語をカーソル近傍から距離優先で検索し、入力中の先頭語に一致する候補を循環補完します（大小無視は「4. 入力・編集」で切替）。",
            ),
            (
                "ダイナミックマクロ (Dynamic Macro)",
                "Alt-M / :dmacro",
                "直前のキー操作履歴から繰り返しパターンを自動推定し、1キーで再実行します。定型行の修正や同じ整形作業を連続して行う際に便利です。",
            ),
            (
                "字句編集予測 (LexEdit)",
                "Insert: Ctrl-J / :lexedit",
                "バッファ内の文脈と直前のトークン列を解析し、次に入力される可能性が高い語句や記号を予測補完します。",
            ),
            (
                "静的略語展開 (Abbreviation)",
                "Insert: Ctrl-;  /  登録: :abbrev <略語> <展開後>",
                "登録済みの短いキー語を定型文へ展開します。例: :ab addr user@example.com で登録後、addr の末尾で Ctrl-; を押すと展開。引数なし :ab で登録件数を確認。",
            ),
            (
                "Zen-Coding (Emmet)",
                "Insert: Ctrl-, / Alt-,  /  :zen",
                "短縮記法を HTML / XML タグ構造へ即時展開します。例: ul>li*3 を入力して展開すると <ul><li></li>...</ul> を生成（Normal 時の Ctrl-, は設定画面）。",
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
            egui::RichText::new(
                "※ 各機能の詳細例は :help dabbrev / :help tools でも確認できます。静的略語の登録は現在セッション中のみ有効です。",
            )
            .small()
            .color(pal.fg_dimmed),
        );
    }

    /// 6-1. キーマップ (Keymap): プリセット・基本操作
    pub(super) fn render_category_keymap_basic(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        super::super::panels::ui_icons::ui_icon_heading(
            ui,
            super::super::panels::ui_icons::UiIcon::Keyboard,
            "6. キーマップ — プリセット・基本操作",
        );
        ui.label(
            egui::RichText::new(
                "操作プリセットの切り替えおよび Vi 基本移動・編集キーのリファレンスです。",
            )
            .color(pal.fg_dimmed),
        );
        ui.separator();

        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                Self::nowrap_label(ui, "キーマッププリセット:");
                let preset_label = if self
                    .settings_dialog
                    .draft_config
                    .keymap
                    .preset
                    .eq_ignore_ascii_case("windows")
                {
                    "Windows (Ctrl+C/V/X/A/Z 優先)"
                } else {
                    "Vi (標準 Vim キーバインド)"
                };
                egui::ComboBox::from_id_salt("keymap_preset_combo")
                    .selected_text(preset_label)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut self.settings_dialog.draft_config.keymap.preset,
                            "vi".to_string(),
                            "Vi (標準 Vim キーバインド)",
                        );
                        ui.selectable_value(
                            &mut self.settings_dialog.draft_config.keymap.preset,
                            "windows".to_string(),
                            "Windows (Ctrl+C/V/X/A/Z 優先)",
                        );
                    });
            });
            ui.add_space(3.0);
            ui.label(
                egui::RichText::new(
                    "• Vi: Vim 標準のキー操作を優先します。Windows: Ctrl+C/V/X/A/Z をコピー・貼付・切取・全選択・元に戻すとして扱います。",
                )
                .small()
                .color(pal.fg_dimmed),
            );
        });

        ui.add_space(8.0);
        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new("【基本操作キー一覧】").strong());
            egui::Grid::new("keymap_basic_grid")
                .striped(true)
                .num_columns(3)
                .spacing([20.0, 6.0])
                .show(ui, |ui| {
                    Self::nowrap_label(ui, egui::RichText::new("モード / キー").strong());
                    Self::nowrap_label(ui, egui::RichText::new("機能・コマンド").strong());
                    Self::nowrap_label(ui, egui::RichText::new("説明").strong());
                    ui.end_row();

                    let keymaps = [
                        ("Normal", "h, j, k, l", "左・下・上・右カーソル移動"),
                        ("Normal", "gg / G", "ファイル先頭 / 末尾行へジャンプ"),
                        (
                            "Normal",
                            "i, a, o",
                            "Insert モード移行（カーソル位置・直後・次行）",
                        ),
                        (
                            "Normal",
                            "v, V, Ctrl-v",
                            "Visual モード（文字・行・矩形選択）",
                        ),
                        ("Normal", ":", "Ex コマンドライン入力へ移行"),
                        (
                            "Normal",
                            "u / Ctrl-r",
                            "アンドゥ（元に戻す） / リドゥ（やり直し）",
                        ),
                        ("Normal", "x / dd", "1文字削除（落下演出） / 1行削除"),
                        ("Normal", "yy / p / P", "行ヤンク / カーソル後・前に貼付"),
                        ("Insert", "Ctrl-[ / Esc", "Normal モードへ復帰"),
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

    /// 6-2. キーマップ (Keymap): 検索・ツール・入力支援
    pub(super) fn render_category_keymap_tools(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        super::super::panels::ui_icons::ui_icon_heading(
            ui,
            super::super::panels::ui_icons::UiIcon::Keyboard,
            "6. キーマップ — 検索・ツール・入力支援",
        );
        ui.label(
            egui::RichText::new(
                "検索、画面分割、独自ツール、および Insert モード入力支援のショートカット一覧です。",
            )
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
                    Self::nowrap_label(ui, egui::RichText::new("モード / キー").strong());
                    Self::nowrap_label(ui, egui::RichText::new("機能・コマンド").strong());
                    Self::nowrap_label(ui, egui::RichText::new("説明").strong());
                    ui.end_row();

                    let keymaps = [
                        ("Normal", "g/", "Migemo ローマ字日本語検索"),
                        ("Normal", "F1 / :help", "オンラインヘルプビューア起動"),
                        ("Normal", "F2 / F8", "アウトラインツリーの開閉"),
                        ("Normal", "F5", "罫線モード（描画・保護編集）切替"),
                        ("Normal", "F6", "クリップボード履歴モーダル表示"),
                        (
                            "Normal",
                            "F7 / :recent",
                            "最近使ったファイル・お気に入り表示",
                        ),
                        ("Normal", "F11", "Zen モード（集中執筆・音響）切替 (GUI)"),
                        ("Normal", ":filer", "2ペイン・ファイラー起動"),
                        ("Normal", ":preferences", "設定ダイアログ表示 (Ctrl+,)"),
                        (
                            "GUI",
                            "Ctrl+,",
                            "設定ダイアログを開く（Insert時はZen-Coding）",
                        ),
                        (
                            "GUI",
                            "Ctrl+e / Ctrl+w",
                            "サイドバー開閉 / 分割ウィンドウ操作プレフィックス",
                        ),
                        ("Normal", "gt / gT", "次のタブ / 前のタブへ切替"),
                        (
                            "Insert",
                            "Ctrl-l / Ctrl-m",
                            "動的補完 (Dabbrev) 次 / 前候補",
                        ),
                        ("Insert", "Alt-m", "ダイナミックマクロ実行"),
                        ("Insert", "Ctrl-j", "字句編集予測 (LexEdit)"),
                        ("Insert", "Ctrl-;", "静的略語展開 (Abbrev)"),
                        ("Insert", "Ctrl-, / Alt-,", "Zen-Coding (Emmet) 展開"),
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
