//! OnePointTips（操作ヒント）データ定義モジュール。
//!
//! ViVi 4 の「OnePointTips」ダイアログを現代の `vivivi` 向けに再構成した
//! 組み込み操作ヒント集（日本語 / 英語）を提供します。

/// 1件の OnePointTips エントリ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OnePointTip {
    /// ヒントのタイトル（日本語）
    pub title: &'static str,
    /// ヒントのタイトル（英語）
    pub title_en: &'static str,
    /// カテゴリ名（日本語・表示バッジ用）
    pub category: &'static str,
    /// カテゴリ名（英語・表示バッジ用）
    pub category_en: &'static str,
    /// 代表的なショートカットまたは Ex コマンド
    pub shortcut: &'static str,
    /// 本文（日本語・操作説明）
    pub body: &'static str,
    /// 本文（英語・操作説明）
    pub body_en: &'static str,
}

impl OnePointTip {
    /// 言語フラグに応じたタイトルを返します。
    #[inline]
    pub fn title_for(&self, is_ja: bool) -> &'static str {
        crate::i18n::tr(is_ja, self.title, self.title_en)
    }

    /// 言語フラグに応じたカテゴリ名を返します。
    #[inline]
    pub fn category_for(&self, is_ja: bool) -> &'static str {
        crate::i18n::tr(is_ja, self.category, self.category_en)
    }

    /// 言語フラグに応じた本文を返します。
    #[inline]
    pub fn body_for(&self, is_ja: bool) -> &'static str {
        crate::i18n::tr(is_ja, self.body, self.body_en)
    }
}

/// `vivivi` 組み込みの OnePointTips 一覧。
pub const ONE_POINT_TIPS: &[OnePointTip] = &[
    OnePointTip {
        title: "Alt キーでメニューをキーボード操作",
        title_en: "Navigate Menus with the Alt Key",
        category: "GUI / 操作",
        category_en: "GUI / Navigation",
        shortcut: "Alt / Alt+F, E, V, W, T, H",
        body: "GUI 版では Alt キーを単押しすると、上部メニューバーにフォーカスが移動します。\n\n• 矢印キー（または h/j/k/l）でメニュー項目を選び、Enter で実行できます。\n• Esc を押すとメニューを閉じて即座にエディタへ戻れます。\n• Alt+F（ファイル）や Alt+T（ツール）のようなアクセスキーでの直接展開も便利です。",
        body_en: "In the GUI, tap Alt to focus the top menu bar.\n\n• Move with arrow keys (or h/j/k/l) and press Enter to run an item.\n• Press Esc to close the menu and return to the editor.\n• Use access keys like Alt+F (File) or Alt+T (Tools) to open a menu directly.",
    },
    OnePointTip {
        title: "ローマ字のまま日本語を検索 (Migemo)",
        title_en: "Search Japanese with Romaji (Migemo)",
        category: "検索",
        category_en: "Search",
        shortcut: "/ (Migemo ON) / g/",
        body: "Migemo が有効なら、IME を ON にせずローマ字入力だけで漢字・ひらがな・カタカナをまとめて検索できます。\n\n例: 「nihongo」→「日本語 / にほんご / ニホンゴ」に一致。\n• Normal モードで g/ を使うか、:migemo <語句> で明示的に実行できます。\n• 詳しくは :help migemo をご覧ください。",
        body_en: "With Migemo enabled, you can match Japanese kanji, hiragana, and katakana using plain ASCII romaji without toggling your IME.\n\nExample: \"nihongo\" matches Japanese variants automatically.\n• Use g/ in Normal mode or run :migemo <query>.\n• See :help migemo for details.",
    },
    OnePointTip {
        title: "Unicode 罫線の自動結合描画",
        title_en: "Auto-Joining Unicode Box Drawing",
        category: "編集モード",
        category_en: "Edit Mode",
        shortcut: "F5 / :keisen",
        body: "F5 キーで罫線モードに切り替えると、カーソル移動に合わせて上下左右の罫線が自動で綺麗に結合されます。\n\n• Ctrl+矢印キーで線を伸ばし、交差点は自動で「┼」「┬」「├」などに結合します。\n• 枠の内側に文字を入れても右枠がズレない「罫線保護編集」に対応しています。\n• 詳しくは :help keisen をご覧ください。",
        body_en: "Press F5 to toggle Keisen (box-drawing) mode, where lines automatically join as you move.\n\n• Hold Ctrl + Arrow keys to extend lines with automatic corner and junction merging.\n• Keisen-protect editing keeps right borders aligned when typing inside a box.\n• See :help keisen for details.",
    },
    OnePointTip {
        title: "インライン CSV / TSV 自動整列",
        title_en: "Inline CSV / TSV Column Alignment",
        category: "編集モード",
        category_en: "Edit Mode",
        shortcut: ":csv / :tsv / :normal",
        body: "CSV や TSV ファイルを開いて :csv（または :tsv）を実行すると、各列の最大幅を自動計算してテーブル状に整列表示したまま編集できます。\n\n• ダブルクォートで囲まれたカンマ・改行も壊さずに透過的に扱えます。\n• 元のプレーンテキスト表示に戻すときは :normal を実行してください。\n• 詳しくは :help csv をご覧ください。",
        body_en: "Run :csv (or :tsv) on a delimited file to visually align columns into a readable table while editing.\n\n• Quoted commas and newlines remain intact.\n• Run :normal to return to plain-text display.\n• See :help csv for details.",
    },
    OnePointTip {
        title: "ダイナミックマクロで繰り返しを自動再現",
        title_en: "Auto-Repeat Edits with Dynamic Macro",
        category: "マクロ",
        category_en: "Macros",
        shortcut: "Alt-M",
        body: "同じパターンの編集を 2 回ほど繰り返したあとで Alt-M を押すと、直前のキー操作の繰り返しを自動推測して続きを実行します。\n\n• qa ... q のような事前の記録開始は不要です。\n• 行ごとの定型修正やデータ整形など「あ、これ何回も同じことやってる」と気づいた瞬間にそのまま使えます。",
        body_en: "After repeating a similar edit twice, press Alt-M to detect the pattern and automatically run the next repetition.\n\n• No advance recording (like qa ... q) is needed.\n• Ideal for quick repetitive line edits and cleanup.",
    },
    OnePointTip {
        title: "クリップボード履歴から過去のコピーを再利用",
        title_en: "Reuse Past Copies from Clipboard History",
        category: "クリップボード",
        category_en: "Clipboard",
        shortcut: "F6 / :cbhist",
        body: "F6 キーでクリップボード履歴モーダルを開けます。\n\n• 過去にヤンク・コピーしたテキストを一覧でプレビューできます。\n• j/k（または矢印キー）で選択して Enter を押すか、ダブルクリックするとカーソル位置へ即座に貼り付けられます。\n• OS クリップボードとの同期設定は :help clipboard を参照してください。",
        body_en: "Press F6 to open the Clipboard History dialog.\n\n• Preview previously yanked and copied snippets in a list.\n• Select with j/k (or arrows) and press Enter, or double-click to paste at the cursor.\n• See :help clipboard for OS sync options.",
    },
    OnePointTip {
        title: "矩形（ブロック）選択で縦一括編集",
        title_en: "Batch Column Edits with Block Selection",
        category: "選択 / 編集",
        category_en: "Selection / Edit",
        shortcut: "Ctrl-V",
        body: "Normal モードで Ctrl-V（または Ctrl-Q）を押すと矩形ビジュアルモードに入ります。\n\n• I（先頭挿入）/ A（末尾追加）: 選択した全行の同じ列へ一括で文字を追加\n• c / r: 選択矩形を一括で置換／1文字で塗りつぶし\n• :calc / :sum: 矩形選択した数値の合計・平均・最大・最小を集計できます。",
        body_en: "Press Ctrl-V (or Ctrl-Q) in Normal mode to enter Visual Block mode.\n\n• I / A: Insert or append text across every selected line.\n• c / r: Change or fill the selected rectangular region.\n• :calc / :sum: Compute sum, average, min, and max of selected numbers.",
    },
    OnePointTip {
        title: "アウトラインツリーで見出し・関数へ瞬時に移動",
        title_en: "Jump to Headings & Symbols via Outline",
        category: "ナビゲーション",
        category_en: "Navigation",
        shortcut: "F2 / F8 / :outline",
        body: "F2 または F8 キーでアウトラインサイドバーを開くと、Markdown の見出しやソースコードの関数・構造体一覧がツリー表示されます。\n\n• 項目をクリックまたは Enter で該当行へジャンプします。\n• 開いた状態で Tab や Esc を押すとエディタ本文へスムーズに戻れます。\n• 詳しくは :help outline をご覧ください。",
        body_en: "Press F2 or F8 to open the Outline sidebar showing Markdown headings and source code symbols.\n\n• Click an entry or press Enter to jump directly to its line.\n• Press Tab or Esc to return focus to the editor.\n• See :help outline for details.",
    },
    OnePointTip {
        title: "インライン数式計算 (:calc)",
        title_en: "Inline Expression Calculator (:calc)",
        category: "ツール",
        category_en: "Tools",
        shortcut: ":calc <expr> / :sum",
        body: ":calc (1200 + 350) * 1.1 のように入力すると、エディタから離れずに計算結果を確認できます。\n\n• ちょっとした見積もりや割合計算に便利です。\n• 矩形選択（Ctrl-V）した複数行の数値に対して :calc や :sum を実行すると、合計・平均・最大・最小・標準偏差を一括集計します。\n• 詳しくは :help calc をご覧ください。",
        body_en: "Run :calc (1200 + 350) * 1.1 to evaluate expressions without leaving the editor.\n\n• Great for quick estimates and percentages.\n• On a Visual Block selection of numbers, :calc or :sum summarizes total, average, min, max, and stddev.\n• See :help calc for details.",
    },
    OnePointTip {
        title: "テキストのケース・全角半角変換",
        title_en: "Case & Full/Half-Width Conversion",
        category: "変換",
        category_en: "Convert",
        shortcut: ":zenkaku / :hankaku / gU / gu",
        body: "選択範囲や現在行の文字種をまとめて変換できます。\n\n• :zenkaku / :hankaku: 全角⇔半角の一括変換\n• gU + モーション / gu + モーション: 大文字化／小文字化（例: gUiw で単語全体を大文字化）\n• かな⇔カナ変換などの詳細は :help conv をご覧ください。",
        body_en: "Convert character casing and width across the current line or selection.\n\n• :zenkaku / :hankaku: Convert between full-width and half-width forms.\n• gU / gu + motion: Uppercase or lowercase (e.g., gUiw for a word).\n• See :help conv for kana conversions and more.",
    },
    OnePointTip {
        title: "外部コマンドの実行とパイプ連携",
        title_en: "Run External Commands & Pipes",
        category: "外部連携",
        category_en: "External",
        shortcut: ":cmd / :! / :r! / :w !",
        body: "エディタから直接外部コマンドを実行し、結果をバッファへ取り込めます。\n\n• :! <cmd>: シェルコマンド実行（選択中は標準入力へパイプ）\n• :r! <cmd>: コマンドの標準出力を現在行の直後へ挿入\n• :w !<cmd>: バッファ全体（または選択範囲）を外部ツールへ送信\n• :cmd で対話型の実行ダイアログも開けます。",
        body_en: "Run shell commands directly from the editor and pipe text freely.\n\n• :! <cmd>: Execute a shell command (pipes selection to stdin).\n• :r! <cmd>: Insert command output below the current line.\n• :w !<cmd>: Send buffer or selection to an external tool.\n• Use :cmd to open the interactive command dialog.",
    },
    OnePointTip {
        title: "2ペインファイラーで素早くファイル探索",
        title_en: "Browse Quickly with the 2-Pane Filer",
        category: "ファイル操作",
        category_en: "Files",
        shortcut: ":filer / :explore",
        body: ":filer コマンドでキーボード操作に特化した左右 2 ペインのファイラーを起動できます。\n\n• Tab: 左右ペインの切替 / Enter: フォルダ移動・ファイルを開く\n• Space: 複数ファイルの選択トグル\n• c / m / d: 反対ペインへコピー・移動・削除\n• 詳しくは :help tools をご覧ください。",
        body_en: "Run :filer to launch the keyboard-driven dual-pane file manager.\n\n• Tab: Switch panes / Enter: Open folder or file.\n• Space: Toggle multi-selection.\n• c / m / d: Copy, move, or delete items across panes.\n• See :help tools for details.",
    },
    OnePointTip {
        title: "画面分割で複数箇所を同時に見比べる",
        title_en: "Compare Sections with Split Windows",
        category: "ウィンドウ",
        category_en: "Windows",
        shortcut: ":sp / :vsp / Ctrl-W",
        body: ":split（上下分割）や :vsplit（左右分割）で、1 つのタブ内に複数のペインを並べられます。\n\n• Ctrl-W + h/j/k/l でフォーカス移動、Ctrl-W + w で順送り切替。\n• :close でカレントペインを閉じ、:only で単一表示へ戻せます。\n• 詳しくは :help split をご覧ください。",
        body_en: "Use :split (horizontal) or :vsplit (vertical) to view multiple panes in one tab.\n\n• Ctrl-W + h/j/k/l moves focus; Ctrl-W + w cycles panes.\n• :close closes the current pane; :only restores a single view.\n• See :help split for details.",
    },
    OnePointTip {
        title: "マルチタブで複数ファイルを整理",
        title_en: "Organize Files with Multiple Tabs",
        category: "タブ",
        category_en: "Tabs",
        shortcut: ":tabnew / gt / gT",
        body: ":tabnew [file] で新規タブを開き、複数のファイルを切り替えながら作業できます。\n\n• gt / gT で次／前のタブへ移動（例: 2gt で 2 番目のタブへ直接移動）。\n• :tabclose で現在のタブを閉じ、:tabonly で他のタブをまとめて閉じられます。\n• ウィンドウへのファイルドラッグ＆ドロップでも新規タブで開けます。",
        body_en: "Open new tabs with :tabnew [file] to keep multiple buffers organized.\n\n• Use gt / gT to switch tabs (e.g., 2gt jumps to tab 2).\n• :tabclose closes the current tab; :tabonly closes all others.\n• Drag and drop files into the window to open them in new tabs.",
    },
    OnePointTip {
        title: "Markdown リアルタイムプレビュー",
        title_en: "Live Markdown Preview",
        category: "表示",
        category_en: "View",
        shortcut: ":mdpreview / :mdp",
        body: "Markdown ファイルを編集中に :mdpreview（短縮 :mdp）を実行すると、見出し・テーブル・コードブロックを整形したプレビューを表示できます。\n\n• Mermaid コードブロックはオフラインのまま図として自動描画され、クリックで拡大・原寸表示できます。\n• m キーまたは上部ボタンで「プレビュー」と「生 Markdown」を即座に切り替えられます。",
        body_en: "Run :mdpreview (or :mdp) while editing Markdown to view formatted headings, tables, and code blocks.\n\n• Mermaid blocks render offline automatically; click a diagram to zoom.\n• Press m or use the top button to toggle between Preview and Raw source.",
    },
    OnePointTip {
        title: "LSP 連携による定義ジャンプとホバー表示",
        title_en: "Go-to-Definition & Hover via LSP",
        category: "開発支援",
        category_en: "Dev Tools",
        shortcut: ":lsp start / gd / K",
        body: ":lsp start で言語サーバー（rust-analyzer 等）を起動すると、IDE 並みの支援機能を利用できます。\n\n• gd: カーソル位置シンボルの定義元へジャンプ\n• K: 型情報やドキュメントをホバー表示\n• :lsp diag: エラー・警告の診断パネルを表示／非表示\n• 終了時は :lsp stop で停止できます。",
        body_en: "Run :lsp start to connect a language server (e.g. rust-analyzer) for IDE features.\n\n• gd: Jump to definition of the symbol under the cursor.\n• K: Show hover type info and documentation.\n• :lsp diag: Toggle the diagnostics panel.\n• Run :lsp stop to shut down the server.",
    },
    OnePointTip {
        title: "バイナリエディタ (Hex モード) 切替",
        title_en: "Switch to Binary / Hex Mode",
        category: "表示",
        category_en: "View",
        shortcut: ":hex / :binary / :text",
        body: ":hex（または :binary）で 16 進ダンプ＋ASCII 並行表示のバイナリ編集モードへ切り替わります。\n\n• Tab で 16 進ペインと ASCII ペインを行き来し、直接バイト値を上書きできます。\n• u / Ctrl-r で Undo / Redo も利用でき、編集後は :text で通常モードへ戻れます。\n• 詳しくは :help tools をご覧ください。",
        body_en: "Use :hex (or :binary) to edit files in side-by-side hexadecimal and ASCII view.\n\n• Press Tab to switch between hex and ASCII panes and overwrite bytes.\n• u / Ctrl-r supports Undo/Redo. Return to normal view with :text.\n• See :help tools for details.",
    },
    OnePointTip {
        title: "末尾の不要な空白を一括トリミング",
        title_en: "Trim Trailing Whitespace",
        category: "整形",
        category_en: "Format",
        shortcut: ":trim / :set trim",
        body: ":trim を実行すると、バッファ全体（または選択範囲）の行末に残った不要な半角スペース・タブ・全角スペースを一括除去できます。\n\n• :trim half: 半角スペースとタブのみ削除\n• :trim zenkaku: 全角スペースのみ削除\n• :set trim を有効にしておくと、:w 保存時に自動でトリミングされます。",
        body_en: "Run :trim to strip trailing spaces, tabs, and full-width spaces across the buffer or selection.\n\n• :trim half: Remove only ASCII spaces and tabs.\n• :trim zenkaku: Remove only full-width spaces.\n• Enable :set trim to automatically trim on save (:w).",
    },
    OnePointTip {
        title: "カラーテーマとカーソル形状のカスタマイズ",
        title_en: "Customize Color Theme & Cursor Shape",
        category: "外観",
        category_en: "Appearance",
        shortcut: "Ctrl-, / :colo / :set cursor_shape=...",
        body: "Ctrl-, で設定ダイアログを開くと、カラーテーマ（Tokyo Night / Zed One Dark 等）、フォントサイズ、カーソル形状をライブ変更できます。\n\n• コマンドから :colorscheme <テーマ名> でも即時切替可能です。\n• カーソル形状は :set cursor_shape=auto|block|beam|underline で調整できます。\n• 詳しくは :help theme / :help config をご覧ください。",
        body_en: "Press Ctrl-, to open Preferences and tweak themes, font size, and cursor shape with live preview.\n\n• Run :colorscheme <name> to switch themes from the command line.\n• Set cursor shape with :set cursor_shape=auto|block|beam|underline.\n• See :help theme / :help config for details.",
    },
    OnePointTip {
        title: "ヘルプ・チートシートをいつでも確認",
        title_en: "Built-in Help & Cheatsheet",
        category: "ヘルプ",
        category_en: "Help",
        shortcut: "F1 / :help [topic]",
        body: "操作に迷ったら F1 キーまたは :help を実行してください。目次テーブルの各リンクをクリックするだけで、機能別のヘルプページへ直接移動できます。\n\n• ツールバーの「目次」ボタンでいつでも index.md に戻れます。\n• :help keisen や :help tools のようにトピック名を直接指定することも可能です。",
        body_en: "Press F1 or run :help whenever you need a refresher. Click links in the index to browse topic guides.\n\n• Click the Index button in the toolbar to return to index.md.\n• Jump directly to a topic with :help keisen or :help tools.",
    },
    OnePointTip {
        title: "サイドバー Grep 検索でプロジェクト内を非同期横断検索",
        title_en: "Async Project-Wide Grep Search",
        category: "検索",
        category_en: "Search",
        shortcut: "Ctrl+Shift+F",
        body: "GUI 版では Ctrl+Shift+F でサイドバーの Grep 検索タブを開けます。\n\n• 対象フォルダは既定で現在のルートフォルダ、拡張子フィルタは既定で「md,txt」です。\n• バックグラウンドで非同期実行されるため UI が固まらず、「中止」ボタンでいつでも中断できます。\n• 結果をクリックすると対象ファイル・該当行へ直接ジャンプします。",
        body_en: "In the GUI, press Ctrl+Shift+F to open the sidebar Grep search tab.\n\n• Defaults to the current root folder with extension filter \"md,txt\".\n• Runs asynchronously so the UI stays responsive; click Stop to cancel.\n• Click any match to jump straight to that file and line.",
    },
    OnePointTip {
        title: "コマンド・検索履歴を上下キーで呼び出し",
        title_en: "Recall Command & Search History",
        category: "操作",
        category_en: "Navigation",
        shortcut: ": / / / ? + ↑ / ↓",
        body: "Ex コマンド（:）や検索（/・?）の入力中に ↑ / ↓ キーを押すと、過去に実行したコマンドや検索語をさかのぼって呼び出せます。\n\n• 履歴は history.toml に自動保存され、アプリを再起動してもそのまま残ります。\n• 長い置換コマンド（:%s/...）やよく使う Grep・検索パターンを打ち直す手間を省けます。",
        body_en: "Press Up / Down while entering Ex commands (:) or searches (/ or ?) to cycle through previous entries.\n\n• History is persisted in history.toml across restarts.\n• Reuse long substitute commands (:%s/...) and search patterns effortlessly.",
    },
    OnePointTip {
        title: "Zen モードと集中音響で執筆に没頭",
        title_en: "Focus Writing with Zen Mode & Audio",
        category: "表示 / 集中",
        category_en: "View / Focus",
        shortcut: "F11 / :help zen",
        body: "GUI 版で F11 を押すと、メニュー・タブ・サイドバーを隠した集中執筆モード（Zen モード）へ切り替わります。\n\n• 右上バーにポモドーロタイマー（25:00 作業 / 05:00 休憩）を搭載しています。\n• スピーカーアイコンから 5 種のカラーノイズ（既定音量 20%）をオフライン再生できます。\n• 各ノイズの特徴や選び方は :help zen をご覧ください。",
        body_en: "Press F11 in the GUI to hide menus, tabs, and sidebars for distraction-free writing.\n\n• Includes a Pomodoro timer (25:00 work / 05:00 break) in the top-right bar.\n• Toggle 5 built-in ambient color noises (default 20% volume) completely offline.\n• See :help zen for details.",
    },
    OnePointTip {
        title: "Git 変更ハンクをその場で比較・巻き戻し",
        title_en: "Inspect & Revert Git Hunks Inline",
        category: "Git 連携",
        category_en: "Git",
        shortcut: "]c / [c / :gitdiff / :gitrevert",
        body: "Git リポジトリ内のファイルでは、行番号横のガターに変更箇所が色付きで表示されます。\n\n• ]c / [c: 次の／前の変更ハンクへジャンプ\n• :gitdiff: HEAD との差分をその場でプレビュー\n• :gitrevert: カーソル位置のハンクだけを HEAD の状態へ巻き戻し\n• :gitadd / :gitunstage でステージング操作も行えます。",
        body_en: "Inside a Git repository, colored gutter markers highlight changed lines.\n\n• ]c / [c: Jump to the next / previous hunk.\n• :gitdiff: Preview the diff against HEAD inline.\n• :gitrevert: Revert only the hunk at the cursor.\n• Stage or unstage changes with :gitadd / :gitunstage.",
    },
    OnePointTip {
        title: "2 ファイル・タブを並べて文書比較 (Diff)",
        title_en: "Side-by-Side Document Diff",
        category: "ツール",
        category_en: "Tools",
        shortcut: "ツール > 文書比較 (Diff)...",
        body: "GUI 版の「ツール > 文書比較 (Diff)...」から、2 つの文書を左右に並べて比較できます。\n\n• 現在開いているタブ同士の選択や、任意の外部ファイル読み込みに対応しています。\n• ワンクリックで左右入替ができ、文字コード自動判定（UTF-8 / Shift-JIS / EUC-JP）も効きます。",
        body_en: "Open Tools > Compare Documents (Diff)... in the GUI to compare two files side by side.\n\n• Pick from open tabs or load external files from disk.\n• Swap left/right panes with one click; encoding auto-detection is supported.",
    },
    OnePointTip {
        title: "圧縮ファイル (.zip) の中身をそのまま閲覧",
        title_en: "Browse .zip Archives Directly",
        category: "ファイル操作",
        category_en: "Files",
        shortcut: "Enter / ダブルクリック",
        body: ".zip ファイルをそのまま開くと、アーカイブ内のファイル一覧（種別・サイズ・更新日時・パス）が読み取り専用バッファとして表示されます。\n\n• 見たいエントリで Enter（GUI はダブルクリック）を押すと、中身を新しい読み取り専用タブとしてメモリ展開して閲覧できます。\n• Windows 製 ZIP の Shift-JIS 日本語ファイル名にも対応しています。",
        body_en: "Open a .zip file to list its entries (type, size, timestamp, path) in a read-only buffer.\n\n• Press Enter (or double-click in GUI) on an entry to view its contents in a new read-only tab.\n• Supports UTF-8 and Shift-JIS entry filenames.",
    },
    OnePointTip {
        title: "最近使ったファイル & お気に入りに素早くアクセス",
        title_en: "Quick Access to Recent & Favorites",
        category: "ファイル操作",
        category_en: "Files",
        shortcut: "F7 / :recent / :fav",
        body: "F7 キー（または :recent / :mru）で最近使ったファイルとお気に入りの一覧モーダルを開けます。\n\n• 毎日触るメモや設定ファイルは、開いた状態で :fav を実行するとお気に入りに登録（もう一度で解除）できます。\n• 深いフォルダ構造を毎回たどらずに目的のファイルへすぐ戻れます。",
        body_en: "Press F7 (or run :recent / :mru) to open the Recent Files & Favorites modal.\n\n• Run :fav while viewing a file to toggle its favorite status.\n• Return to daily notes and configs without digging through folders.",
    },
    OnePointTip {
        title: "ファイル情報の確認と画面再描画",
        title_en: "File Info & Screen Redraw",
        category: "ナビゲーション",
        category_en: "Navigation",
        shortcut: "Ctrl+G / Ctrl+L",
        body: "Normal モードで現在ファイルの情報を素早く確認したいときは Ctrl+G を押してください。\n\n• 現在のファイル名・総行数・バイトサイズ・カーソル位置（割合・行・列）がステータスラインに表示されます。\n• 画面表示をリフレッシュしたいときは Ctrl+L で再描画できます。",
        body_en: "Press Ctrl+G in Normal mode to display file information in the status line.\n\n• Shows filename, total lines, byte size, and cursor position.\n• Press Ctrl+L anytime to refresh the screen.",
    },
    OnePointTip {
        title: "サイドバー Git パネルで変更ファイルと簡易 Diff を確認",
        title_en: "Sidebar Git Panel & Inline Diff",
        category: "Git 連携",
        category_en: "Git",
        shortcut: "Sidebar > Git (GUI)",
        body: "GUI 版の左サイドバーにある「Git」タブは、安全に閲覧・移動できる閲覧専用（Read-only）パネルです（書き込み系の Git コマンドは実行しません）。\n\n• 変更・追加・未追跡・削除ファイルだけを一覧表示し、クリックすると下段に前後 3 行コンテキスト付きの赤／緑簡易 Diff が表示されます。\n• ファイルをダブルクリック、または Hunk ヘッダー（@@ line XX @@）をクリックするとエディタ該当行へジャンプできます。\n• エディタ左ガターの色バー（緑: 追加／青: 変更／赤: 削除）とも連動しています。",
        body_en: "The Git tab in the GUI sidebar is a safe read-only panel (never executes mutating Git commands).\n\n• Lists modified, added, untracked, and deleted files with a compact red/green diff preview.\n• Double-click a file or click a hunk header (@@ line XX @@) to jump to that line.\n• Synced with the editor gutter change indicators.",
    },
];

/// 登録されている OnePointTips の総数を返します。
pub const fn tip_count() -> usize {
    ONE_POINT_TIPS.len()
}

/// 指定インデックス（範囲外は剰余で循環）の OnePointTip を返します。
pub fn get_tip(index: usize) -> &'static OnePointTip {
    &ONE_POINT_TIPS[index % ONE_POINT_TIPS.len()]
}
