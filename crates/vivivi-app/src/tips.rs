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
        body: "GUI 版では Alt キー単押しでメニューバーにフォーカスが移動します。矢印キー（または h/j/k/l）と Enter でマウスを使わずに全メニューを操作できます。",
    },
    OnePointTip {
        title: "ローマ字のまま日本語を検索 (Migemo)",
        category: "検索",
        shortcut: "/ (Migemo ON)",
        body: "Migemo が有効な状態なら、日本語入力を ON にせず「nihongo」のようにローマ字で入力するだけで、対応する漢字・ひらがな・カタカナをインクリメンタル検索できます。",
    },
    OnePointTip {
        title: "Unicode 罫線の自動結合描画",
        category: "編集モード",
        shortcut: "F5",
        body: "F5 キーで罫線モードに切り替えると、矢印キーや hjkl の移動に合わせて上下左右の罫線が自動で綺麗に結合されます。設計メモやテキスト図の作成に便利です。",
    },
    OnePointTip {
        title: "インライン CSV / TSV 自動整列",
        category: "編集モード",
        shortcut: ":csv",
        body: "CSV や TSV ファイルを開いて :csv を実行すると、各列の幅を自動計算してテーブル状に美しく整列表示したまま編集できます。",
    },
    OnePointTip {
        title: "ダイナミックマクロで繰り返しを自動再現",
        category: "マクロ",
        shortcut: "Alt-M",
        body: "同じような編集を2回ほど繰り返したあとで Alt-M を押すと、直前の操作パターンを自動推測して続きを実行してくれます。事前の記録開始は不要です。",
    },
    OnePointTip {
        title: "クリップボード履歴から過去のコピーを再利用",
        category: "クリップボード",
        shortcut: "F6",
        body: "F6 キーでクリップボード履歴ポップアップを開けます。過去にヤンク・コピーしたテキストを一覧から選んで即座に貼り付けられます。",
    },
    OnePointTip {
        title: "矩形（ブロック）選択で縦一括編集",
        category: "選択 / 編集",
        shortcut: "Ctrl-V",
        body: "Normal モードで Ctrl-V を押すと矩形ビジュアルモードに入ります。複数行の同じ列をまとめて選択し、I（先頭挿入）や d（削除）で一括編集できます。",
    },
    OnePointTip {
        title: "アウトラインツリーで見出し・関数へ瞬時に移動",
        category: "ナビゲーション",
        shortcut: "F8",
        body: "F8 キーでアウトラインサイドバーを開くと、Markdown の見出しやソースコードの関数・構造体一覧が表示され、クリックや Enter で該当行へジャンプできます。",
    },
    OnePointTip {
        title: "インライン数式計算 (:calc)",
        category: "ツール",
        shortcut: ":calc <式>",
        body: ":calc (1200 + 350) * 1.1 のように入力すると、エディタ内で即座に計算結果を確認できます。ちょっとした見積もりや数値計算に便利です。",
    },
    OnePointTip {
        title: "テキストのケース・全角半角変換",
        category: "変換",
        shortcut: ":conv / gU / gu",
        body: "選択範囲や行に対して、大文字・小文字変換、全角⇔半角変換、ひらがな⇔カタカナ変換などのテキスト変換を素早く適用できます。",
    },
    OnePointTip {
        title: "外部コマンドの実行とパイプ連携",
        category: "外部連携",
        shortcut: ":cmd / :! / :r!",
        body: ":cmd で外部コマンド実行ダイアログを開けます。選択中のテキストを外部ツールの標準入力へ渡し、その出力結果をバッファへ直接取り込むことも可能です。",
    },
    OnePointTip {
        title: "2ペインファイラーで素早くファイル探索",
        category: "ファイル操作",
        shortcut: ":filer",
        body: ":filer コマンドでキーボード操作に特化した 2 ペインファイラーを起動できます。ディレクトリ間の移動やファイルのオープンを高速に行えます。",
    },
    OnePointTip {
        title: "画面分割で複数箇所を同時に見比べる",
        category: "ウィンドウ",
        shortcut: ":sp / :vsp / Ctrl-W",
        body: ":sp で上下分割、:vsp で左右分割ができます。長いファイルの先頭と末尾を見比べたり、別ファイルを並べて参照したりする際に便利です。",
    },
    OnePointTip {
        title: "マルチタブで複数ファイルを整理",
        category: "タブ",
        shortcut: ":tabnew / gt / gT",
        body: ":tabnew で新しいタブを開き、gt / gT（または上部タブバーのクリック）でタブ間を切り替えられます。ドラッグ＆ドロップでも新規タブで開けます。",
    },
    OnePointTip {
        title: "Markdown リアルタイムプレビュー",
        category: "表示",
        shortcut: ":mdpreview",
        body: "Markdown ファイルを編集中に :mdpreview を実行すると、見出し・テーブル・コードブロックを整形したプレビューモーダルを表示できます。",
    },
    OnePointTip {
        title: "LSP 連携による定義ジャンプとホバー表示",
        category: "開発支援",
        shortcut: ":lsp start / gd / K",
        body: ":lsp start で言語サーバーを起動すると、gd で定義元へジャンプ、K で型情報やドキュメントのホバー表示、診断パネルの表示が利用できます。",
    },
    OnePointTip {
        title: "バイナリエディタ (Hex モード) 切替",
        category: "表示",
        shortcut: ":hex",
        body: ":hex コマンドで通常のテキスト表示と 16 進数ダンプ表示（Hex エディタ）を切り替えられます。バイナリデータの確認や文字コード調査に役立ちます。",
    },
    OnePointTip {
        title: "末尾の不要な空白を一括トリミング",
        category: "整形",
        shortcut: ":trim",
        body: ":trim コマンドを実行すると、バッファ全体の行末に残った不要な半角スペース・タブ・全角空白を一括で綺麗に除去できます。",
    },
    OnePointTip {
        title: "カラーテーマとカーソル形状のカスタマイズ",
        category: "外観",
        shortcut: "Ctrl-, / :set cursor_shape=...",
        body: "Ctrl-, で設定ダイアログを開くと、Tokyo Night などのカラーテーマ、フォントサイズ、カーソル形状（Block / Beam / Underline）をリアルタイムに変更できます。",
    },
    OnePointTip {
        title: "ヘルプ・チートシートをいつでも確認",
        category: "ヘルプ",
        shortcut: "F1 / :help",
        body: "操作に迷ったら F1 キーまたは :help を入力してください。機能別のトピックヘルプや Vi キーバインド一覧をエディタ内ですぐに参照できます。",
    },
    OnePointTip {
        title: "サイドバー Grep 検索でプロジェクト内を非同期横断検索",
        category: "検索",
        shortcut: "Ctrl+Shift+F",
        body: "GUI 版では Ctrl+Shift+F でサイドバー検索タブを開けます。バックグラウンド非同期実行と「中止」ボタンに対応しており、結果クリックで対象ファイル・該当行へ直接ジャンプできます（拡張子フィルタ既定: md,txt）。",
    },
    OnePointTip {
        title: "コマンド・検索履歴を上下キーで呼び出し",
        category: "操作",
        shortcut: ": / / + ↑ / ↓",
        body: "Ex コマンド（:）や検索（/・?）の入力中に上下キーを押すと、過去に実行したコマンドや検索語を呼び出せます。履歴は history.toml に自動保存され、再起動後もそのまま再利用できます。",
    },
    OnePointTip {
        title: "Zen モードと集中音響で執筆に没頭",
        category: "表示 / 集中",
        shortcut: "F11",
        body: "GUI 版で F11 を押すと UI を隠した Zen モードへ切り替わります。右上のフローティングバーからポモドーロタイマー（25:00/05:00）や 5 種のカラーノイズ（既定音量 20%）を利用できます。",
    },
    OnePointTip {
        title: "Git 変更ハンクをその場で比較・巻き戻し",
        category: "Git 連携",
        shortcut: "]c / [c / :gitdiff / :gitrevert",
        body: "]c / [c で前後の Git 変更ハンクへ移動し、:gitdiff で HEAD との差分をプレビュー、:gitrevert でカーソル位置の変更だけを素早く元に戻せます。",
    },
    OnePointTip {
        title: "2 ファイル・タブを並べて文書比較 (Diff)",
        category: "ツール",
        shortcut: "ツール > 文書比較 (Diff)...",
        body: "GUI 版の文書比較ビューアでは、開いているタブ同士や任意の 2 ファイルを左右に並べて差分確認できます。左右入替や文字コード自動判定にも対応しています。",
    },
    OnePointTip {
        title: "圧縮ファイル (.zip) の中身をそのまま閲覧",
        category: "ファイル操作",
        shortcut: "Enter / ダブルクリック",
        body: ".zip ファイルを開くと一覧バッファとして表示されます。エントリを選んで Enter（GUI はダブルクリック）すると、中身を新しい読み取り専用タブとしてメモリ展開して閲覧できます。",
    },
    OnePointTip {
        title: "最近使ったファイル & お気に入りに素早くアクセス",
        category: "ファイル操作",
        shortcut: "F7 / :recent / :fav",
        body: "F7 キー（または :recent）で最近使ったファイルとお気に入りの一覧を開けます。よく編集するファイルは :fav でお気に入り登録しておくと便利です。",
    },
    OnePointTip {
        title: "ファイル情報の確認と画面再描画",
        category: "ナビゲーション",
        shortcut: "Ctrl+G / Ctrl+L",
        body: "Normal モードで Ctrl+G を押すと現在のファイル名・総行数・バイトサイズ・現在位置をステータスラインに表示します。表示を整理したい時は Ctrl+L で画面を再描画できます。",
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
