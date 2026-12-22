# vivivi ヘルプシステム (Help System)

`vivivi`（ヴィヴィヴィ）は、伝説的な国産高機能テキストエディタ **ViVi**（ViVi 3 / ViVi 4 / OpenViVi）の強力な編集支援機能と、モダンな **Vim / Neovim** の軽快な操作性を Rust で融合・現代に再構築した次世代テキストエディタです。

---

## 📖 目次 (Table of Contents)

| トピック                                 | コマンド / ショートカット      | 概要                                                             |
| :--------------------------------------- | :----------------------------- | :--------------------------------------------------------------- |
| [基本操作](basic.md)                     | `h`, `j`, `k`, `l`, `i`, `Esc` | ノーマル・挿入・ビジュアル各モードの基本操作、長行水平スクロール |
| [罫線モード & 罫線保護編集](keisen.md)   | `F5` / `:keisen`               | Ctrl+矢印での罫線描画・結合、枠を崩さない罫線保護文字入力・削除  |
| [BOX選択 & 数値集計](calc.md)            | `Ctrl-v` → `:calc`, `:sum`     | 矩形選択範囲の数値自動集計（合計・平均・最大・最小・標準偏差）   |
| [動的補完 (dabbrev)](dabbrev.md)         | `Ctrl-l`, `Ctrl-m` (挿入中)    | バッファ内の単語を前方・後方から巡回探索・動的補完               |
| [クリップボード履歴](cbhist.md)          | `F6` / `:cbhist`               | ヤンク・コピー履歴のモーダル一覧表示と選択ペースト               |
| [ローマ字日本語検索 (Migemo)](migemo.md) | `g/` / `:migemo`               | 独自MIT辞書内蔵（外部SKK対応）、IMEオフのままローマ字日本語検索  |
| [インラインCSV/TSVモード](csv.md)        | `:csv`, `:tsv`, `:normal`      | カラム幅の自動整列表示と透過的クォート編集                       |
| [アウトライン解析](outline.md)           | `F2` / `F8` / `:outline`       | Markdown見出し・ソースコード構造のサイドペインツリー表示         |
| [画面分割 (Split)](split.md)             | `:split`, `:vsplit`, `Ctrl-w`  | Vim互換ネスト分割ツリー、独立スクロール、幾何学的フォーカス移動  |
| [マルチタブ管理](tab.md)                 | `gt`, `gT`, `:tabnew` 等       | タブバーによる複数ファイル切替、タブ毎の画面分割維持             |
| [文字種一括変換](conv.md)                | `:zenkaku`, `:hankaku` 等      | 全角⇄半角、かな⇄カナ、大文字⇄小文字の一括変換                    |
| [式置換](expr_subst.md)                  | `:s/.../.../e`                 | 置換文字列を動的数式・連番・行番号として評価置換                 |
| [ViVi独自vi拡張](vivi_cmd.md)            | `f`, `*`, `#+`, `Ctrl-]`       | 全角自動マッチ、単語前後検索、数値増減、直前編集復帰、マーク     |
| [設定 & カスタマイズ](config.md)         | `:config`, `:set` 等           | config.toml によるキーマップ、表示設定・テーマの永続管理         |
| [カラーテーマ](theme.md)                 | `:colorscheme`, `:colo` 等     | 内蔵5大テーマ、TOMLによる外部テーマ定義、動的配色切替            |
| [クラッシュリカバリ](recovery.md)        | `:recover`, `:swap`            | .swp バックグラウンド自動保存とクラッシュ未保存データ復旧        |
| [クリップボード連携](clipboard.md)       | `"+y`, `"*p`, `:set cb`        | OSクリップボードとViレジスタの透過的双方向同期                   |
| [ツール機能 & 管理](tools.md)            | `:grep`, `:lsp`, `:hex` 等     | Grep、タグ、差分、バイナリ編集、LSP、Tree-sitter、自己更新       |
| [構文強調 & AST](syntax.md)              | `:help syntax`, `:ast`         | 全18言語の構文色分けとTree-sitter ASTハイライト・スマート選択    |
| [視覚・編集支援](visual.md)              | `F7` / `:recent`, 矩形編集     | 矩形選択一括編集、変更行ガター強調、最近使ったファイル           |
| [Zen モード & 集中音響](zen.md)          | `F11` (GUI版専用)              | 集中執筆レイアウト、ポモドーロタイマー、カラーノイズ5種          |

---

## ⚡ クイックリファレンス (Quick Reference)

### ファンクションキー
- **`F1`**: ヘルプを開く（本ファイル）
- **`F2` / `F8`**: アウトラインツリーの表示／非表示トグル（開いた状態で `Tab` / `Esc` でエディタ復帰）
- **`F5`**: 罫線モード（描画・保護編集）のトグル
- **`F6`**: クリップボード履歴ウィンドウの表示／非表示トグル
- **`F7`**: 最近使ったファイル & お気に入りモーダルの表示トグル
- **`F11`**: Zen モード（集中執筆モード・ポモドーロ・集中音響）のトグル（GUI 版専用）

### 主なキー操作 & Windowsライク操作
- **`Ctrl+Shift+F`**: サイドバー Grep 検索タブを開く（GUI 版、非同期実行・中止・結果ジャンプ対応）
- **`Ctrl+e`**: 非同期ファイルエクスプローラー（`Files` サイドバー）の表示／非表示トグル
- **`Ctrl+,`**: 設定ダイアログ（Preferences Dialog）をポップアップ起動
- **`Ctrl+G`**: 現在のファイル名・総行数・バイトサイズ・現在位置をステータスラインに表示
- **`Ctrl+L`**: 画面の再描画を実行
- **`:` / `/` / `?` + `↑` / `↓`**: 過去の Ex コマンド・検索キーワード履歴を呼び出し（`history.toml` 永続化）
- **`Shift + 矢印`**: モードを問わず現在のカーソルからビジュアル選択を開始・拡張
- **`Ctrl+C` / `Ctrl+X` / `Ctrl+V`**: 選択範囲のコピー / 切り取り / クリップボード貼り付け
- **`Ctrl+A`**: バッファ全体の全選択（行ビジュアルモードへ移行）
- **`Ctrl+Z` / `Ctrl+Y`**: アンドゥ（取り消し） / リドゥ（やり直し）
- **`Ctrl+S`**: 即時上書き保存（`:w` と同様）
- **`Ctrl+Shift+S`**: 名前を付けて保存ダイアログを開く
- **`gt` / `gT`**: 次のタブ / 前のタブへ切り替え（`[count]gt` で指定タブへ直接ジャンプ）
- **`Ctrl-v` + `I` / `A` / `c` / `r`**: 矩形選択範囲の左端一括挿入 / 右端一括追加 / 一括置換 / 一括塗りつぶし
- **`"+y` / `"+p`**: OSクリップボードへのコピー / OSクリップボードからの貼り付け
- **`Ctrl-]` / `Ctrl-t`**: タグジャンプ（定義元ジャンプ） / タグスタックからの復帰
- **`gd` / `K`**: LSP 定義ジャンプ / LSP カーソル位置ホバー情報表示
- **`Alt+Up` / `Alt+Down`**: Tree-sitter 構文木に基づくスマート選択の段階的拡大 / 縮小
- **`zc` / `zo` / `za` / `zR`**: コード折り畳みの閉じる / 開く / トグル / 全展開
- **`]c` / `[c`**: 次の Git 変更ハンク / 前の Git 変更ハンクへジャンプ（Zed 風 Git 統合）

### exコマンド一覧

#### 1. ヘルプ・ファイル操作・終了
- `:help [topic]` / `:h [topic]`: ヘルプを開く（トピック名指定可）
- `:tips` / `:onepoint`: ワンポイントチップスを表示
- `:w [file]`: バッファを保存（別名保存可）
- `:q` / `:q!`: カレントウィンドウ・タブを閉じる / 未保存変更を破棄して強制終了
- `:qa` / `:qa!`: 全タブを閉じてアプリ終了 / 未保存変更を破棄して全強制終了
- `:wq` / `:x`: 保存して終了
- `:e ++enc=<enc> [file]`: 指定文字コード（`utf-8`, `sjis`, `euc-jp`）でファイルを開く／再読込
- `:recent` / `:mru`: 最近使ったファイル＆お気に入り一覧を開く
- `:fav` / `:favorite`: 現在のファイルをお気に入り登録／解除
- `:recover`: スワップファイル（`.swp`）から直前の未保存バッファを復元
- `:swap`: スワップファイルのメタ情報を表示

#### 2. 移動・ジャンプ・検索・置換
- `:<行番号>`: 指定行へジャンプ（例: `:42`, `:1`）
- `:%s/before/after/[flags]`: バッファ全体の文字列置換（`g`:全置換, `i`:大文字小文字無視, `e`:式置換）
- `:s/before/after/[flags]`: カレント行の文字列置換
- `:migemo <query>`: ローマ字日本語（Migemo）検索を実行
- `:grep <pattern> [path]`: プロジェクト内高速正規表現検索（プレビューモーダル展開／GUI は `Ctrl+Shift+F` で非同期サイドバー検索）
- `:cnext` / `:cn`: Grep結果の次の該当箇所へ順送りジャンプ
- `:cprev` / `:cp`: Grep結果の前の該当箇所へ逆送りジャンプ
- `:tag <name>`: 指定シンボルへのタグジャンプ
- `:tags`: タグジャンプ履歴スタック一覧の表示
- `:maketags` / `:tags gen`: プロジェクト内シンボル走査による `tags` ファイル一括生成
- `:marks`: 登録されているマーク（`ma`〜`mz`）一覧をステータスバーに表示

#### 3. 画面分割・タブ・ファイラー
- `:split` / `:vsplit`: 水平分割 / 垂直分割（Vim互換ネスト二分木）
- `:close` / `:only`: カレントウィンドウを閉じる / 単一ウィンドウ化
- `:tabnew [file]`: 新規タブを作成（ファイル名指定可）
- `:tabclose` / `:tabc`: カレントタブを閉じる
- `:tabonly`: カレントタブ以外の全タブを閉じる
- `:filer [path]` / `:explore`: 2ペイン インラインファイラーの起動

#### 4. 外部連携・プロセス実行・差分・出力・履歴
- `:! <cmd>`: 外部シェルコマンドを実行（選択テキストがある場合は標準入力パイプ）
- `:!` (ビジュアル中): 選択テキスト自体をシェルコマンドとして実行し出力を表示
- `:w !<cmd>`: 現在のバッファ（または選択範囲）を外部コマンドへ流し込み
- `:diff [file]`: 保存前ファイルまたは指定外部ファイルとの unified diff プレビュー（GUI は「ツール > 文書比較 (Diff)...」で左右並列比較可）
- `:difflog`: 世代バックアップ履歴一覧のプレビュー表示
- `:gitdiff`: カーソル位置の Git 変更ハンク（`HEAD` 差分）をインライン展開・プレビュー
- `:gitrevert`: カーソル位置の Git 変更ハンクを `HEAD` の状態へ巻き戻し
- `:gitadd` / `:gitunstage`: 現在のファイルを Git ステージング / アンステージ
- `:gitstatus`: 現在の Git リポジトリ変更ファイル一覧をプレビュー表示
- `:preview [幅]` / `:print [幅]`: A4ページ分割印刷プレビュー画面の表示（40〜240桁、`p` でPDF保存、`-`/`+` で幅変更、GUI は用紙サイズ・縦横・余白変更を即時反映）
- `:mdpreview` / `:mdp`: 編集中の Markdown バッファをリアルタイムプレビュー表示（Mermaid 図レンダリング対応）
- `:pdf [path]`: 現在のバッファ内容を直接 A4 PDF 形式でファイル出力（Markdown 内 Mermaid 図の SVG 埋め込み対応）
- `:undofile`: 編集中のファイルの永続 undofile（`.<file>.undofile`）を手動保存
- `:cbhist` / `:history`: クリップボード履歴ウィンドウを表示
- `:todo` / `:undone`: バッファ内 ToDo/FIXME を抽出して一覧プレビュー

#### 5. 表示切替・設定画面・外観操作
- `:preferences` / `:pref` / `:settings` / `:dialog`: 設定ダイアログを起動
- `:mkvivivirc [path]` / `:wconfig`: 現在のインメモリ設定を設定ファイルへ永続保存
- `:source [path]` / `:so`: 設定ファイル再読込またはExスクリプト順次実行
- `:colorscheme <name>` / `:colo <name>`: カラーテーマの切り替え（`:colo?` で現在テーマ表示）
- `:set all`: 現在有効なすべてのエディタオプション一覧を表示
- `:set number` / `:set nonumber`: 行番号表示切替（`:set nu` / `:set nonu`）
- `:set relativenumber`: 相対行番号表示切替（`:set rnu`）
- `:set wrap` / `:set nowrap`: テキスト折り返し表示切替
- `:set list` / `:set nolist`: 不可視文字（全角スペース□/タブ/改行$）表示切替
- `:set minimap` / `:set nominimap`: ミニマップ表示切替（GUI）
- `:set particles` / `:set noparticles`: 文字削除落下アニメーション切替（GUI）
- `:set cursor_shape=<mode>`: GUI カーソル形状指定（`auto` / `block` / `beam` / `underline`、`:set cursor_shape?` で確認）
- `:set cursor_radius=<px>`: GUI カーソル角丸半径指定（`0.0` で完全直角、`:set cursor_radius?` で確認）
- `:version` / `:ver`: クレートバージョン、エディタ構成、ランタイム情報を一覧表示
- `:set bg=dark` / `:set bg=light`: 背景明暗切替
- `:set gutter` / `:set nogutter`: 変更行ガター強調（黄:未保存, 緑:保存済）切替
- `:set fenc=<enc>`: 保存文字コード（`utf-8`, `sjis`, `euc-jp`）を指定
- `:set ff=unix / dos`: 改行コード（LF / CRLF）を指定
- `:set clipboard=unnamedplus`: OS共有クリップボード連携を有効化
- `:config`: `config.toml` 設定ファイルを即時再読込

#### 6. テキスト整形・モード・拡張機能
- `:fold` / `:foldindent`: インデント階層からコード折り畳みブロックを自動検出
- `:align <target>`: 指定文字・罫線枠内テキストのアライン整列
- `:renumber [start] [step]`: 行頭・選択範囲のリナンバ連番付与
- `:insbeg` / `:insend` / `:begend`: 行頭・行末の一括挿入
- `:zenkaku` / `:hankaku`: 全角半角一括変換
- `:csv` / `:tsv`: インラインCSV / TSV整列モード
- `:keisen`: 罫線モードのトグル
- `:calc` / `:sum` / `:total`: BOX選択範囲の数値を集計
- `:abbrev [key val]`: 静的略語展開（挿入モードで `Ctrl-;` 展開）
- `:zen [expr]`: Zen-Coding（HTML展開）
- `:trim [half|zenkaku]`: 行末空白文字の一括トリミング（`:set trim` で保存時自動実行）
- `:hex` / `:binary` / `:text`: バイナリモード（16進ダンプ＋ASCII直接編集）の起動とテキスト復帰
- `:lsp [start|stop|hover|def|diag]`: LSP 言語サーバーの起動・停止・ホバー・定義ジャンプ・診断パネル表示
- `:smartselect [expand|shrink]`: Tree-sitter 構文木ノードに沿ったスマート選択の拡大・縮小
- `:ast`: Tree-sitter 抽象構文木（S式表現）のプレビュー表示
- `:visualize` / `:graph`: プロジェクト依存関係・鮮度の 2D 力学グラフ可視化（GUI）
- `:checkupdate` / `:update` / `:restart`: 最新版の照会・ダウンロード・インプレース自己更新（`moult-update`）
- `:updatecancel` / `:updateskip [ver]` / `:updateweb`: アップデートダウンロードの中止 / 指定バージョンの通知スキップ / リリースページをブラウザで開く
