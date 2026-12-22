//! OnePointTips（操作ヒント）データ定義モジュール。
//!
//! ViVi 4 の「OnePointTips」ダイアログを現代の `vivivi` 向けに再構成した
//! 組み込み操作ヒント集を提供します。

/// 1件の OnePointTips エントリ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OnePointTip {
    /// ヒントのタイトル
    pub title: &'static str,
    /// カテゴリ名（表示バッジ用）
    pub category: &'static str,
    /// 代表的なショートカットまたは Ex コマンド
    pub shortcut: &'static str,
    /// 本文（操作説明）
    pub body: &'static str,
}

/// `vivivi` 組み込みの OnePointTips 一覧。
pub const ONE_POINT_TIPS: &[OnePointTip] = &[
    OnePointTip {
        title: "Alt キーでメニューをキーボード操作",
        category: "GUI / 操作",
        shortcut: "Alt / Alt+F, E, V, W, T, H",
        body: "GUI 版では Alt キーを単押しすると、上部メニューバーにフォーカスが移動します。\n\n• 矢印キー（または h/j/k/l）でメニュー項目を選び、Enter で実行できます。\n• Esc を押すとメニューを閉じて即座にエディタへ戻れます。\n• Alt+F（ファイル）や Alt+T（ツール）のようなアクセスキーでの直接展開も便利です。",
    },
    OnePointTip {
        title: "ローマ字のまま日本語を検索 (Migemo)",
        category: "検索",
        shortcut: "/ (Migemo ON) / g/",
        body: "Migemo が有効なら、IME を ON にせずローマ字入力だけで漢字・ひらがな・カタカナをまとめて検索できます。\n\n例: 「nihongo」→「日本語 / にほんご / ニホンゴ」に一致。\n• Normal モードで g/ を使うか、:migemo <語句> で明示的に実行できます。\n• 詳しくは :help migemo をご覧ください。",
    },
    OnePointTip {
        title: "Unicode 罫線の自動結合描画",
        category: "編集モード",
        shortcut: "F5 / :keisen",
        body: "F5 キーで罫線モードに切り替えると、カーソル移動に合わせて上下左右の罫線が自動で綺麗に結合されます。\n\n• Ctrl+矢印キーで線を伸ばし、交差点は自動で「┼」「┬」「├」などに結合します。\n• 枠の内側に文字を入れても右枠がズレない「罫線保護編集」に対応しています。\n• 詳しくは :help keisen をご覧ください。",
    },
    OnePointTip {
        title: "インライン CSV / TSV 自動整列",
        category: "編集モード",
        shortcut: ":csv / :tsv / :normal",
        body: "CSV や TSV ファイルを開いて :csv（または :tsv）を実行すると、各列の最大幅を自動計算してテーブル状に整列表示したまま編集できます。\n\n• ダブルクォートで囲まれたカンマ・改行も壊さずに透過的に扱えます。\n• 元のプレーンテキスト表示に戻すときは :normal を実行してください。\n• 詳しくは :help csv をご覧ください。",
    },
    OnePointTip {
        title: "ダイナミックマクロで繰り返しを自動再現",
        category: "マクロ",
        shortcut: "Alt-M",
        body: "同じパターンの編集を 2 回ほど繰り返したあとで Alt-M を押すと、直前のキー操作の繰り返しを自動推測して続きを実行します。\n\n• qa ... q のような事前の記録開始は不要です。\n• 行ごとの定型修正やデータ整形など「あ、これ何回も同じことやってる」と気づいた瞬間にそのまま使えます。",
    },
    OnePointTip {
        title: "クリップボード履歴から過去のコピーを再利用",
        category: "クリップボード",
        shortcut: "F6 / :cbhist",
        body: "F6 キーでクリップボード履歴モーダルを開けます。\n\n• 過去にヤンク・コピーしたテキストを一覧でプレビューできます。\n• j/k（または矢印キー）で選択して Enter を押すか、ダブルクリックするとカーソル位置へ即座に貼り付けられます。\n• OS クリップボードとの同期設定は :help clipboard を参照してください。",
    },
    OnePointTip {
        title: "矩形（ブロック）選択で縦一括編集",
        category: "選択 / 編集",
        shortcut: "Ctrl-V",
        body: "Normal モードで Ctrl-V（または Ctrl-Q）を押すと矩形ビジュアルモードに入ります。\n\n• I（先頭挿入）/ A（末尾追加）: 選択した全行の同じ列へ一括で文字を追加\n• c / r: 選択矩形を一括で置換／1文字で塗りつぶし\n• :calc / :sum: 矩形選択した数値の合計・平均・最大・最小を集計できます。",
    },
    OnePointTip {
        title: "アウトラインツリーで見出し・関数へ瞬時に移動",
        category: "ナビゲーション",
        shortcut: "F2 / F8 / :outline",
        body: "F2 または F8 キーでアウトラインサイドバーを開くと、Markdown の見出しやソースコードの関数・構造体一覧がツリー表示されます。\n\n• 項目をクリックまたは Enter で該当行へジャンプします。\n• 開いた状態で Tab や Esc を押すとエディタ本文へスムーズに戻れます。\n• 詳しくは :help outline をご覧ください。",
    },
    OnePointTip {
        title: "インライン数式計算 (:calc)",
        category: "ツール",
        shortcut: ":calc <式> / :sum",
        body: ":calc (1200 + 350) * 1.1 のように入力すると、エディタから離れずに計算結果を確認できます。\n\n• ちょっとした見積もりや割合計算に便利です。\n• 矩形選択（Ctrl-V）した複数行の数値に対して :calc や :sum を実行すると、合計・平均・最大・最小・標準偏差を一括集計します。\n• 詳しくは :help calc をご覧ください。",
    },
    OnePointTip {
        title: "テキストのケース・全角半角変換",
        category: "変換",
        shortcut: ":zenkaku / :hankaku / gU / gu",
        body: "選択範囲や現在行の文字種をまとめて変換できます。\n\n• :zenkaku / :hankaku: 全角⇔半角の一括変換\n• gU + モーション / gu + モーション: 大文字化／小文字化（例: gUiw で単語全体を大文字化）\n• かな⇔カナ変換などの詳細は :help conv をご覧ください。",
    },
    OnePointTip {
        title: "外部コマンドの実行とパイプ連携",
        category: "外部連携",
        shortcut: ":cmd / :! / :r! / :w !",
        body: "エディタから直接外部コマンドを実行し、結果をバッファへ取り込めます。\n\n• :! <cmd>: シェルコマンド実行（選択中は標準入力へパイプ）\n• :r! <cmd>: コマンドの標準出力を現在行の直後へ挿入\n• :w !<cmd>: バッファ全体（または選択範囲）を外部ツールへ送信\n• :cmd で対話型の実行ダイアログも開けます。",
    },
    OnePointTip {
        title: "2ペインファイラーで素早くファイル探索",
        category: "ファイル操作",
        shortcut: ":filer / :explore",
        body: ":filer コマンドでキーボード操作に特化した左右 2 ペインのファイラーを起動できます。\n\n• Tab: 左右ペインの切替 / Enter: フォルダ移動・ファイルを開く\n• Space: 複数ファイルの選択トグル\n• c / m / d: 反対ペインへコピー・移動・削除\n• 詳しくは :help tools をご覧ください。",
    },
    OnePointTip {
        title: "画面分割で複数箇所を同時に見比べる",
        category: "ウィンドウ",
        shortcut: ":sp / :vsp / Ctrl-W",
        body: ":split（上下分割）や :vsplit（左右分割）で、1 つのタブ内に複数のペインを並べられます。\n\n• Ctrl-W + h/j/k/l でフォーカス移動、Ctrl-W + w で順送り切替。\n• :close でカレントペインを閉じ、:only で単一表示へ戻せます。\n• 詳しくは :help split をご覧ください。",
    },
    OnePointTip {
        title: "マルチタブで複数ファイルを整理",
        category: "タブ",
        shortcut: ":tabnew / gt / gT",
        body: ":tabnew [file] で新規タブを開き、複数のファイルを切り替えながら作業できます。\n\n• gt / gT で次／前のタブへ移動（例: 2gt で 2 番目のタブへ直接移動）。\n• :tabclose で現在のタブを閉じ、:tabonly で他のタブをまとめて閉じられます。\n• ウィンドウへのファイルドラッグ＆ドロップでも新規タブで開けます。",
    },
    OnePointTip {
        title: "Markdown リアルタイムプレビュー",
        category: "表示",
        shortcut: ":mdpreview / :mdp",
        body: "Markdown ファイルを編集中に :mdpreview（短縮 :mdp）を実行すると、見出し・テーブル・コードブロックを整形したプレビューを表示できます。\n\n• Mermaid コードブロックはオフラインのまま図として自動描画され、クリックで拡大・原寸表示できます。\n• m キーまたは上部ボタンで「プレビュー」と「生 Markdown」を即座に切り替えられます。",
    },
    OnePointTip {
        title: "LSP 連携による定義ジャンプとホバー表示",
        category: "開発支援",
        shortcut: ":lsp start / gd / K",
        body: ":lsp start で言語サーバー（rust-analyzer 等）を起動すると、IDE 並みの支援機能を利用できます。\n\n• gd: カーソル位置シンボルの定義元へジャンプ\n• K: 型情報やドキュメントをホバー表示\n• :lsp diag: エラー・警告の診断パネルを表示／非表示\n• 終了時は :lsp stop で停止できます。",
    },
    OnePointTip {
        title: "バイナリエディタ (Hex モード) 切替",
        category: "表示",
        shortcut: ":hex / :binary / :text",
        body: ":hex（または :binary）で 16 進ダンプ＋ASCII 並行表示のバイナリ編集モードへ切り替わります。\n\n• Tab で 16 進ペインと ASCII ペインを行き来し、直接バイト値を上書きできます。\n• u / Ctrl-r で Undo / Redo も利用でき、編集後は :text で通常モードへ戻れます。\n• 詳しくは :help tools をご覧ください。",
    },
    OnePointTip {
        title: "末尾の不要な空白を一括トリミング",
        category: "整形",
        shortcut: ":trim / :set trim",
        body: ":trim を実行すると、バッファ全体（または選択範囲）の行末に残った不要な半角スペース・タブ・全角スペースを一括除去できます。\n\n• :trim half: 半角スペースとタブのみ削除\n• :trim zenkaku: 全角スペースのみ削除\n• :set trim を有効にしておくと、:w 保存時に自動でトリミングされます。",
    },
    OnePointTip {
        title: "カラーテーマとカーソル形状のカスタマイズ",
        category: "外観",
        shortcut: "Ctrl-, / :colo / :set cursor_shape=...",
        body: "Ctrl-, で設定ダイアログを開くと、カラーテーマ（Tokyo Night / Zed One Dark 等）、フォントサイズ、カーソル形状をライブ変更できます。\n\n• コマンドから :colorscheme <テーマ名> でも即時切替可能です。\n• カーソル形状は :set cursor_shape=auto|block|beam|underline で調整できます。\n• 詳しくは :help theme / :help config をご覧ください。",
    },
    OnePointTip {
        title: "ヘルプ・チートシートをいつでも確認",
        category: "ヘルプ",
        shortcut: "F1 / :help [topic]",
        body: "操作に迷ったら F1 キーまたは :help を実行してください。目次テーブルの各リンクをクリックするだけで、機能別のヘルプページへ直接移動できます。\n\n• ツールバーの「目次」ボタンでいつでも index.md に戻れます。\n• :help keisen や :help tools のようにトピック名を直接指定することも可能です。",
    },
    OnePointTip {
        title: "サイドバー Grep 検索でプロジェクト内を非同期横断検索",
        category: "検索",
        shortcut: "Ctrl+Shift+F",
        body: "GUI 版では Ctrl+Shift+F でサイドバーの Grep 検索タブを開けます。\n\n• 対象フォルダは既定で現在のルートフォルダ、拡張子フィルタは既定で「md,txt」です。\n• バックグラウンドで非同期実行されるため UI が固まらず、「中止」ボタンでいつでも中断できます。\n• 結果をクリックすると対象ファイル・該当行へ直接ジャンプします。",
    },
    OnePointTip {
        title: "コマンド・検索履歴を上下キーで呼び出し",
        category: "操作",
        shortcut: ": / / / ? + ↑ / ↓",
        body: "Ex コマンド（:）や検索（/・?）の入力中に ↑ / ↓ キーを押すと、過去に実行したコマンドや検索語をさかのぼって呼び出せます。\n\n• 履歴は history.toml に自動保存され、アプリを再起動してもそのまま残ります。\n• 長い置換コマンド（:%s/...）やよく使う Grep・検索パターンを打ち直す手間を省けます。",
    },
    OnePointTip {
        title: "Zen モードと集中音響で執筆に没頭",
        category: "表示 / 集中",
        shortcut: "F11 / :help zen",
        body: "GUI 版で F11 を押すと、メニュー・タブ・サイドバーを隠した集中執筆モード（Zen モード）へ切り替わります。\n\n• 右上バーにポモドーロタイマー（25:00 作業 / 05:00 休憩）を搭載しています。\n• スピーカーアイコンから 5 種のカラーノイズ（既定音量 20%）をオフライン再生できます。\n• 各ノイズの特徴や選び方は :help zen をご覧ください。",
    },
    OnePointTip {
        title: "Git 変更ハンクをその場で比較・巻き戻し",
        category: "Git 連携",
        shortcut: "]c / [c / :gitdiff / :gitrevert",
        body: "Git リポジトリ内のファイルでは、行番号横のガターに変更箇所が色付きで表示されます。\n\n• ]c / [c: 次の／前の変更ハンクへジャンプ\n• :gitdiff: HEAD との差分をその場でプレビュー\n• :gitrevert: カーソル位置のハンクだけを HEAD の状態へ巻き戻し\n• :gitadd / :gitunstage でステージング操作も行えます。",
    },
    OnePointTip {
        title: "2 ファイル・タブを並べて文書比較 (Diff)",
        category: "ツール",
        shortcut: "ツール > 文書比較 (Diff)...",
        body: "GUI 版の「ツール > 文書比較 (Diff)...」から、2 つの文書を左右に並べて比較できます。\n\n• 現在開いているタブ同士の選択や、任意の外部ファイル読み込みに対応しています。\n• ワンクリックで左右入替ができ、文字コード自動判定（UTF-8 / Shift-JIS / EUC-JP）も効きます。",
    },
    OnePointTip {
        title: "圧縮ファイル (.zip) の中身をそのまま閲覧",
        category: "ファイル操作",
        shortcut: "Enter / ダブルクリック",
        body: ".zip ファイルをそのまま開くと、アーカイブ内のファイル一覧（種別・サイズ・更新日時・パス）が読み取り専用バッファとして表示されます。\n\n• 見たいエントリで Enter（GUI はダブルクリック）を押すと、中身を新しい読み取り専用タブとしてメモリ展開して閲覧できます。\n• Windows 製 ZIP の Shift-JIS 日本語ファイル名にも対応しています。",
    },
    OnePointTip {
        title: "最近使ったファイル & お気に入りに素早くアクセス",
        category: "ファイル操作",
        shortcut: "F7 / :recent / :fav",
        body: "F7 キー（または :recent / :mru）で最近使ったファイルとお気に入りの一覧モーダルを開けます。\n\n• 毎日触るメモや設定ファイルは、開いた状態で :fav を実行するとお気に入りに登録（もう一度で解除）できます。\n• 深いフォルダ構造を毎回たどらずに目的のファイルへすぐ戻れます。",
    },
    OnePointTip {
        title: "ファイル情報の確認と画面再描画",
        category: "ナビゲーション",
        shortcut: "Ctrl+G / Ctrl+L",
        body: "Normal モードで現在ファイルの情報を素早く確認したいときは Ctrl+G を押してください。\n\n• 現在のファイル名・総行数・バイトサイズ・カーソル位置（割合・行・列）がステータスラインに表示されます。\n• 画面表示をリフレッシュしたいときは Ctrl+L で再描画できます。",
    },
    OnePointTip {
        title: "サイドバー Git パネルで変更ファイルと簡易 Diff を確認",
        category: "Git 連携",
        shortcut: "サイドバー > Git タブ (GUI)",
        body: "GUI 版の左サイドバーにある「Git」タブは、安全に閲覧・移動できる閲覧専用（Read-only）パネルです（書き込み系の Git コマンドは実行しません）。\n\n• 変更・追加・未追跡・削除ファイルだけを一覧表示し、クリックすると下段に前後 3 行コンテキスト付きの赤／緑簡易 Diff が表示されます。\n• ファイルをダブルクリック、または Hunk ヘッダー（@@ line XX @@）をクリックするとエディタ該当行へジャンプできます。\n• エディタ左ガターの色バー（緑: 追加／青: 変更／赤: 削除）とも連動しています。",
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
