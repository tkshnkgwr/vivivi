# vivivi: システムアーキテクチャ設計書 (ARCHITECTURE)

## 1. プロジェクト目的
本プロジェクトは、C++ / Qtベースで開発されていた高機能テキストエディタ「OpenViVi」の仕様をベースに、モダンかつ安全・高速なプログラミング言語である **Rust** で再構築するプロジェクトです。
また、有償版（ViVi 3 / ViVi 4）に実装されていた独自仕様（インラインCSV/TSVモード、罫線モード、バイナリモード、プロジェクト可視化グラフ等）およびモダン拡張（LSP クライアント、Tree-sitter 構文木ハイライト、インプレース自己更新）を統合しています。

---

## 2. 参考元リソースの参照方針
- **OpenViVi ソースコード**: `%USERPROFILE%\Documents\参考元アプリ\openViVi`
  - テキストバッファ (`vivi/buffer/`)
  - Viエンジン・コマンド体系 (`vivi/vivi64/ViEngine.*`, `vivi/vivi64/TestViCommands.*`)
  - 罫線モード基礎実装 (`vivi/vivi64/keisen.cpp`)
- **有償版 ViVi 3 / ViVi 4**:
  - ViVi 3: `%USERPROFILE%\Documents\個人ツール\vivi3`
  - ViVi 4: `%USERPROFILE%\Documents\個人ツール\vivi4`
  - ヘルプファイル (`vivihelp.CHM`): `docs/references/vivi4_help/` 配下にデコンパイル・UTF-8化して配置。

---

## 3. クレート構成（Cargo Workspace）
エディタのコアロジックをヘッドレス共通基盤として抽象化し、ターミナル TUI（`vivivi-app`）とデスクトップ GUI（`vivivi-gui`）の双方が同一セッション層を共有する 6 クレート構成を採用しています。

```mermaid
graph TD
    Gui["vivivi-gui (デスクトップGUI: egui / eframe)"]
    App["vivivi-app (ヘッドレス共通コア & TUI エントリポイント)"]
    Core["vivivi-core (GapBuffer・UndoMgr・カーソル・エンコーディング)"]
    Vi["vivivi-vi (Vi状態機械・コマンドパーサー・レジスタ・ex)"]
    Modes["vivivi-modes (CSV・罫線・アウトライン・Hex・LSP・Tree-sitter)"]
    Moult["moult-update (脱皮型インプレース自己更新エンジン)"]

    Gui --> App
    Gui --> Vi
    Gui --> Modes
    Gui --> Core
    Gui --> Moult
    App --> Vi
    App --> Modes
    App --> Core
    App --> Moult
    Vi --> Core
    Vi --> Modes
    Modes --> Core
```

| クレート名     | 役割・責務                                                                                                                   | 依存クレート                  |
| :------------- | :--------------------------------------------------------------------------------------------------------------------------- | :---------------------------- |
| `vivivi-core`  | ギャップバッファ (`GapBuffer`)、行管理、カーソル、UndoMgr、永続Undo (`undofile`)、文字コード・改行早期判別、対応括弧探索     | なし                          |
| `vivivi-vi`    | Vi状態機械、コマンドパーサー、レジスタ、モーション、矩形編集、独自vi拡張、Foldingキーバインド、exコマンド統合                | `vivivi-core`, `vivivi-modes` |
| `vivivi-modes` | 編集支援＆ツール機能（罫線、CSV、式置換、文字変換、DIFF、Git、Template、ToDo、Folding、Grep、Filer、PDF、Hex、LSP、AST）     | `vivivi-core`                 |
| `moult-update` | GitHub Releases 非同期照会、SHA-256 検証、Windows インプレース・スワップ自己更新、GUI/TUI ペアバイナリ一括同期               | なし (独立汎用クレート)       |
| `vivivi-app`   | ヘッドレス共通セッション基盤 (`App`, `Tab`, `WindowTreeNode`)、Ratatui TUI フロントエンド、設定・テーマ管理                  | Core / Vi / Modes / Moult     |
| `vivivi-gui`   | ネイティブ・デスクトップ GUI (`egui` / `eframe`)、日本語 IME インライン統合、ミニマップ、落下アニメーション、2D力学グラフ    | 全クレート                    |

---

## 4. クレート詳細とモジュール階層

### 4.1 `vivivi-core`
テキストバッファの基盤データ構造とファイルI/O、エンコーディング処理を担当します。
- `gap_buffer.rs`: $O(1)$ 局所編集を実現するギャップバッファ。
- `undo/`: トランザクション対応Undoマネージャおよび永続Undo（`.undofile`）シリアライザ。
- `buffer/`: `GapBuffer` / `PieceTreeBuffer` と `UndoMgr` を統合した `TextBuffer`（`mod.rs`, `edit.rs`, `lines.rs`）。永続Undo自動保存・復元フック。
- `piece_tree.rs`: 巨大ファイル Lv.3 完全編集向けの `PieceTreeBuffer`（`memmap2` 併用）。
- `encoding.rs`: BOM判定、UTF-8 / Shift_JIS / CP932 / EUC-JP / UTF-16LE/BE 相互変換、早期自動判別。
- `cursor.rs`: バッファ内座標（行・列・オフセット）追跡。
- `paren.rs`: `()`, `{}`, `[]`, `<>` の文字列・コメントスキップ対応括弧探索。
- `swap.rs`: クラッシュリカバリ用スワップファイル（`.swp`）生成・復元。
- `line_mgr.rs`: 行管理メタデータ（ブックマーク・折りたたみ・行長管理）。
- `mmap_buffer.rs`: `memmap2` による超大容量ファイル（100MB〜1GB超）向け読み取り専用メモリマップドバッファ。
- `search.rs`: テキスト検索オプション（大小文字無視・正規表現・単語単位）およびマッチ結果モデル。

### 4.2 `vivivi-vi`
Vi/VimおよびViVi互換のモード状態遷移とコマンドパース、exコマンドディスパッチを担当します。
- `mode.rs`: Normal, Insert, Replace, Visual, VisualLine, VisualBlock, CommandLine モード定義。
- `command.rs` / `parser/`: カウント・レジスタ・2打鍵・Foldアクション（`zc`, `zo`, `za`, `zM`, `zR`, `z<lvl>`）・Git Hunk ナビゲーション（`]c`, `[c`）を含む状態機械パーサー。
- `register.rs`: 無名、名前付き、クリップボード、矩形（`BlockWise`）レジスタおよび履歴管理。
- `engine/`: サブモジュール分割された実行コア（`mod.rs`, `motion.rs`, `operate.rs`, `visual.rs`, `text_object.rs`, `ex.rs`, `exec.rs`, `exec_edit.rs`, `helpers.rs`）。

### 4.3 `vivivi-modes`
ViVi特有のキラー編集支援機能およびモダンツール機能エンジン群を提供します。
- `hex.rs`: 16進ダンプ＋ASCII並行表示によるバイナリ直接編集エンジン（`HexDocument`, `HexCursor`, ニブル編集, Undo/Redo, バイト検索）。
- `lsp/`: LSP v3.17 クライアント基盤（`protocol.rs` JSON-RPC 2.0 / Content-Length, `client.rs` バックグラウンド stdio 通信, `manager.rs` 診断・ホバー・定義・補完管理）。
- `treesitter/`: `tree-sitter` 抽象構文木（AST）解析（18言語対応: Rust / C・C++ / Python / JS・TS / JSON / Markdown / SQL / PL・SQL / Java / HTML / Bash / Go / Ruby / TOML / PowerShell / YAML / XML / Batch）、行トークン抽出、スマート選択拡大/縮小（`AstSelectionRange`）、自動差分インクリメンタルパース（`parse_incremental`）。
- `trim.rs`: 半角・タブ・全角スペース対応のゼロコピー行末空白トリミング。
- `diff.rs` / `difflog.rs`: LCSアルゴリズムに基づくUnified Diff生成と `.difflog` 世代バックアップ。
- `git.rs`: `git` CLI ベースの非同期リポジトリスナップショット・`HEAD` 基準行差分・Hunk ナビゲーション・Revert/Stage エンジン。
- `archive.rs`: `.zip` アーカイブ一覧表示・読み取り専用タブ閲覧（Shift-JIS デコード・セキュリティガード対応）。
- `template.rs` / `todo.rs` / `folding.rs` / `grep.rs` / `filer.rs` / `project.rs` / `print.rs`。
- `migemo.rs` / `keisen/` / `outline.rs` / `csv.rs` / `expr_subst.rs` / `conv.rs` / `align.rs` / `renumber.rs` / `dabbrev.rs` / `abbrev.rs` / `dynamic_macro.rs` / `lex_edit.rs` / `zen_coding.rs` / `calc.rs` / `syntax/`。

### 4.4 `moult-update`
アプリケーション非依存の汎用自己更新ライブラリです。
- `check.rs`: GitHub Releases API 照会（OS ネイティブ証明書検証 `platform-verifier` ＆ Windows システムプロキシ自動検出対応）、TTL・ETag（`If-None-Match` / `304`）キャッシュ、リトライ、プレリリース／スキップ判定、`semver` 比較。
- `download.rs`: ストリーミングダウンロード（キャンセル対応）、SHA-256 必須チェックサム照合、Zip Slip 防御付き展開。
- `swap.rs` / `cleanup.rs`: 書き込み権限プローブ、Windows 実行中ロックを回避する `.old` リネーム＆スワップ、引数・タブ引き継ぎ再起動、起動時リトライ付き `.old`＆ステージング自動クリーンアップ。
- `log.rs`: 外部依存ゼロの軽量ローテーションロガー（256 KiB 超過で 1 世代 `.old` へローテート、`%USERPROFILE%\.vivivi\logs\update.log` へ出力）。

### 4.5 `vivivi-app`
ヘッドレス共通セッション層および Ratatui/Crossterm 端末フロントエンドを担当します。
- `config/` (`mod.rs`, `types.rs`, `template.rs`) / `theme.rs` / `panic_log.rs`: 6大カテゴリ TOML 設定管理、7大ビルトインテーマ、パニックログ＆`vivicrsh.out` 未保存バッファ集約ダンプ。
- `tui/app/`: アプリケーション状態・大容量軽量モード (`mod.rs`)、マルチタブ管理 (`tabs.rs`)、画面分割 (`windows.rs`)、ファイル I/O (`files.rs`)、外部変更検知 (`file_watch.rs`)、安全ガード (`runtime_guards.rs`)、外部プロセス連携 (`process.rs`)、LSP/Tree-sitter 統合 (`lsp_treesitter.rs`)、Zed 風 Git 統合 (`git.rs`)、編集・ダイアログ支援 (`editing_ops.rs`, `dialogs_and_config.rs`, `update.rs`, `tools/`)。
- `tui/event/`: キーイベントディスパッチ (`mod.rs`, `modes.rs`)、モーダル制御 (`modals.rs`)、Hex 入力 (`hex.rs`)、Windows ショートカット共存 (`windows_keys.rs`)、Ex コマンド実行 (`ex/mod.rs`, `ex/settings/`, `ex/substitute.rs`, `ex/text.rs`, `ex/tools/` [`mod.rs`, `diff_and_grep.rs`, `lsp_and_ast.rs`, `views_and_meta.rs`])。
- `tui/ui/`: TUI ウィジェット描画（`editor.rs`, `help.rs`, `markdown.rs`, `hex_view.rs`, `lsp_view.rs`, `outline.rs`, `status.rs`, `settings.rs`, `cmd_exec.rs` 等）。

### 4.6 `vivivi-gui`
`egui` / `eframe` によるネイティブ・デスクトップ GUI フロントエンドを担当します。
- `app/`: メインループ (`mod.rs`)、キャンバス描画 (`canvas/`: `mod.rs`, `editor_pane.rs`, `editor_pane_line.rs`, `editor_pane_pointer.rs`, `csv_grid.rs`, `cursor.rs`, `helpers.rs`, `hex.rs`, `image_view.rs`, `minimap.rs`, `scrollbar.rs` [3レーン Overview Ruler 縦スクロールバー])、入力・IME 保護・パーティクル発火 (`input/`: `mod.rs`, `event_handlers.rs`, `keymap.rs`)、UI ペイン (`panels/`: `mod.rs`, `icon_renderer.rs` [9種ベクターアイコン], `ui_icons.rs`, `top_bar.rs`, `menu_dropdown.rs`, `sidebar.rs`, `sidebar_search.rs`, `sidebar_outline.rs`, `sidebar_git.rs` [閲覧専用 Git パネル], `bottom_bar.rs`, `zen.rs`)、モーダル (`modals/`: `mod.rs`, `diff_viewer.rs`, `git_hunk.rs`, `help_preview.rs`, `markdown_preview.rs`, `history_filer.rs`, `lsp_cmd.rs`, `save_as.rs`, `tips.rs`)、2ペイン設定ダイアログ (`settings_dialog/`: `mod.rs`, `tabs_basic.rs`, `tabs_advanced.rs`)、非同期クラウド耐障害ツリー (`async_tree.rs`)。
- `image_viewer.rs`: SVG（既存 `resvg` パイプライン）および限定ラスター画像（PNG / JPEG / GIF / WebP / BMP / ICO）のデコード・上限ガード・LRU テクスチャキャッシュ管理。
- `session.rs`: ワークスペース／セッション（タブ・分割・カーソル・展開ツリー）の永続化と復元。
- `ambient_audio.rs`: Zen モード向けプロシージャル集中音響合成（ホワイト・ピンク・ブラウン・グレー・グリーンのカラーノイズ5種、高域ローパス・超低速ゆらぎ・軽いステレオ化）および `cpal` 遅延初期化ストリーム再生管理。
- `mermaid.rs`: `mermaid-rs-renderer` + `resvg` による純粋 Rust Mermaid 図 SVG 生成・ラスタライズ・フォント遅延初期化・LRU テクスチャキャッシュおよび拡大ビューア状態管理。
- `visualize.rs`: 2D 力学モデル（Force-Directed Graph）によるプロジェクト可視化グラフ。
- `particles.rs`: 削除文字の物理重力落下アニメーションと 0% CPU アイドル制御。
- `fonts.rs`: `PlemolJP` 最優先のフォント自動探索・等幅／プロポーショナル登録。
- `ime_ctrl.rs`: Windows IME ON/OFF 状態の取得・Normal 遷移時の自動 OFF／Insert 復帰時の復元制御。
- `shell_integration.rs`: ユーザー領域（UAC 不要）での Windows エクスプローラー右クリック「Vivivi で開く」＆「送る (SendTo)」連携。
- `theme.rs`: `vivivi-app` 共通テーマから `egui::Visuals` への動的変換・統一角丸スタイル構築。
- `window_state.rs`: ウィンドウ座標・サイズ・最大化状態の永続化とマルチモニタ画面外ガード付き復元。

---

## 5. 設計判断・関連設計書
- **コアツールの純Rust実装と高速性**:
  - PDF出力、LCS差分、永続Undoシリアライズ、JSON-RPCフレーミング等は標準ライブラリ・最小依存で完結実装。
- **詳細設計ドキュメント**:
  - デスクトップ GUI の設計詳細は [GUI_DESIGN.md](./GUI_DESIGN.md) を参照。
  - 設定基盤・テーマ設計の詳細は [SETTINGS_DESIGN.md](./SETTINGS_DESIGN.md) を参照。
