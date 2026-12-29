# vivivi: 変更履歴 (CHANGELOG)

本プロジェクトのすべての主要な変更を記録します。フォーマットは [Keep a Changelog](https://keepachangelog.com/) に準拠し、バージョン番号は [セマンティックバージョニング (SemVer)](https://semver.org/) を採用しています。

---

## [1.17.0] - 2026-12-29

### Added
- **GUI / TUI 全画面・設定画面・主要応答の完全日英多言語化（各言語単体表示・`vivivi-app`, `vivivi-gui`）**:
  - `vivivi-app` に共通 i18n 基盤（`i18n.rs`）を追加し、全 13 内蔵テーマ説明・OnePointTips・カーソル形状／アイコンテーマラベル・アンビエント音響ラベルの英語対応を実装。
  - GUI 設定画面・各パネル・各モーダル・ボタン、TUI 全画面・ステータスバー、および主要バックエンド応答メッセージから「日英併記」を廃止し、日本語設定時は日本語のみ、英語設定時は英語のみ（日本語表示ゼロ）で表示。
  - GUI 設定画面で言語選択を英語へ変更した際、保存前ドラフト時点で即座に設定画面全体が英語プレビューへ切り替わる即時反映に対応。
  - TUI 設定モーダルの一般カテゴリに「表示言語 / Display Language」切替項目を追加。

### Fixed
- **サイドバー Git 変更ファイル一覧のマウスホイールスクロール引き戻しを修正（`vivivi-gui`）**:
  - 前回選択インデックスを保持する `egui` 一時データの読み書き型不一致を解消し、選択変更がないフレームで選択行へ強制的に戻されないよう修正（回帰テストを追加）。
- **GUI 2 ペイン・ファイラー（`:filer`）でカーソル移動するたびにウィンドウサイズが拡大する不具合を修正（`vivivi-gui`）**:
  - 左右ペイン幅・高さ算出時に `item_spacing.x`・中央セパレータ幅・各 `Frame` の `inner_margin` および枠線（`stroke`）分を正確に差し引くよう修正し、固定ウィンドウ ID を付与（回帰テストを追加）。

---

## [1.16.0] - 2026-12-29

### Added
- **定番 Vim カラーテーマ 6 種の追加（全 13 種内蔵・`vivivi-app`）**:
  - `desert`、`gruvbox-dark`（エイリアス `gruvbox`）、`molokai`、`solarized-light`、`nord`、`catppuccin-mocha`（エイリアス `catppuccin`）をビルトインテーマへ追加し、`%USERPROFILE%\.vivivi\themes\` への自動展開と `:colo` / メニューバー / 設定画面からの即時切替に対応。
  - `ThemeMeta` に後方互換の `description` フィールド（`#[serde(default)]`）を追加し、GUI 設定画面では `[Dark]/[Light]` ラベル・項目ホバー解説・5 色スウォッチ＆説明文バーを表示、TUI 設定モーダルにも説明を表示。
- **設定画面のサブカテゴリ化と説明文の大幅充実（`vivivi-gui`）**:
  - 設定ダイアログの固定サイズ（`920×640`）を維持したまま、左ペインにインデント展開される全 11 サブカテゴリ（`SettingsSubCategory`）を導入し、全画面でスクロールなしに一望できるよう再構成。
  - 独自ツール配下に「ローマ字検索 (Migemo)」専用サブカテゴリ（外部 SKK 辞書 `SKK-JISYO.L` / `.M` の配置先・自動検出・文字コード自動判別ガイド）および「入力支援・マクロ」専用サブカテゴリ（Dabbrev / Dynamic Macro / LexEdit / Abbreviation / Zen-Coding の詳細例）を新設。
- **`:se nowrap` / CSV モード時の下端横スクロールバー（`vivivi-gui`）**:
  - 折り返し無効時のみエディタ下端へ横スクロールバー（`14px`）を表示し、クリック／ドラッグ・横ホイール・`Shift`+ホイール・バー上ホイールに対応。
  - 短い行にカーソルがある状態でも長い行の右側を閲覧できるよう、手動横スクロール位置を次フレームの `adjust_scroll` 引き戻しから保護する仕組みを導入。

### Changed
- **2 ペイン・ファイラー（`:filer`）の TUI / GUI 視認性・操作性改善（`vivivi-modes`, `vivivi-app`, `vivivi-gui`）**:
  - `FilerPane` に `scroll_offset` と `adjust_scroll()` を導入し、TUI 版 Filer のスクロールを GUI 版と同じ「画面内移動ではスクロールせず上下端到達時のみ最小限スクロール」方式へ統一。
  - GUI 版 Filer に中央縦セパレータと枠線・背景色付きペインカードを導入し、左右の境目およびアクティブペインを一目で判別できるよう改善。
- **日英ドキュメント・オンラインヘルプ同期**:
  - `docs/{ja,en}/{SETTINGS_DESIGN,SPECIFICATION,USER_GUIDE}.md`、`docs/{ja,en}/settings/themes_spec.md`、`doc/help/{index,theme}.md` を内蔵 13 種テーマ仕様へ同期。

### Fixed
- **`:se wrap` 時のマウスホイール上スクロール引き戻し（ガタつき）を修正（`vivivi-gui`）**:
  - 折り返し有効時の上方向ホイールスクロールで、論理行ベースではなく折り返し後の視覚行数・折り畳みを考慮して可視最終行を算出するよう `apply_editor_mouse_wheel` と描画時ソフトラップ補正の基準を統一し、E2E 回帰テストを追加。

---

## [1.15.1] - 2026-12-28

### Fixed
- **端末初期化・境界値エッジケースの安全性強化（`vivivi-app`, `vivivi-gui`）**:
  - `TerminalGuard` の生成位置を `enable_raw_mode()?` 直後へ早期化し、端末初期化（`execute!`）失敗時の raw モード残留を防止（`crates/vivivi-app/src/tui/mod.rs`）。
  - TUI アウトラインスクロール位置の算出を `saturating_sub` / `saturating_add` + `u16::try_from` に変更し、`u16::MAX` 超過時の切り捨てを防止（`crates/vivivi-app/src/tui/ui/outline.rs`）。
  - GUI 論理矩形算出時に非有限値（`NaN` / `inf`）フォールバックと `clamp(1.0, f32::from(u16::MAX))` を明示化（`crates/vivivi-gui/src/app/canvas/mod.rs`）。
- **手動リリース再実行時のタグチェックアウト修正（CI）**:
  - `.github/workflows/release.yml` の `actions/checkout@v4`（2 箇所）に `ref: ${{ github.event_name == 'workflow_dispatch' && inputs.tag || github.ref }}` を追加し、過去タグを指定した手動再実行時のバージョン不一致を防止。

### Changed
- **クレートメタデータ統一 ＆ 日英ドキュメント全面同期**:
  - ワークスペース全クレート（`vivivi-core`, `vivivi-vi`, `vivivi-modes`, `vivivi-app`, `vivivi-gui`）の `Cargo.toml` に `repository.workspace = true` を追加して統一。
  - `README.md` / `README_JA.md` および `docs/{ja,en}/` を全面同期（`docs/en/SETTINGS_DESIGN.md` のハブ＆スポーク再編、ビルトインテーマ 7 種反映、`v1.15.0` 画像ビューア仕様・`TEST_REPORT.md` 実測値 926 passed 反映、Markdown 構文崩れ・テーブル垂直整列修正）。

---

## [1.15.0] - 2026-12-25

### Added
- **SVG プレビュー ＆ 限定ラスター画像ビューア（`vivivi-gui`）**:
  - 既存の `resvg` パイプラインを流用した SVG プレビュー表示と、軽量構成の `image` クレート（`default-features = false`、`png` / `jpeg` / `gif` / `webp` / `bmp` / `ico` のみ有効化）による限定ラスター画像ビューアを追加（`src/image_viewer.rs`, `src/app/canvas/image_view.rs`）。
  - 単色線画アイコンで統一されたツールバー（解像度・ファイルサイズ表示、フィット／原寸 100%／任意倍率 `－` `＋`、透過背景「チェッカー／ダーク／ライト」切替）を搭載。
  - SVG は既定でプレビュー表示し、「ソース編集」ボタンと「プレビューに戻る」バナーで未保存編集を即時再描画可能。ラスター画像は「Hex 表示」ボタンで `:hex` モードへ切替可能。
  - 安全ガード（ラスター上限 32 MiB / 8192px、SVG 上限 4 MiB、LRU キャッシュ上限 16 件）、拡張子不一致時の自動判定フォールバック、サイズ＋更新時刻キーによる外部変更自動追従を実装。
- **Markdown プレビュー内の `svg` コードブロック対応（`vivivi-gui`）**:
  - `MermaidCache::get_or_render_svg()` を追加し、Markdown プレビュー内の ```` ```svg ```` ブロックを図／コード切替付きでインライン描画。

---

## [1.14.1] - 2026-12-25

### Changed
- **GUI 絵文字アイコンの単色線画アイコンへの統一（`vivivi-gui`）**:
  - `ui_icons.rs` に新規線画アイコン 18 種（`ArrowUp`、`Download`、`SkipForward`、`Minus`、`Package`、`Star`、`SwapHorizontal`、`Maximize`、`Diagram`、`Cloud`、`Link`、`Copy`、`Scissors`、`SelectAll`、`Play`、`Pause`、`Lightbulb`、`Sparkles`）および `StatusIconTone` / `split_status_message_icon()` を追加し、TUI 互換の `status_message` 文字列を維持したまま GUI 描画時のみ `:checkupdate` 実行中・最新バージョン表示等の先頭絵文字を単色線画アイコンへ変換。
  - ステータスバーの更新バッジ、設定ダイアログ、サイドバー（右クリックメニュー・警告・親ディレクトリ・クラウド／リンク行）、文書比較・履歴／2 ペインファイラー・Markdown プレビュー・OnePointTips モーダル、エディタ右クリックメニュー、外部変更バナー、Zen モード、Visualize 操作ガイドの絵文字アイコンを単色線画アイコンへ置換。
- **トップバーの Sidebar / Minimap トグルボタンのアイコンのみ化（`vivivi-gui`）**:
  - `ui_icon_selectable()` をラベル省略（`""`）対応に拡張し、トップバー右端の Sidebar / Minimap ボタンの文字を削除してアイコンのみ表示＋ホバーツールチップ（「サイドバー表示切替」／「ミニマップ表示切替」）へ変更。

---

## [1.14.0] - 2026-12-25

### Added
- **Grep 検索キーワードのハイライト表示 ＆ 本文 `hlsearch` 連携（`vivivi-vi`, `vivivi-gui`）**:
  - サイドバー `検索` タブの結果行で `LayoutJob` による一致箇所の強調表示（`trim()` 先頭空白オフセット補正・長文ウィンドウ切り出し）に対応。
  - `ViEngine::set_last_search_pattern()` を追加し、検索結果クリックジャンプ後にエディタ本文の `hlsearch`（および `n` / `N` 移動、`grep_ignore_case` を反映した `(?i)` 付与）へ自動連携。
- **Grep 検索の除外フォルダ・パターン指定対応（`vivivi-modes`, `vivivi-app`, `vivivi-gui`）**:
  - `[tools].grep_exclude_patterns`（既定: `["target", "node_modules", "build", "dist"]`、`*` / `?` ワイルドカード・相対パス対応）およびサイドバー除外入力欄・設定ダイアログ「5. 独自ツール」を追加。
- **Zen モードのノイズ選択ツールチップ表示（`vivivi-gui`）**:
  - `AmbientSoundKind::description_ja()` を追加し、集中音響 `ComboBox` 本体および 5 種（ホワイト／ピンク／ブラウン／グレー／グリーン）各項目にツールチップ説明を付与。
- **ファイルツリーのフォルダ配下ファイル数表示 ＆「全て折りたたむ」ボタン（`vivivi-app`, `vivivi-gui`）**:
  - `[appearance.gui].show_tree_file_count`（既定 `true`）で ON/OFF 可能な非同期再帰ファイル数集計（キャッシュ対応、999 件到達時は `999+` で即打ち切り）と、ヘッダー更新ボタン隣の「全て折りたたむ」ボタン（`UiIcon::CollapseAll` / `collapse_all()`）を追加。
- **Git パネルのトータル追加／削除行数表示（`vivivi-modes`, `vivivi-gui`）**:
  - `parse_git_numstat()` および未追跡ファイル／ディレクトリ（深さ・件数・サイズガード付き）の行数集計により、サイドバー Git パネルの 2 段目ヘッダーへ `{count}件 +N -M` を表示（最小幅 160px でもレイアウト崩れなし）。

### Changed
- **Grep 検索の高速化（`vivivi-modes`）**:
  - 従来の 1 ファイル 2 回オープン（`is_binary_file()` + `fs::read_to_string()`）を 1 回の `fs::read()`＋先頭 1 KiB NUL バイト判定へ統合し、対象 16 ファイル以上で `std::thread::scope` による並列検索を実施。
- **CI リリースワークフローの並列化（`.github/workflows/release.yml`）**:
  - `verify`（fmt / clippy / test / doctest / doc）と `build-release`（Windows x86_64 ビルド＆パッケージング）を並列ジョブ化し、`publish-release` で両完了後に GitHub Release を公開する構成へ分離。

### Fixed
- **監査で検出された境界値・描画・同期不具合の修正（`vivivi-modes`, `vivivi-gui`）**:
  - `matches_exclude_pattern` の日本語マルチバイト文字に対する UTF-8 境界外スライス・パニックをバイト比較化で修正（先頭 `./`・`/` 正規化も対応）。
  - 並列 Grep 検索時の処理順決定性（走査前 `target_files.sort()`）と、ちょうど `max_matches` 件で `truncated = true` となる誤報を修正。
  - 非同期ファイル数カウント中の再描画要求漏れ（`is_counting_files()`＋`request_repaint_after(50ms)`）と、長いフォルダ名・右端バッジの描画重複（ラベルクリップ）を修正。
  - 先頭空白を含む Grep マッチのハイライト終端ズレ、および設定キャンセル時にサイドバーの `grep_exclude_filter` が巻き戻る挙動を修正。

---

## [1.13.0] - 2026-12-23

### Added
- **外部変更の自動検知 ＆ リロード（`vivivi-app`, `vivivi-gui`）**:
  - `mtime` とファイルサイズ（`FileDiskStamp`）の軽量比較で外部変更・削除を自動検知。
  - 未編集バッファはカーソル・スクロール位置・分割状態を保持して自動リロードし、未保存編集があるバッファは上部確認バー（再読込／無視）を表示して競合を防止。
- **ワークスペース／セッションの永続化 ＆ 復元（`vivivi-gui`）**:
  - プロジェクト単位でタブ一覧・分割レイアウト・カーソル／スクロール位置・サイドバー開閉＆幅・展開フォルダ一覧を保存・復元（`config.toml` の `[general].restore_session = true` で制御）。

### Changed
- **巨大ファイル／長大関数の段階的リファクタリング（Wave 1〜3）**:
  - GUI 中核・Vi エンジン・TUI・コア基盤の計 11 ファイルを責務分割（600 行超の本番ファイル `24→18 件`、150 行超の本番関数 `57→50 件`）。

### Fixed
- **未追跡親ディレクトリの Git ステータス継承対応（`vivivi-modes`）**:
  - `git status --porcelain=v1 -z` でフォルダ単位に返る `?? dir/` を配下ファイルへ継承し、ファイルツリーで正しく色が付くよう修正。
- **ダークモード時の再起動バッジ等のコントラスト修正（`vivivi-gui`）**:
  - `ui_icon_button_colored` がテキスト生成時に `fg_override` を使わず白文字固定になっていた不具合を修正し、再起動バッジやエラーバッジ・バナーボタン全般の視認性を改善。

---

## [1.12.0] - 2026-12-22

### Added
- **サイドバー Git パネル（閲覧専用）の実装（`vivivi-gui`）**:
  - 左サイドバーを `Files` / `検索` / `Outline` / `Git` の 4 タブへ拡張し、`sidebar_git.rs` を新設。
  - 書き込み系 Git コマンド（stage / commit / revert 等）を置かない **閲覧専用（Read-only）** 設計で、上段に変更・追加・未追跡・削除・リネーム・競合ファイル一覧（ブランチ名・件数・手動更新ボタン付き）、下段に選択ファイルの簡易 Diff プレビュー（前後 3 行コンテキスト＋赤／緑表示・Hunk ヘッダークリックで該当行ジャンプ）を搭載。
  - バイナリ判定（先頭 8 KiB）・大容量ガード（2 MiB 超）・未追跡／削除ファイルの先頭 200 行表示・`(ファイル, ステータス, 更新世代)` キーによる差分キャッシュを実装。
  - 既存のエディタ左ガター色バー（緑: 追加、青: 変更、赤: 削除）と連動。
- **TODO・ドキュメント・内蔵ヘルプ・OnePointTips の同期**:
  - `docs/{ja,en}/TODO.md`・`ARCHITECTURE.md`・`SPECIFICATION.md`・`USER_GUIDE.md`、`doc/help/{index,tools}.md` を更新し、閲覧専用 Git パネルを明記。
  - `crates/vivivi-app/src/tips.rs` にサイドバー Git パネルの Tip を追加（計 29 件）。

---

## [1.11.0] - 2026-12-22

### Added
- **ヘルプ目次リンク遷移 & 全トピック内蔵フォールバック（`vivivi-app`, `vivivi-gui`）**:
  - GUI ヘルプビューアの Markdown プレビューで目次リンクをクリックして該当ページへ直接移動できるよう対応（外部 URL は既定ブラウザで起動）。ツールバーに「目次」ボタンを追加。
  - `doc/help/*.md` 全 22 トピックを `include_str!` でバイナリ内蔵フォールバック（`App::embedded_help_doc`）に追加し、自動アップデート後や単体バイナリ起動時でも `:help zen` を含む全ヘルプが確実に開くよう改善。
- **OnePointTips の追加・拡充（`vivivi-app`, `vivivi-gui`）**:
  - サイドバー Grep 検索・コマンド/検索履歴・Zen モード・Git ハンク操作・文書比較・`.zip` 閲覧・最近使ったファイル・`Ctrl+G`/`Ctrl+L` の 8 件を追加（計 28 件）。
  - 全 28 件の本文を具体的な操作例・関連 `:help` 付きで詳しく書き直し、モーダルサイズ拡大（`600×360`）とスクロール対応を実施。
- **内蔵ヘルプの不足追記・最新化（`doc/help/`）**:
  - `index.md` / `basic.md` / `tools.md` / `zen.md` を最新機能（非同期 Grep、並列 Diff、Git ハンク、`.zip` 閲覧、巨大ファイル編集、Zen モード既定音量 20% 等）に合わせて更新。

### Fixed
- **Grep 検索の応答なし解消（`vivivi-modes`, `vivivi-gui`）**:
  - バックグラウンド非同期実行・中止ボタン・安全上限（ファイルサイズ/件数/階層深さ）・シンボリックリンク/クラウド属性スキップ・仮想スクロール化を実装。対象フォルダ既定値を現在のルートフォルダ、拡張子フィルタ既定値を `md,txt` に変更。
- **履歴・ファイラー・Outline のチラつき解消（`vivivi-gui`）**:
  - クリップボード履歴（F6）・最近使ったファイル（F7）・2 ペインファイラー・Outline の `ScrollArea` に `auto_shrink([false, false])` を設定し、選択変化時のみ `scroll_to_me` を呼ぶよう修正。
- **印刷プレビューの用紙設定反映（`vivivi-app`, `vivivi-gui`）**:
  - 用紙サイズ（A4 / B5 / Letter）・印刷方向（縦 / 横）・余白（狭 / 標準 / 広）の変更をプレビュー桁数・行数へ即時反映するよう修正。

---

## [1.10.2] - 2026-12-21

### Added
- **ノーマルモードに `Ctrl+G` / `Ctrl+L` を追加（`vivivi-app`）**:
  - `Ctrl+G`: 現在のファイル名・総行数・バイトサイズ・現在位置（割合・行・列）をステータスラインに表示。
  - `Ctrl+L`: 画面の再描画を実行し、ステータスラインに通知を表示。

---

## [1.10.1] - 2026-12-21

### Changed
- **バージョン更新および CI フォーマット修正**:
  - `cargo fmt --all` を適用し、GitHub Actions CI の `Format check` エラー（`mod.rs` / `bottom_bar.rs` / `ui_icons.rs`）を解消。

---

## [1.10.0] - 2026-12-21

### Added
- **UI 単色線画アイコンの全面統一（`vivivi-gui`）**:
  - `UiIcon` に `Save` / `Zap` / `Close` / `Sync` / `GitBranch` / `Lock` / `Unlock` / `FileText` / `Trash` / `Plus` / `Printer` / `Clipboard` を追加し、`ui_icon_button_colored` を新設。
  - 設定画面フッター 3 ボタン（保存して閉じる／適用／キャンセル）、Files 更新・再試行ボタン、下部ステータスラインの Git ブランチ・`[RO]`・アップデートバッジ、読み込み専用バナー、主要モーダル・サブモーダル（Save As / Git Hunk Diff / Help / Preview / OnePointTips / 履歴・削除確認）、右クリックメニューを単色線画アイコンへ統一。

### Changed
- **トップバー Sidebar / Minimap トグル表示**: OFF 時の `"(Off)"` ラベル表記を廃止し、ラベル固定のままアクティブ／非アクティブ状態で切り替えるよう統一。

### Fixed
- **サイドバー「検索」タブの入力欄フォーカス喪失を修正**: 通常編集時の `surrender_focus` ガードから `SidebarTab::Search` 表示中を除外し、文字入力が可能になるよう修正。
- **TUI 設定画面の説明テキストを修正**: 設定ダイアログを開くコマンド表記を `:preferences / :set` から `:preferences / :settings` へ修正。

---

## [1.9.0] - 2026-12-21

### Added
- **巨大ファイル対応 Lv.3（`PieceTreeBuffer` ＋ `memmap2` 完全編集・ストリーミング保存）**:
  - `vivivi-core` に `PieceTreeBuffer` を新設し、`TextBuffer` へ透過統合（遅延読み込み・編集・Undo/Redo フル対応）。
  - 100 MB 超のファイルを編集可能な `[LargeFile/PieceTree]` モードで開き、一時ファイル経由の安全なストリーミング保存（Windows ファイルロック回避）を実装。
- **UI 単色線画アイコン統一（`vivivi-gui`）**:
  - `ui_icons.rs` を新設し、サイドバー・トップバー（Sidebar / Minimap）・Zen モード（ストップウォッチ・スピーカー）・設定画面（外観＝スライダー、更新周り等）を単色線画アイコンへ統一（アイコンテーマのプレビュー見本は維持）。
- **コマンド履歴・検索履歴の永続化（`history.toml`）**:
  - Ex コマンド（`:`）および検索（`/`・`?`）の履歴を `history.toml` へ自動保存・起動時復元し、アプリ再起動後も上下キーで選択可能に対応。

### Changed
- **トップバーのレイアウト調整**: メニュー項目および Sidebar / Minimap を中段（垂直中央）揃えにし、余白と透明枠線維持により選択時に右隣項目がズレる現象を防止。
- **Zen モードの調整**: 集中音響のデフォルト音量を `20%` に変更し、再生／停止ボタンの文字を削除（アイコンのみ化）。
- **TODO.md 整理（日英）**: マルチカーソル編集・COM オートメーション／IPC 外部プロセス制御・C/C++ 特化機能・文書暗号化機能の 4 項目を削除。

---

## [1.8.0] - 2026-12-18 (updated 2026-12-21)

### Added
- **QuMaEditor 風 Zen モード（集中執筆モード）＋ ポモドーロタイマー ＋ 集中音響（GUI 版専用 / `F11`）**:
  - メニューバー・タブバー・サイドバー・ステータスバー・ミニマップを一時的に隠し、本文エリアをウィンドウ幅いっぱいに表示する Zen モードを実装（`crates/vivivi-gui/src/app/panels/zen.rs`）。
  - 右上フローティングオーバーレイにポモドーロタイマー（`25:00` 作業 / `05:00` 休憩、開始/一時停止/リセット/完了サイクル表示）および集中音響コントロールを搭載。
  - 集中音響（`crates/vivivi-gui/src/ambient_audio.rs`）は外部音声ファイル不要のプロシージャル合成（`cpal` 遅延初期化ストリーム）で、カラーノイズ5種（ホワイト・ピンク・ブラウン・グレー・グリーン）の切替・再生／停止・音量調整（0〜100%）に対応。高域の角取りローパス・超低速かつ浅いゆらぎ・軽いステレオ化を適用。
  - アプリ内ヘルプ（`doc/help/zen.md` / `:help zen`）に各ノイズの特徴・使い分け・睡眠導入ガイドを追加。
- **文書比較機能（2ファイル / タブ並列 Diff ビューア）**:
  - GUI の「ツール > 文書比較 (Diff)...」に左右入替・タブ選択・文字コード自動判定ファイル読込対応の並列 Diff ビューアを実装（`crates/vivivi-gui/src/app/modals/diff_viewer.rs`）。
- **サイドバー Grep 検索タブ ＆ 該当行ジャンプ（`Ctrl+Shift+F`）**:
  - 対象フォルダ・拡張子フィルタ・大文字小文字区別設定付きの正規表現 Grep 検索と、結果クリックによる対象ファイル・該当行/列へのダイレクトジャンプを実装。
- **GUI メニュー日本語化（既定：日本語・設定画面で日英切替）** / **Zed 風カラーテーマ（`zed-one-dark` / `zed-one-light`）** / **TSV モード対応（`[TSV]` バッジ / `:tsv`）** / **サイドバーフォルダ右クリック「フォルダを開く（ルートに設定）」**。

### Fixed & Hardened
- **2026-12-21 不具合修正・品質向上**:
  - サイドバー「Files」ツリーの Windows 保護ジャンクションフォルダ展開・移動時のアクセス拒否通知を追加。
  - TSV モード時のステータス表記を `[TSV]` に統一し、GUI メニューの CSV / TSV チェック状態を排他化。
  - 無名バッファ／相対ファイル名のみの場合の2画面ファイラー初期ディレクトリをカレントディレクトリへフォールバック。
  - `egui` テキスト入力ウィジェットフォーカス時のエディタ側キー横取りを抑止し、サイドバー Grep 検索入力を修正。
  - 別名保存ダイアログの `Esc` / IME 競合修正、非同期ツリータイムアウト時の状態リセット漏れ修正、ポモドーロの `NaN`・飽和演算ガード、集中音響のストリームエラー同期＆フィルタ係数事前計算、`input.rs` のモジュール分割（`input/{mod,keymap}.rs`）、重複依存（`zip` / `mermaid-rs-renderer`）のワークスペース一元化。

---

## [1.7.2] - 2026-12-17

### Fixed
- **ステータスバーのエラー判定誤爆を修正**: ファイルパス内のキーワード（`E` 等）により通常メッセージが赤字エラー表示になる問題を修正（TUI/GUI 共通判定ヘルパー化）。

---

## [1.7.1] - 2026-12-16

### Added & Fixed
- **左ファイル一覧の自動・手動更新（展開状態維持）**: ウィンドウフォーカス復帰時や保存・外部コマンド実行後に、展開中フォルダ状態を保ったままサイレント更新する仕組みを追加。
- **パニックログのうるう日計算修正**: `crates/vivivi-app/src/panic_log.rs` の日付計算エッジケースを修正。

---

## [1.7.0] - 2026-12-15

### Added
- **Markdown 印刷・PDF 出力への Mermaid SVG インライン埋め込み（`vivivi-app`）**:
  - `print_engine.rs` に `mermaid-rs-renderer` を統合し、Markdown 文書の印刷（`:print`）および PDF 出力（`:pdf`）時に ```` ```mermaid ```` / `~~~mermaid` ブロックを白紙印刷向けライトテーマのインライン `<svg>` 図として埋め込む機能を追加（`page-break-inside: avoid`・最大幅自動フィット・空/エラー時生コードフォールバック対応）。
- **圧縮ファイル（`.zip`）内一覧表示 ＆ 読み取り専用閲覧（Phase 1：`vivivi-modes` / `vivivi-app` / `vivivi-gui`）**:
  - ワークスペース既存の `zip` クレートおよび `encoding_rs` を活用したアーカイブ解析モジュール（`crates/vivivi-modes/src/archive.rs`）を新設。
  - `.zip` ファイルを拡張子＋マジックバイトで自動検知し、Vim `zip.vim` 風の読み取り専用一覧バッファ（種別・サイズ・更新日時・パス）として表示。`Enter`（TUI/GUI）またはダブルクリック（GUI）で対象エントリをメモリ展開し、文字コード自動判別＋内部拡張子に基づくシンタックスハイライト付きの新規読み取り専用タブ（`archive.zip::path/to/file`）で閲覧可能。
  - Windows 製 ZIP の Shift-JIS (CP932) 日本語ファイル名デコード、ZIP ボム対策（展開サイズ 50 MiB / 10,000 エントリ上限）、パストラバーサル無害化、暗号化・破損 ZIP の安全エラー表示に対応。

### Fixed
- **Windows 環境での Git 差分・Hunk ジャンプ不具合および GUI 反映漏れの修正**:
  - `vivivi_modes::git::repo_relative_slash_path()` が Windows でパスを小文字化していたために大文字を含むファイル・ディレクトリ名で `git show HEAD:<path>` 等が失敗するバグを修正（ルート比較時のみ大文字・小文字を無視し、返却パスは実ファイルの大文字・小文字を保持）。
  - `jump_to_git_hunk_index()` および `revert_git_hunk()` でアクティブウィンドウの `cursor` / `scroll` を同期するよう修正。
  - GUI 側でバックグラウンド Git 差分取得（`is_git_refresh_pending()`）が進行中の場合に定期再描画（`ctx.request_repaint_after`）を要求し、別フォルダ移動・ファイルクリック直後に差分が即時反映されるよう修正。

---

## [1.6.0] - 2026-12-15

### Added
- **Markdown プレビューでの Mermaid 図描画対応（Zed 方式：`mermaid-rs-renderer` + `resvg` / `vivivi-gui`）**:
  - `:mdpreview`（`:mdp`）および `:help` の Markdown プレビューにおいて、```` ```mermaid ```` コードブロックを外部ブラウザや Node.js 不要・完全オフラインで数ミリ秒描画（最大 23 図種対応）。
  - フォント DB を初回 Mermaid 描画時にのみ遅延初期化（既存 PlemolJP / BIZ UDゴシック探索を流用して日本語ラベル対応）、`GuiPalette` のダーク／ライト配色自動追従、`(コードハッシュ, テーマ配色, DPI)` キーの LRU テクスチャキャッシュ（長辺上限 4096px ガード付き）、構文エラー時の生コード安全フォールバックを実装（`crates/vivivi-gui/src/mermaid.rs`）。
  - プレビュー幅への自動フィット表示に加え、ブロック単位の「図 / コード」切替および **図クリックでの拡大・原寸（100%）表示モーダル**（フィット / 原寸 / 任意倍率ズーム / スクロール / `Esc` 単独クローズ）を追加。
- **PR / `main` push 向け CI ワークフロー新設 ＆ リリース検証強化**:
  - `.github/workflows/ci.yml` を追加し、`fmt` / `clippy` / `test` / `doctest` / `rustdoc (-D warnings)` を自動検証。`.github/workflows/release.yml` にタグと `Cargo.toml` バージョン一致検証・RustDoc 警告ゼロ検証を追加。

### Fixed & Hardened
- **TUI 端末安全性 ＆ 起動時ファイル読込の堅牢化**:
  - 端末幅 0 リサイズ時の `status_area.width - 1` アンダーフローパニックを修正（`tui/ui/mod.rs`）。
  - TUI メインループへ RAII `TerminalGuard` を導入し、エラー早期リターン時も端末（Raw モード・代替画面・カーソル）を確実に復元（`tui/mod.rs`）。
  - 起動時第 1 引数ファイルを `open_file_with_encoding` 経路へ統一し、巨大ファイルガード適用と読み込みエラー通知を保証。`--help` / `--version` 実行時の不要な旧バイナリ掃除 I/O を回避。
- **パーサ・アップデータの防御強化**:
  - `expr_subst.rs` の `advance()` 境界安全化、`NaN`/`inf` 除外、括弧ネスト再帰深度上限（128）を追加。
  - `moult-update` のダウンロード途中失敗時の一時アーカイブ自動削除（RAII）および `extract_zip` の Zip Bomb 上限（512 MiB / 4096 エントリ）を追加。

### Refactored & Docs
- **GUI 肥大モジュール・大型テストの責務分割**:
  - `top_bar.rs` → `top_bar.rs` + `menu_dropdown.rs`、`help_preview.rs` → `help_preview.rs` + `markdown_preview.rs`、`minimap.rs` → `minimap.rs` + `scrollbar.rs`、`gui_settings_and_sidebar.rs` → `gui_settings_and_sidebar.rs` + `gui_overview_and_git.rs` へ分割。
- **日英ドキュメント・同梱ヘルプ同期 ＆ 改行コード LF 統一**:
  - `DEVELOPMENT.md` / `ARCHITECTURE.md` / `USER_GUIDE.md` / `MANUAL_TEST_GUIDE.md` / `TESTING.md` / `doc/help/index.md` を同期し、ワークツリーの CRLF 混入 50 ファイルを LF へ統一（`docs-sync` スキルにも CRLF 検査を追加）。

---

## [1.5.0] - 2026-12-15

### Added
- **3 レーン Overview Ruler 付き縦スクロールバー ＆ Minimap オーバーレイ表示**:
  - エディタ右端に幅 `14px` の縦スクロールバー（Overview Ruler 兼務）を常設し、左レーン（Git 差分 / 未保存変更）、中央レーン（検索ヒット黄 / ブックマーク・シアン）、右レーン（LSP エラー赤 / 警告黄 / 情報青）の 3 レーンで変化点・問題点をファイル全体で俯瞰表示。
  - Minimap 側にも左端 Git 差分バー＋薄い行背景ティント、右端への検索ヒット・ブックマーク・LSP 診断ティックを追加（検索ヒットはバッファリビジョン連動キャッシュで高速化）。
- **「名前を付けて保存 (Save As...)」モーダル（文字コード・改行コード変更対応）**:
  - `File -> Save As...` および `Ctrl+Shift+S` から保存先パス（OS ネイティブ参照ダイアログ対応）と同時に文字コード（UTF-8 / UTF-8 BOM / Shift_JIS / EUC-JP / UTF-16LE / UTF-16BE）と改行コード（LF / CRLF / CR）を変更して保存可能に（失敗時ロールバック付き `App::save_file_as`）。
- **9 種類のファイルアイコンテーマ切り替え（外部依存ゼロ）**:
  - `appearance.gui.icon_theme`（`config.toml`）および設定画面「2. 表示・外観」タブ（リアルタイムプレビュー付き）から、Emoji / Catppuccin / Tabler / Phosphor / Lucide / Material / Seti / Symbols / VSCode の 9 テーマをサイドバー＆タブバーで即時切り替え可能に。
- **自動更新処理のログ出力（`update.log`・256 KiB 1 世代ローテーション）**:
  - `moult-update` へ標準ライブラリのみの軽量ロガーを追加し、チェック・キャッシュヒット・`304`・ダウンロード・SHA-256 検証・スワップ・再起動・起動時 `.old` 掃除の結果を `%USERPROFILE%\.vivivi\logs\update.log`（Unix は `~/.vivivi/logs/update.log`）へ記録。

### Fixed
- **企業プロキシ／SSL インスペクション環境での自動更新 TLS エラー修正**:
  - `moult-update` の `ureq` へ `platform-verifier`（OS ネイティブ証明書ストア検証）および `win-system-proxy`（Windows システムプロキシ自動検出）を有効化し、`invalid peer certificate: UnknownIssuer` エラーを解消。
- **`:mdp` / `:help` / `:preview` モーダルの末尾スクロール修正 ＆ ウィンドウ縦サイズ拡大**:
  - プレビュー展開後の実測コンテンツ高さに基づくスクロール上限（`help_max_scroll`）と `ScrollArea` 利用可能高さ・末尾余白を適用し、縦の小さいウィンドウでも最下部まで確実に表示可能に修正。
  - モーダルの初期縦サイズ上限を大幅拡大（`:help` / `:mdp` 最大 `960px`、`:preview` 最大 `880px`）し、初期位置を画面中央へ配置。

---

## [1.4.0] - 2026-12-14

### Added
- **GUI 左サイドバー「Files」右クリックメニュー**:
  - ファイル行の右クリックから「📑 新しいタブで開く」「📄 開く」、および Git リポジトリ内では「➕ Git ステージング (`git add`)」を実行可能に。
- **自動アップデート（`moult-update`）本格実装＆堅牢化**:
  - **セキュリティ＆安定性**: SHA-256 チェックサム検証を既定必須（フェイルクローズ）化し、DL 失敗時の `UpdateStatus::Failed` 遷移を保証。`Program Files` 等の書き込み権限チェック（`MoultError::PermissionDenied`）、`.old` 削除リトライ、`%TEMP%\moult_staging` 掃除、プラットフォーム動的アセットフィルタを導入。
  - **未保存保護＆セッション引き継ぎ**: `:restart` および GUI `[再起動]` で全タブ（Hex モード含む）の未保存変更を `E37` 保護（強制は `:restart!`）。再起動時に現在開いている全タブのファイルパスを引き継ぎ。
  - **ネットワーク＆UX**: `ETag` / `If-None-Match` (`304 Not Modified`) キャッシュ再利用、一時エラーリトライ、DL キャンセル（`:updatecancel` / GUI `✕`）、バージョン通知スキップ（`:updateskip`）、リリースページ起動（`:updateweb`）、チェック間隔・プレリリース設定（`config.toml` & 設定画面）、手動確認結果・エラー通知表示、ローカルモック HTTP サーバー E2E テストを追加。
- **Zed 風 Git 統合（Phase 1〜3）**:
  - **Phase 1（視覚化基盤）**: 追加クレートゼロの `git` CLI 非同期エンジン（`vivivi_modes::git` / `vivivi_app::tui::app::git`）を実装。サイドバー Files ツリー＆タブバーの色分け・バッジ（`M`/`U`/`A`/`R`/`!`）、GUI/TUI ガター Diff 縦バー（緑/青/赤）、ステータスバーのブランチ名＋差分サマリー（`🔀 branch (+A -D)`）を追加。
  - **Phase 2（Hunk 移動＆プレビュー）**: `]c` / `[c`（`:gitnext` / `:gitprev`）による Hunk ジャンプ、ガタークリック＆`:gitdiff` / `:hunk` による赤緑ハイライト Hunk Diff ポップアップ（GUI/TUI 両対応）を実装。
  - **Phase 3（簡易 Git 操作）**: Undo 可能な Hunk 単位の `HEAD` 復元（`:gitrevert` / `:hunkrevert`）および簡易ステージング／アンステージング（`:gitadd` / `:gitstage` / `:gitunstage` / `:gitstatus`）を実装。

---

## [1.3.1] - 2026-12-10

### Fixed
- **「プログラムから開く」起動時のファイルツリー初期ディレクトリ修正**:
  - Windows エクスプローラーの「プログラムから開く」等からファイルを直接開いた際、プロセスのカレントディレクトリ（`Windows\system32` 等）ではなく、開いたファイルの親ディレクトリでサイドバーのファイルツリーが初期化されるように修正（`ViviviGuiApp::resolve_initial_dir` 追加、結合テスト追加）。

---

## [1.3.0] - 2026-12-10

### Added
- **Windows エクスプローラー連携（`shell_integration.rs`）＆ 設定画面 ON/OFF 対応**:
  - 設定画面「1. 一般 (General)」タブから管理者権限不要（UAC 不要）で ON/OFF できる Windows エクスプローラー連携を実装。
  - **ファイル右クリック（ハイブリッド方式）**: `SystemFileAssociations\text` および主要開発・文書系拡張子 34種へ「Vivivi で開く」および Windows 11 の「プログラムから開く」（`Applications\vivivi-gui.exe` + `OpenWithList`）を登録・解除。
  - **フォルダ右クリック ＆ フォルダ起動引数対応**: フォルダ右クリック・背景右クリックからの起動、およびフォルダ引数渡し時のサイドバー自動展開に対応。
  - **「送る (SendTo)」メニュー**: `%APPDATA%\Microsoft\Windows\SendTo\Vivivi.lnk` の作成・削除に対応（複数ファイルの一括マルチタブ起動に対応）。

### Changed
- **ドキュメント整備・日英同期**:
  - `docs/{ja,en}/SPECIFICATION.md` の全 21 章・全 75 サブ仕様に個別ルーツ表記と冒頭ルーツ集計サマリー表を追加し、`ViVi3` / `ViVi4` 表記を統一。
  - GUI 設定画面内の注記（`※ `）表記を統一。

---

## [1.2.0] - 2026-12-10

### Added
- **GUI ファイルツリー ＆ タブバーの拡張子別絵文字アイコン対応**:
  - `egui 0.38` のシステムフォントフォールバック（`system_fonts`）を活用し、`Cargo.toml` / `README` / `.rs` / `.py` / `.ts` / `.md` / `.json` / `.csv` 等のファイル名・拡張子に応じた絵文字アイコンをサイドバーおよびタブバーに表示。

### Changed
- **ワークスペース全体の依存クレート最新化**:
  - `eframe` / `egui` を `0.31` → `0.38`（`glow` バックエンド明示指定・新 `App::ui` / `Panel` / `MenuBar` / `IMEOutput` / `DroppedFileHandle` API 移行）へ刷新。
  - `ratatui` (`0.30`)、`crossterm` (`0.29`)、`tree-sitter` (`0.27`)、`toml` (`1.2`)、`rfd` (`0.18`)、`criterion` (`0.8`)、`ureq` (`3.6`、グローバルタイムアウト設定付与)、`zip` (`9.9`)、`sha2` (`0.11`) を最新安定版へ更新。

### Fixed
- **TUI アウトラインの異体字セレクタ起因の罫線ズレ修正**:
  - `U+FE0F` / `U+FE0E` を含む見出し（例: `🏗️`）で `unicode-width` とターミナル実表示幅が食い違い枠線が 1 セルズレる問題をサニタイズにより解消。
- **GUI 設定画面のカテゴリ一覧アイコン整列修正**:
  - 「2. 表示・外観 (Appearance)」のアイコンをモノクロ記号 `☼` からカラー絵文字 `🎨` へ統一し、全カテゴリのラベル開始位置を整列。
- **品質・ドキュメント整備**:
  - `cargo doc` のリンク切れ警告（`PrintOptions`）を解消し、GUI 結合テストの不要な `#[allow(unused_variables)]` を一掃。

---

## [1.1.2] - 2026-12-08

### Fixed
- **`MANUAL_TEST_GUIDE.md` 全項目エンドツーエンド監査に基づく一括不具合修正 ＆ E2E 回帰テスト追加**:
  - **クラッシュ・データ消失・操作ロック修正**:
    - GUI `:set wrap` + IME 未確定入力時の `count_line_visual_rows_with_preedit` 引数逆転によるゼロ除算パニック、および折り畳み行番号 0/1-based 不一致を修正。
    - 無題バッファでの `:wq` が `Ok(())` で保存せず終了していたデータ消失バグを修正（`E32` エラーで終了ブロック）。
    - 複数タブ保存後の `:qa` 偽 `E37` エラーを `sync_active_tab_state()` 同期により解消。
    - Hex モード（`:hex`）から `:` でコマンドライン（`:text` / `:w` / `:q`）へ脱出できるようにし、`:text` 復帰時の未保存フラグ・Undo 履歴維持と Read-Only 保護を追加。
    - LSP ホバー応答なし時の「見えないモーダル」入力ロック、および `windows` キーマッププリセット時の Normal モード `Ctrl+V` による Vi コマンド暴走を修正。
  - **Vi エンジン・編集・クリップボード・コマンド修正**:
    - Visual モード中のパーサー状態機械バイパス（`r<ch>` / `vi<` / 名前付きレジスタ等の横取り）を解消。
    - 末尾改行なしファイルでの `yy`→`p`/`P` 行結合・`dd` 最終行残留・空行 `x` 改行削除・ドットリピート `.` の `current_insert_cmd` リークを修正。
    - OS クリップボード貼付（`get_clipboard_text`）の `.fetch()` 漏れと Windows CRLF 生 `\r` 混入を修正。
    - 罫線モードの `Alt+上下` 描画復活、`:align` 複数セル縦罫線破壊修正、`Shift+矢印` コマンドライン貫通防止、`:trim?` 乗っ取り・`:2,4trim zenkaku`・`:r!cmd`（スペースなし）パース・`:config` 罫線強制 ON 解消・`:recover` 変更状態付与・TUI 上部桁ルーラー 1 桁ズレ・`invisibles.tab` 初期化および Read-Only 保護抜け（`:sort`/`:trim`/`:r!`/`:%!`/`F6`貼付）を一括修正。
  - **GUI 操作性・フォーマット統一**:
    - ウィンドウ再起動ごとのサイズ膨張（`inner_rect` 保存統一）、サイドバー/Graph クリック時の未保存保護、Outline フォーカス解除、`:filer` 削除確認 `Esc` 動作、IME 同一フレーム `Preedit("")`→`Esc` 保護、入力直後の 1 フレーム遅延解消、Markdown ヘルプホイール逆同期、`F7` 末尾削除クランプを修正。
    - `cargo fmt --all` によりワークスペース全体のフォーマットを統一し、E2E 回帰テスト（`gui_manual_audit_e2e.rs`）7 件を追加。

---

## [1.1.1] - 2026-12-08

### Fixed
- **GUI `View -> Color Theme` サブメニューの描画位置・選択反映修正 (`vivivi-gui`)**:
  - `Color Theme ▶` をカスタムサブメニューとして親メニューの右横に描画し、外側クリック判定にサブメニュー矩形を含めることで、確実にカラーテーマを切り替えられるよう修正。
- **矩形選択一括編集（`Ctrl-V` / `Ctrl-Q` + `I` / `A`）の複数行反映バグ修正 (`vivivi-vi`)**:
  - `<Esc>` 確定時に `feed_char` 側で先に `ViMode::Normal` へ遷移していたため `finish_block_insert` がスキップされていた不具合を解消し、選択した全行へ確実に一括挿入されるよう修正。
- **2ペインファイラー（`:filer`）の `d` キー削除確認ダイアログ実装 (`vivivi-app`, `vivivi-gui`)**:
  - `d` / `Delete` / `x` 押下時に即時削除せず削除確認ダイアログ（`y`/`Enter` で実行、`n`/`Esc` でキャンセル、GUI 確認ウィンドウ付き）を表示するよう修正。
- **`:cnext` / `:cprev` ジャンプ時のプレビュー閉鎖・スクロール追従修正 (`vivivi-app`)**:
  - Grep 結果の巡回ジャンプ時に Grep プレビューを自動で閉じ、ジャンプ先行へスクロールおよびアクティブウィンドウ状態を同期するよう修正。

---

## [1.1.0] - 2026-12-08

### Added
- **GUI メニューバーの `Alt` キー操作 ＆ OS ファイル/フォルダ選択ダイアログ (`vivivi-gui`)**:
  - Windows アプリ標準の `Alt` 単押しによるメニューバーフォーカス、アクセスキー（`Alt+F/E/V/W/T/H`）、および矢印キー（または `h/j/k/l`）・`Enter`・`Esc` によるメニューキーボード操作を実装。
  - `rfd` クレートを導入し、`File` メニューへ `Open File... (:e)` および `Open Folder...`（OS ネイティブダイアログ）を追加。
- **OnePointTips・操作ヒントダイアログ (`vivivi-app`, `vivivi-gui`)**:
  - 組み込み 20 選の操作ヒント（`tips.rs`）、`:tips` / `:onepoint` コマンド、`Help -> OnePointTips...` メニュー、および起動時表示設定（`appearance.gui.show_tips_on_startup`）を実装。
- **印刷・日本語フォント埋め込み PDF 出力・OS 印刷ダイアログ連携の本格強化 (`vivivi-app`, `vivivi-gui`)**:
  - 用紙サイズ（`A4`/`B5`/`Letter`）・向き（縦/横）・余白（狭め/標準/広め）・ヘッダー/フッター・行番号・カラー構文ハイライト付き印刷 HTML 生成エンジン（`print_engine.rs`）を追加。
  - Edge / Chrome ヘッドレス連携による日本語フォント埋め込み PDF 出力（フォールバック付き）、OS ネイティブ印刷ダイアログ起動ボタン、および `File -> Print Preview...` を追加。
- **超大容量ファイル（100MB〜1GB超）向け `memmap2` 高速閲覧モード Lv.2.5 (`vivivi-core`, `vivivi-app`)**:
  - `MappedFileBuffer`（`mmap_buffer.rs`）を追加し、100 MB 超のファイルを開いた際に全量メモリ展開を行わず `memmap2` ＋改行バイト索引によるオンデマンド行デコード（自動 Read-Only・`[LargeFile/mmap]`）で即時表示する仕組みを実装。

### Fixed
- **GUI メニュー操作時のカーソル形状・幅・クリック動作修正 (`vivivi-gui`)**:
  - メニュー展開中のマウスカーソルがエディタ領域上で I ビームに切り替わる不具合を修正し、矢印（`Default`）で統一。
  - ポップアップメニューの固定幅（`ui.set_width`）適用、および外側クリック判定時の `egui::Context` ネストロックによるデッドロックを解消。
- **64KB 超 UTF-8 ファイルの文字コード誤判定修正 (`vivivi-core`)**:
  - `detect_encoding()` の 64KB サンプリング境界で日本語マルチバイト文字が分断された際、`Utf8Error::error_len().is_none()` を考慮して正当な UTF-8 として判定するよう修正。

---

## [1.0.3] - 2026-12-04

### Changed / Refactored
- **大規模モジュール分割リファクタリング ＆ 保守性向上 (`vivivi-gui`, `vivivi-app`, `vivivi-modes`)**:
  - GUI モーダル描画 (`modals.rs`) を責務別に 4 分割（`modals/{mod.rs, help_preview.rs, history_filer.rs, lsp_cmd.rs}`）。
  - GUI エディタペイン描画 (`canvas/editor_pane.rs`) を引数オブジェクト（`PaneRenderParams`, `PaneGeometry`, `PaneRenderState`, `LineScratchBuffers`, `LineCellRenderContext`）と機能別ヘルパーへ整理し、`canvas/`（`csv_grid.rs`, `cursor.rs`, `minimap.rs` 含む）およびワークスペース全体の `#[allow(clippy::too_many_arguments)]` を 0 件へ解消。
  - GUI 公開 API 統合テスト (`gui_api.rs`) を機能別の 3 ファイル（`gui_api.rs`, `gui_settings_and_sidebar.rs`, `gui_modals_and_parity.rs`）へ分割（全 39 テスト維持）。
  - TUI ツールコマンド処理 (`ex/tools.rs`) を 4 モジュール（`tools/{mod.rs, lsp_and_ast.rs, diff_and_grep.rs, views_and_meta.rs}`）へ分割。
  - Tree-sitter 構文解析エンジン (`treesitter.rs`) を `treesitter/{mod.rs, highlight.rs}` へ 2 分割（公開 API 完全互換維持）。
- **安全性・RustDoc・改行コードポリシーの改善 (`vivivi-app`, `vivivi-gui`, `vivivi-modes`)**:
  - `renumber.rs` / `todo.rs` の静的正規表現コンパイルから `.unwrap()` / `.expect()` を排除し、`LazyLock<Option<Regex>>` へ安全化。
  - `cargo doc --workspace --no-deps --document-private-items` のリンク警告 3 件を解消し、`theme.rs` / `keisen/mod.rs` / `window_state.rs` の公開要素 RustDoc（`///`）と 11 ファイルのモジュールヘッダ（`//!`）を補完（公開要素網羅率 100.0%）。
  - `.gitattributes` を新規追加し、改行コードポリシー（LF 統一、`*.bat`/`*.cmd`/`*.ps1` のみ CRLF）を固定。

---

## [1.0.2] - 2026-12-04

### Added / Fixed
- **印刷プレビュー操作・横幅サイズ指定対応 (`vivivi-app`, `vivivi-gui`)**:
  - GUI 印刷プレビューモーダルで `p`/`P`（PDF出力）、`j`/`k`/`d`/`u`/`g`/`G` スクロール、および `ScrollArea` 双方向同期が動作するよう修正。
  - `:preview [幅]` / `:print [幅]`、`-`/`+` キー、および GUI 横幅設定 UI（`-10`/`+10`/数値入力/プリセット `80〜200`）で横幅を 40〜240 桁で指定可能にし、横スクロールと PDF 出力へ即時反映。
- **GUI モーダル・入力・描画連携バグの一括修正 (`vivivi-app`, `vivivi-gui`, `vivivi-modes`)**:
  - 外部コマンド実行 (`:cmd`) やプレビュー横幅入力欄での毎フレーム `surrender_focus` による入力不能を解消。
  - Hex モードのキー二重発火・スクロール Y 座標二重加算を修正し、Hex/ASCII 双方向カーソル枠と自動追従を実装。
  - 2ペインファイラー (`:filer`) の操作キー・クリック/ダブルクリック・`[✓]` 選択表示・スクロール追従、履歴モーダル (`F6`/`F7`) の貼付/E37 保護、`F1`/`F6`/`F7` トグル開閉を実装。
  - 可視化グラフ (`:graph`)・LSP ホバー・LSP 診断パネルの背後突き抜け遮断、および GUI サイドバーと `show_outline` / `outline_focus` 同期を修正。
  - `:set` 設定と設定ダイアログ（`Ctrl+,`/メニュー）の事前同期、テーマ適用キャンセル時の `egui` 配色復元、Insert 中の `Ctrl+,` Zen-Coding 優先、Read-Only 保護＆`Ctrl+X` 二重発火防止、未割当 `Ctrl`/`Alt` 文字挿入防止、`expand_tab` / `match_paren` / `ruler` / `invisibles.tab` / `keymap.preset` UI 連携を修正。
  - 折りたたみクリック・物理カーソル座標、GUI コマンドラインカーソル＆IME 候補座標、`:set list` タブ展開位置マッピング、GUI CSV セルクリック/選択、`:set nonu` ルーラー重なり、TUI `:set wrap` 継続行インデント、ステータスバー情報（TUI `[REC]` / GUI Hex・LSP・言語名・`%`）、大容量時ミニマップ構築抑制を修正。

---

## [1.0.1] - 2026-12-03

### Fixed / Added
- **テキスト変換・行編集 Ex コマンドの範囲選択バグ修正と行範囲プレフィックス対応 (`vivivi-app`)**:
  - ビジュアル選択（`v` / `V` / `Ctrl-v` / `Ctrl-q` / GUI マウス選択）から `:` でコマンドラインへ遷移した際に選択範囲が失われてバッファ全体へ適用されていた不具合を修正（`App::last_visual_mode` の保持と `get_target_line_range()` 修正）。
  - 文字変換系（`:zenkaku`, `:hankaku`, `:hiragana`, `:katakana`, `:hankata`, `:zenkata`, `:toupper`, `:tolower`）において、文字選択（`v`）・矩形選択（`Ctrl-v`/`Ctrl-q`）・行選択（`V`）それぞれの選択単位で変換できるよう `convert_text_in_range()` を実装。
  - Vim 風の行範囲プレフィックス（`:2,5zenkaku`, `:10,20insbeg // `, `:.,$insend ;`, `:'<,'>zenkaku`, `:%zenkaku`, `:2,5align =`, `:2,5renumber` 等）に統一対応。
  - `:insbeg // ` や `:insbeg - ` のように挿入文字列の末尾に空白を含む場合、`trim()` で末尾空白が欠落していた不具合を修正。
  - 文字変換および行頭行末挿入・アライン・リナンバに対して読み込み専用モード（Read-Only）保護を追加。

---

## [1.0.0] - 2026-12-03

### 🎉 Official Stable Release (v1.0.0)
- **β版から正式版（`v1.0.0`）への昇格**:
  - OpenViVi / ViVi 3・4 の中核機能（GapBuffer、永続 Undo、罫線保護編集、GUI 表形式グリッド付き CSV/TSV、Migemo 日本語検索、BOX 計算、Hex バイナリ編集、2ペインファイラー、`vivicrsh.out` 集約クラッシュダンプ、読み込み専用モード、上部桁ルーラー）およびモダン拡張（Tree-sitter 18 言語、LSP クライアント、Lv.2 大容量軽量モード、TUI/GUI Markdown プレビュー、自己更新 `moult-update`）の統合完了をもって正式版をリリース。
- **GitHub Actions 自動リリースパイプライン構築 (`.github/workflows/release.yml`)**:
  - `v*` タグ Push（および手動 `workflow_dispatch`）をトリガーに、フォーマット・Clippy・全テストを実行した上で Windows x86_64 リリースバイナリ（`vivivi.exe` / `vivivi-gui.exe`）とオフラインヘルプを同梱したポータブル zip（`vivivi-<ver>-windows-x86_64.zip`）および SHA-256 チェックサム（`.sha256`）を自動生成し、GitHub Releases へ自動公開。
  - `moult-update`（`:checkupdate` / `:update` / `:restart`）による自己更新サイクルと完全連携。

---

## [0.9.28-beta] - 2026-12-03

### Added / Changed / Fixed
- **上部桁ルーラー（Column Ruler）の常時表示・切替対応 (`vivivi-app`, `vivivi-gui`)**:
  - 通常テキストモードでもエディタ最上部に `----+----1----+----2...` の桁目盛りを横スクロール連動で表示し、現在カーソル表示桁の黄色ハイライトと左ガター欄への現在桁番号表示を TUI / GUI 双方に実装。
  - `config.toml` の `appearance.ruler`（既定 `true`）、Ex コマンド（`:set ruler` / `:set noruler` / `:se ru` / `:se noru` / `:se ru!` / `:se ru?`）、および GUI の `View -> Column Ruler` メニューに対応。
- **読み込み専用モード（Read-Only Mode）の実装 (`vivivi-app`, `vivivi-gui`)**:
  - CLI オプション `-R` / `--readonly`、Ex コマンド `:view [file]` / `:set ro` / `:set noro`、および OS の読み取り専用ファイル属性の自動検知に対応。
  - エディタ上部に目立つ `🔒 READ-ONLY` 警告バナー（GUI 版はワンクリック `🔓 編集を許可` ボタン付き）、ステータスバーへの `🔒 [RO]` バッジ、タブ名先頭の `🔒` 表示を実装。
  - Read-Only 中は挿入・置換・削除・貼付・Undo/Redo・通常 `:w` をガードし、移動・検索・ヤンクのみ許可（強制上書きは `:w!` / `:wq!`）。
- **編集中バッファの Markdown 簡易プレビュー（`:mdpreview` / `:mdp`）(`vivivi-app`, `vivivi-gui`)**:
  - ヘルプ用 Markdown プレビュー描画機構（TUI / GUI 共通）を再利用し、編集中の `.md` バッファを即座にプレビュー確認可能（GUI の `View -> Markdown Preview` メニューにも対応）。
- **日英ドキュメント ＆ オフラインヘルプ同期 (`docs/`, `doc/help/`)**:
  - `USER_GUIDE.md`, `SETTINGS_DESIGN.md`, `TODO.md`, `doc/help/basic.md` を最新仕様へ同期。

---

## [0.9.27-beta] - 2026-12-03

### Added / Changed / Fixed
- **Lv.2 大容量軽量モード（LargeFile Mode）の実装 (`vivivi-app`, `vivivi-modes`, `vivivi-gui`)**:
  - サイズ 5 MB 超または 50,000 行超のファイルで自動有効化し、ステータスバー（TUI / GUI）に `[LargeFile]` バッジを表示（`:largemode` / `:large` で手動トグル可能）。
  - MiniMap 描画・全行スキャン、Tree-sitter 構文木パース、LSP 全量同期、ChangeTracker ガター追跡、アウトライン全行解析、クラッシュダンプ全本文コピーを自動抑制し、可視行のみの軽量ハイライトへフォールバック。
  - CSV/TSV 列幅計算を先頭 1,000 行サンプリング＋編集行・可視行のみの差分拡張（`update_widths_for_lines`）へ切替。
- **クラッシュダンプ集約保存（`vivicrsh.out` 形式）の実装 (`vivivi-app`, `vivivi-gui`)**:
  - 異常終了時にオープン中の全未保存タブを ViVi 4 互換の `■ <パスまたは[無名]>` ヘッダー＋タブインデント形式で `%USERPROFILE%\.vivivi\logs\vivicrsh.out` へ自動退避（`:crashdump` 手動実行および復元パーサー `parse_crash_dump` 対応）。
- **ヘルプビューアの Markdown プレビュー表示 ＆ トグル対応 (`vivivi-app`, `vivivi-gui`)**:
  - 外部依存ゼロの共通軽量 Markdown パーサー（`markdown.rs`）を新設し、TUI 版（見出し装飾・Unicode 罫線テーブル・コード枠）および GUI 版（見出し・ストライプテーブル・コード背景・切替ボタン）の双方で Markdown プレビューに対応（`m` キーで生 Markdown と即切替）。
- **矩形ビジュアル選択（`Ctrl+V` / `Ctrl+Q`）および TUI 起動時カーソル形状・ペースト安全性改善 (`vivivi-gui`, `vivivi-app`)**:
  - GUI 版で Windows 環境の `Event::Paste`＋`Event::Key(Ctrl+V)` 同時受信による `VisualBlock` 二重トグルバグを修正。
  - Windows 端末での `Ctrl+V` 競合対策として `Ctrl+Q` 矩形選択エイリアスを追加し、TUI 版に `EnableBracketedPaste` 導入と初回描画後 `SetCursorStyle` 送信（起動時 I ビーム残留バグ修正）を実装。
- **ワークスペーススキル日本語化 ＆ 日英ドキュメント同期 (`.agents/skills/`, `docs/`, `doc/help/`)**:
  - 全自作スキルの説明文を日本語化し、`ARCHITECTURE.md` / `SPECIFICATION.md` / `USER_GUIDE.md` / `TODO.md` / `doc/help/` を最新実装へ同期。

---

## [0.9.26-beta] - 2026-12-01

### Added / Changed / Fixed
- **GUI インライン CSV/TSV モードの ViVi 4 風表形式グリッド表示（案A）(`vivivi-gui`, `vivivi-modes`, `vivivi-app`)**:
  - `vivivi-modes::csv` にグリッド列レイアウト計算（`column_layouts` / `grid_cells_for_line`）および数値セル判定（`is_numeric_cell`）を追加。
  - GUI エディタキャンバスに専用モジュール（`csv_grid.rs`）を導入し、CSV/TSV モード有効時に上部桁ルーラー、交互行ゼブラ背景（ライト／ダークテーマ自動適応）、縦横グリッド罫線（カンマ非表示）、数値セル右寄せ・文字列左寄せを描画（カーソル行は既存どおり生テキストで編集可能）。
  - ファイルオープン時・`:csv` / `:tsv` トグル時・バッファ編集時に列幅および区切り文字を自動再計算するよう修正（`refresh_csv_widths` / `sync_csv_widths_if_dirty`）。

---

## [0.9.25-beta] - 2026-11-27

### Added / Changed / Fixed
- **GUI マウス選択・コピー／切り取り操作の拡充と安全性向上 (`vivivi-gui`)**:
  - `egui::Event::Copy` / `Event::Cut` を処理し、`Ctrl+C` / `Ctrl+X` による OS クリップボードへのコピー／切り取りに対応（未選択時の `Ctrl+C` による誤終了を防止）。
  - エディタキャンバスの右クリックコンテキストメニュー（コピー／切り取り／貼り付け／すべて選択）、ダブルクリックによる単語選択、トリプルクリックによる行選択、ドラッグ中の上下端自動スクロールを実装。
  - ヘルプ・プレビュー・LSPホバー等のモーダル内テキストを結合表示へ変更し、複数行をまたいだドラッグ選択・コピーに対応。
- **GUI 検索ハイライト描画の改善 (`vivivi-gui`)**:
  - 検索一致箇所のハイライト矩形の角丸（`2.0` → `0.0`）を撤廃し、隙間なくフラットな矩形で描画されるよう修正。

---

## [0.9.24-beta] - 2026-11-26

### Added / Changed / Fixed
- **TUI 描画の同期出力対応 & アイドル時再描画スキップ (`vivivi-app`)**:
  - `crossterm::terminal::BeginSynchronizedUpdate` / `EndSynchronizedUpdate`（DEC モード 2026）を導入し、スクロール時のフレーム途中描画による画面上部のチラつきを防止（パニックフックおよび終了復元にも `EndSynchronizedUpdate` を組み込み）。
  - `needs_redraw` フラグによるオンデマンド再描画（アイドル時の 50ms 毎無条件再描画を停止）および連続キー入力のバッチ消化（1 フレーム最大 8 件）を実装。
- **GUI エディタキャンバスのマウスドラッグ選択 & Shift+クリック範囲選択対応 (`vivivi-gui`)**:
  - 左ボタンドラッグによるリアルタイムのテキスト範囲選択（`ViMode::Visual` 自動移行）、単一クリックによる選択解除、`Shift+クリック` による選択範囲拡張を実装し、統合テスト（`test_gui_mouse_drag_and_shift_click_selection`）を追加。
- **日英ドキュメント同期 (`docs/`, `README*.md`)**:
  - `USER_GUIDE.md`, `README.md`, `README_JA.md`, `CHANGELOG.md` を最新仕様・バージョンへ同期。

---

## [0.9.23-beta] - 2026-11-26

### Added / Changed / Fixed
- **Tree-sitter 構文木ハイライト 全 18 言語対応 & 差分インクリメンタルパース (`vivivi-modes`, `vivivi-app`)**:
  - Rust のみだった Tree-sitter 対応を一気に **18 言語**（Rust, C/C++, Python, JS/TS, JSON, Markdown, SQL, PL/SQL, Java, HTML, Bash, Go, Ruby, TOML, PowerShell, YAML, XML, Windows Batch）へ拡充。
  - 前回パース済みテキストとの前後差分を自動検出して `edit()` を適用する `TreeSitterEngine::parse_incremental()` を実装し、`sync_treesitter_if_dirty()` / `update_treesitter()` へ接続。
- **Hosts / Cron ファイル構文強調対応 (`vivivi-modes`, `vivivi-app`)**:
  - `SyntaxLang::Hosts`（`hosts`, `*.hosts`）および `SyntaxLang::Cron`（`crontab`, `crontab.*`, `*.cron`, `*.crontab`, `/etc/cron.d/*`）を追加し、専用トークナイザー・ステータスバー表示・`:set ft=hosts` / `:set ft=cron` に対応（構文強調 全 20 言語）。
- **LSP クライアント本格接続 (`vivivi-modes`, `vivivi-app`, `vivivi-gui`)**:
  - 編集時の `textDocument/didChange` 自動同期（`sync_lsp_if_dirty`）、`:lsp comp`（TUI）および `Tools -> LSP Completion`（GUI）によるコード補完候補プレビュー、`loc.uri` 変換による別ファイルへの定義ジャンプ、および全主要言語の `languageId`・自動起動サーバーマッピング（`jdtls`, `solargraph`, `bash-language-server`, `vscode-*-language-server`, `yaml-language-server`, `taplo` 等）を実装。
- **アウトライン解析の多言語化 & `:set ft=` 補完 (`vivivi-modes`, `vivivi-app`)**:
  - `Go`, `Ruby`, `SQL/PL/SQL`, `PowerShell`, `Bash`, `TOML`, `YAML`, `HTML` の専用アウトラインパーサーを追加。
  - `:set ft=` に `java`, `plsql` 等の抜け漏れを補完し、切替時の `reinit_treesitter()` 即時再初期化を接続。
- **ドキュメント日英同期 (`docs/`)**:
  - `TODO.md`, `USER_GUIDE.md`, `SPECIFICATION.md`, `ARCHITECTURE.md` の最新化および不備・矛盾の訂正を実施。

---

## [0.9.22-beta] - 2026-11-20

### Added / Changed / Fixed
- **プロジェクト全体検査・堅牢化・設定同期・ドキュメント完全同期 (`vivivi-vi`, `vivivi-modes`, `moult-update`, `vivivi-app`, `vivivi-gui`, `docs/`, `doc/help/`)**:
  - **パニック・オーバーフロー排除**: `CommandParser` のカウント入力蓄積に飽和演算（`saturating_mul` / `saturating_add`）を導入し巨大数値入力時のオーバーフローを防止。`renumber_lines` のステップ加算飽和化、`LspClient::spawn` の子プロセス stdio 取得の `io::Result` 伝播化、`FilerPane::refresh` の `if let Some(parent)` 安全化、`moult-update` 等の `Mutex::lock()` ポイズニング回復（`unwrap_or_else(|e| e.into_inner())`）を実施。
  - **CLIフラグ対応 & GUI/TUI設定パリティ強化**: `vivivi` / `vivivi-gui` に `--version` (`-V`, `-v`) および `--help` (`-h`) フラグを追加。`App::apply_config` での `active_theme` 同期、TUI 設定モーダルでの `ignorecase` / `smartcase` エンジン即時同期、および GUI/TUI 設定画面への `trim_on_save`（保存時末尾空白削除）トグル追加と Zen-Coding ショートカット表記補正を実施。
  - **日英ドキュメント・内蔵ヘルプ同期**: `SPECIFICATION.md`、`USER_GUIDE.md`、`TODO.md`、`TEST_REPORT.md`、`doc/help/{clipboard,vivi_cmd}.md` のスキーマ表記・ダイアログ寸法・章番号・テーブル整列を最新実装へ完全同期。
- **GUI ミニマップ・画面分割スクロール・サイドバースクロール改善 (`vivivi-gui`)**:
  - ミニマップの最終行・高さ比例計算およびドラッグ/クリック遷移の同期ズレを修正。
  - 画面分割（`:split` / `:vsplit`）時の複数ペイン描画・マウスホイール独立スクロール（ホバー/アクティブペイン判定）を改善。
  - 左サイドバー（Files / Outline）に専用独立スクロール領域（`ScrollArea` + ホイール遮断）を導入し、エディタ本体へのスクロール漏洩を解消。
- **`:version` / `:ver` コマンド追加 & GUI カーソル形状・角丸カスタマイズ (`vivivi-app`, `vivivi-gui`)**:
  - Ex コマンド `:version` / `:ver` を追加し、クレートバージョン・構成・ビルド情報を表示可能に。
  - `CursorShape`（`auto` / `block` / `beam` / `underline`）および `cursor_corner_radius`（既定 `0.0px` で完全直角）を導入。Preferences ダイアログおよび `:set cursor_shape=` / `:set cursor_radius=` に対応。
- **大規模モジュールの分割リファクタリング (`vivivi-gui`, `vivivi-app`)**:
  - `canvas.rs` -> `canvas/`、`panels.rs` -> `panels/`、`settings_dialog.rs` -> `settings_dialog/`、`ex/settings.rs` -> `ex/settings/`、`tui/event/mod.rs`（`modals.rs`, `hex.rs` 分離）、`tui/app/mod.rs` 細分化を実施し、1,000行超の肥大化を解消。
- **ドキュメント・RustDoc 最新化 (`docs/`, `README*.md`, `doc/help/`, `crates/`)**:
  - `docs/{ja,en}/` 全般・`doc/help/`・`README.md` / `README_JA.md`・コード内 RustDoc / コメントを最新アーキテクチャおよび実測結果に合わせて更新。

---

## [0.9.21-beta] - 2026-11-13

### Added / Improved
- **GUI サイドバーの Zed 風階層ツリー化 & シングルクリック操作対応 (`vivivi-gui`)**:
  - `AsyncFileTree` にディレクトリ単位の展開・折りたたみ状態管理と非同期子ノード走査を導入し、インデント縦ガイド線付きの階層ツリー表示に対応。
  - Files / Outline 双方で全幅ヒットボックス・ホバー行ハイライト・行全体での `PointingHand` カーソル表示・シングルクリックでのファイルオープン／シンボルジャンプを実装。
- **GUI 設定画面 (Preferences) のレイアウト・折り返し改善 (`vivivi-gui`)**:
  - 設定ウィンドウ幅・高さ（`920x640`）および左カテゴリペイン幅（`236px`）を拡大し、設定項目名・カテゴリ名・Keymap 列への単一行表示制御（`TextWrapMode::Extend`）と Appearance グループ枠幅統一を適用。
- **GUI / TUI パリティ強化 & 機能改善 (`vivivi-app`, `vivivi-gui`, `vivivi-modes`, `vivivi-vi`)**:
  - GUI・TUI 共通のパニックログ自動保存フック（`%USERPROFILE%\.vivivi\logs\`）を追加。
  - `:cmd` / `:cmdexec` 外部コマンド実行モーダル、GUI ワードラップ（`:set wrap`）描画追従、`:outline` / `F8` と GUI サイドバー連動、ヘルプビューア幅 2 倍化に対応。
  - Tree-sitter AST ハイライトの色位置ズレ・コメント/リテラル複合ノード欠落修正、`:s` 置換件数表示バグ修正、`:sort` コマンド実装を統合。
- **開発・検証運用改善**:
  - 互換範囲内の依存クレート整理を実施し、`rust-verification` スキルの標準並列数を `-j 4` に調整。

---

## [0.9.20-beta] - 2026-11-12

### Fixed
- **ガター変更追跡の LCS Diff 化 & GUI ビルド警告解消 (`vivivi-modes`, `vivivi-app`, `vivivi-gui`)**:
  - `ChangeTracker` をインデックス比較から LCS 差分エンジン（`diff_slices`）連携＆キャッシュ方式へ刷新し、行挿入・削除時の後続行誤判定を修正。
  - TUI / GUI 描画前の Diff キャッシュ更新連携および `Stroke::new` の警告を解消。

---

## [0.9.19-beta] - 2026-11-11

### Added / Fixed
- **GUI メニュー刷新・SmartCase 検索連動・各種描画不具合修正 (`vivivi-gui`, `vivivi-vi`)**:
  - GUI メニューのショートカット右寄せ・チェック状態同期、SmartCase / IgnoreCase の完全連動、ヘルプ表示時のホイール突き抜け遮断、テーマ・ホバー・ミニマップのフレーム同期修正を実施。

---

## [0.9.18-beta] - 2026-11-11

### Added / Improved
- **コマンドライン（`:`）および検索（`/`・`?`）履歴の上下選択機能 (`vivivi-vi`, `vivivi-app`, `vivivi-gui`)**:
  - `CommandParser` に Exコマンド用履歴（`ex_history`）と検索パターン用履歴（`search_history`）を独立して最大 100 件保持する機構を実装（重複排除・最新順ソート対応）。
  - コマンドラインモード中に `↑` / `↓` キー（または `Ctrl+P` / `Ctrl+N`）で過去に入力したコマンドや検索語を遡って呼び出し可能に強化。
  - 途中まで入力した文字列（例: `:set`）がある状態で `↑` を押した際の前方一致プレフィックス絞り込み巡回、および最下段まで戻った際の入力途中ドラフト文字列への自動復帰に対応。
  - GUI 版（`vivivi-gui`）において、メニューやサイドバー操作後に `egui` のウィジェットフォーカス移動に矢印キーが奪われないよう自動フォーカス解放ガードを追加。

---

## [0.9.17-beta] - 2026-11-11

### Added / Improved
- **GUI (`vivivi-gui`) における Phase 5 / 6 機能の完全パリティ統合**:
  - `ViviviGuiApp::update()` ループ内で `poll_lsp()` を毎フレーム駆動し、LSP 非同期通知・レスポンスの自動反映を実現。
  - GUI エディタキャンバス（`canvas.rs`）に Tree-sitter AST トークンの多層レイヤリングハイライトを接続。
  - メニューバーに `Tools` メニュー（Hex Mode、LSP Start/Stop/Hover/Goto Definition/Diagnostics、Tree-sitter Smart Select Expand/Shrink/AST View、行トリム）を新設し、ステータスバーに `[HEX]` / `[LSP E:x W:y]` バッジを追加。
  - `LSP Hover (K)` フローティングウィンドウおよびクリックジャンプ対応の `LSP Diagnostics (:lsp diag)` パネルを追加。
- **RustDoc 警告ゼロ化 & Doc-test (`# Examples`) 全面拡充**:
  - `vivivi-app` の intra-doc link 警告を解消し、`cargo doc --workspace --no-deps` の警告 0 件を達成。
  - `vivivi-modes`（`hex`, `treesitter`, `lsp`）および `moult-update` の公開 API に実行可能な `# Examples` (Doc-test) を追加。
- **テストコード分離規約の徹底 & 統合テスト拡充**:
  - `moult-update` の公開 API テストを `crates/moult-update/tests/update_api.rs` へ分離配置。
  - `vivivi-gui/tests/gui_api.rs` に Hex Editor / LSP / Tree-sitter の GUI 統合テストを追加。
- **オフラインヘルプ (`doc/help/*`) & 全ドキュメント総点検・最新化**:
  - `:help` 用の内蔵ヘルプ（`index.md`, `tools.md`, `syntax.md`, `basic.md`）に Phase 5 / 6 の全機能を網羅。
  - `scripts/align_table.py` のエスケープパイプ（`\|`）分割バグを修正し、プロジェクト内の全 Markdown テーブルを垂直再整列。
  - `benches/README.md`, `ARCHITECTURE.md`, `TODO.md`, `TEST_REPORT.md`, `FOOTPRINTS.md` のリンク切れ修正および 6 クレート構成への完全同期。

---

## [0.9.16-beta] - 2026-11-11

### Added / Improved
- **単体機能の実行可能サンプルコード整備 (`examples/`, Phase 5)**:
  - `examples/gap_buffer_demo.rs`: `GapBuffer` の局所編集と物理メモリ・ギャップ移動のリアルタイム可視化デモ。
  - `examples/keisen_combine.rs`: Unicode 罫線十字・T字・角自動結合ミニツール。
  - `examples/inline_csv_align.rs`: RFC 4180 CSV/TSV のインライン即時整列 CLI ツール。
  - `examples/dabbrev_runner.rs`: 動的単語補完（dabbrev）単体動作検証ランナー。
- **バイナリモード / Hex Editor 統合 (`vivivi-modes::hex`, ViVi 3 / ViVi 4 準拠)**:
  - 16バイト/行単位のアドレスオフセット、16進ダンプ列、印字可能ASCII文字列の3列同期グリッド表示。
  - `:hex`, `:binary`, `:text` Exコマンド、`Tab` ペイン切替、上位/下位ニブル直接編集、ASCII直接置換、Undo/Redo、バイト検索を TUI および GUI の双方へ統合。
- **LSP (Language Server Protocol) クライアント統合 (`vivivi-modes::lsp`, Phase 6)**:
  - LSP v3.17 準拠の JSON-RPC 2.0 / `Content-Length` 非同期 stdio 通信クライアントを実装。
  - 外部言語サーバー（`rust-analyzer`, `clangd`, `pylsp` 等）との連携、リアルタイム診断（`:lsp diag`）、ホバー表示（`K` / `:lsp hover`）、定義元ジャンプ（`gd` / `:lsp def`）を TUI / GUI に統合。
- **Tree-sitter 構文木ハイライト & スマート選択統合 (`vivivi-modes::treesitter`, Phase 5)**:
  - `tree-sitter` (0.24) および `tree-sitter-rust` (0.23) による抽象構文木（AST）解析とインクリメンタルパース（`edit` API）を統合。
  - エディタ描画（TUI `editor.rs` / GUI `canvas.rs`）における AST 多層レイヤリングハイライト連携。
  - 構文木ノード階層に沿ったスマート選択拡大・縮小（`Alt+Up` / `Alt+Down`, `:smartselect [expand|shrink]`）および AST S式プレビュー（`:ast`）を実装。

---

## [0.9.15-beta] - 2026-11-09

### Added / Improved
- **公式アプリアイコン選定・配備・ネイティブ組み込み (`assets/icons/`)**:
  - **デザイン策定**: Tokyo Night Colors（ネオンシアン `#7dcfff`、パープル `#bb9af7`、サンセットオレンジ `#ff9e64`）を基調とした「アシンメトリック・ネオンレイヤー（Neo-Triple V）」を公式アイコンに採用。
  - **アセット完備**: 原寸マスター `icon.png` (1024x1024)、全8解像度単体PNG (16x16〜512x512)、Windowsマルチサイズ `icon.ico` (16〜256px内包)、およびゼロコスト描画用 raw RGBA `icon_256.rgba` を `assets/icons/` 配下に配備。
  - **デスクトップ GUI ネイティブ適用 (`crates/vivivi-gui`)**: `include_bytes!` で raw RGBA を静的埋め込み、`egui::ViewportBuilder::with_icon` によりウィンドウタイトルバーおよびタスクバーアイコンをネイティブ適用。
  - **Windows PE リソース組み込み (`crates/vivivi-gui/build.rs`, `winres`)**: `icon.ico` を Windows 実行ファイルへ静的埋め込み、エクスプローラー一覧やデスクトップショートカットで美麗なアイコンを表示。
- **汎用独立自己更新エンジン `moult-update` (`crates/moult-update/`, Phase 5)**:
  - **完全独立クレート設計**: `vivivi` 固有のロジックに依存しない汎用自己更新ライブラリとして新設。ボスの他の自作 Rust アプリ（CLI/GUI/TUI）でも `Cargo.toml` から1行で即座に再利用可能。
  - **軽量非同期照会 & キャッシュ**: tokio不要の超軽量同期HTTPクライアント `ureq` を専用ワーカースレッドで駆動。GitHub Releases API 照会、24時間TTLローカルキャッシュ（未認証レートリミット保護）、および `semver` 規格によるバージョン判定。
  - **ストリーミングダウンロード & 改ざん検証**: SHA-256 チェックサムのストリーミング照合、Zip Slip 脆弱性保護付きの安全な ZIP アーカイブ自動解凍。
  - **Windows インプレース・リネーム＆スワップ機構**: 実行中バイナリの OS ファイルロックを回避するため、自身を `.old` にリネーム ➔ 新バイナリ配置 ➔ 子プロセス起動（引数引き継ぎ） ➔ 自身を正常終了する脱皮（moult）型スワップを実現。
  - **モック＆テストスイート完備**: 外部ネットワークに依存しないダミーアセット生成エンジン（`MockReleaseBuilder`）と、照会・ダウンロード・スワップ・クリーンアップの一連のライフサイクルを検証する単体テストを完備。
- **GUI版 & TUI版への `moult-update` 完全統合とペアバイナリ一括同期**:
  - **起動時旧バイナリ自動消去 (`cleanup_old_binaries`)**: アプリ起動時（`main()` 冒頭）に前回の残存 `*.old` ファイルを自動検出・完全消去。
  - **GUI/TUI ペアバイナリ一括同期**: 配布 zip 内の `vivivi-gui.exe` (GUI) と `vivivi.exe` (TUI) を同時にスワップ配置し、開発環境内のGUI・TUIバージョン不整合を根本排除。
  - **TUI版 (`vivivi-app`)**: 起動時バックグラウンド照会、ステータスライン通知バッジ（`[⬆ v...利用可能]`, `[🔄 ...%]`, `[✨ ...準備完了]`）、および Ex コマンド（`:checkupdate`, `:update`, `:restart`）を実装。
  - **GUI版 (`vivivi-gui`)**: ステータスバー右端のインタラクティブピル、メニューバー「Help」連携、設定ダイアログ「General」タブでのワンストップ更新確認・進捗表示・再起動アクションを実装。

---

## [0.9.14-beta] - 2026-11-06

### Added / Improved
- **サイドバー・ファイルエクスプローラー非同期クラウド耐障害強化 (`async_tree.rs`, ViVi 4 / モダン拡張)**:
  - **ワーカースレッドによる完全非同期走査**: `std::thread::Builder` と `std::sync::mpsc` チャネルにより、OneDrive や SMB 共有の I/O 遅延があっても GUI スレッドを 1ms もフリーズさせないアーキテクチャを確立。
  - **2.0秒タイムアウト監視と耐障害 UI**: 応答が遅延した場合は自動で `Timeout` 状態へ遷移し、スピナー、警告バッジ、および「再試行」「親ディレクトリへ戻る」ボタンを表示。
  - **Windows リパースポイント / クラウドオンデマンド属性の安全検知**: `symlink_metadata` により、未ダウンロードの実体を強制ロードさせずにクラウドプレースホルダー（☁ アイコン）として安全に描画。
  - **ショートカット & Ex コマンド体系**: `Ctrl+e` によるエクスプローラー開閉トグル、および Ex コマンド `:tree`, `:Explore` を新設。
- **プロジェクト可視化グラフ (`visualize.rs`, ViVi 4 準拠)**:
  - **2D 力学モデル (Force-Directed Graph)**: クーロン斥力（ノード重なり防止）とバネ引力（階層エッジ）、中心重力、および摩擦減衰（Damping 0.85）による物理シミュレーションを構築。
  - **ファイルサイズ & 更新鮮度の可視化**: ファイルサイズの対数スケール半径（14px〜36px）と、更新日時の鮮度に応じた発光カラー（直近1時間はシアン、24時間はゴールド、1週間はブルー）、および拡張子別の外枠色分け。
  - **省電力ハイブリッド制御**: 全ノード運動エネルギー収束で物理演算をスリープさせ、アイドル時の CPU 使用率 0% を維持。
  - **インタラクション & ワンクリックオープン**: ノードのドラッグ・ピン留め、キャンバスのパン・ズームに対応し、ファイルノードをクリックすると即座にエディタで開き通常編集へシームレス復帰。
  - **コマンド & メニュー統合**: Ex コマンド `:visualize`, `:graph`、およびメニューバー「View」→「Visualize (Project Graph)」を追加。

---

## [0.9.13-beta] - 2026-11-06

### Added / Improved
- **性能測定ベンチマークスイート導入 (`benches/core_bench.rs`, `benches/modes_bench.rs`)**:
  - **Criterion.rs 統計的ベンチマーク基盤**: `criterion = "0.5"` を導入し、データ構造とキラー機能の極限性能を科学的・統計的に測定可能に。
  - **GapBuffer の O(1) 局所編集速度実証**: 10万文字テキスト中央での1,000文字連続タイピングにおいて、OpenViVi 由来の `GapBuffer`（約 362 µs）が標準 `String`（約 3.00 ms）に対して **約 8.3 倍高速** であることを実測・実証（`target/criterion/` に HTML & SVG グラフを出力）。
  - **キラー機能ベンチマーク配備**: `UndoMgr` 1,000回操作、文字コード早期判別、1,000行 CSV 列幅計算、Migemo ローマ字検索、Unicode 罫線自動結合、Trim 速度のシナリオを配備。
- **行トリミング・末尾空白一括削除 (`:trim`, ViVi 4 準拠)**:
  - **末尾空白トリミングモジュール新設 (`trim.rs`)**: 半角空白 (`' '`)、タブ (`'\t'`)、全角スペース (`'　'`, `\u{3000}`) をゼロコピーで高速トリミング。
  - **多彩な Ex コマンド体系**: `:trim`, `:%trim`, `:'<,'>trim`, `:[range]trim` および空白種別指定（`half`, `zenkaku`）。
  - **保存時自動トリミング連動**: `config.editing.trim_on_save` 設定および `:set trim` / `:set notrim` により、`:w` 保存直前に自動トリミングしてクリーンな状態でディスク永続化。
  - **完全な Undo トランザクション保証**: 複数行の一括トリムであっても単一 Undo ブロックに記録され、`u` キー1回で直前の状態に完全復元可能。
- **外部プロセス連携拡張 & 実行ダイアログ (`cmdExecDlg`, ViVi 4 準拠)**:
  - **コマンド出力読み込み挿入 (`:r !<cmd>`, `:read !<cmd>`)**: 外部コマンドの出力をカレント行の次行（または指定行）へ直接バッファに挿入・展開（Undo対応）。
  - **行範囲フィルター置換 (`:[range]!<cmd>`, `:'<,'>!<cmd>`)**: 指定行範囲や選択行をプロセスの標準入力へ流し込み、標準出力で一括置換。
  - **外部コマンド実行ダイアログ新設 (`cmdExecDlg` / `:cmdexec`, `:cmd`)**: TUI フローティングモーダルから対話的にコマンドを入力し、Tab キーで「1. 実行のみ」「2. バッファ挿入 (:r!)」「3. 選択行置換 (:[range]!)」を切り替えて即時実行・プレビュー可能。
- **テスト堅牢化・メモリ安全性向上**:
  - **クリップボード並行ヒープ破壊対策**: `MockClipboard` を新設し、テスト実行時の Windows API OLE競合（`STATUS_HEAP_CORRUPTION: 0xc0000374`）を根本解消。
  - **Box::leak メモリリーク排除**: `zenkaku_space` の型を `Cow<'static, str>` に移行し、コードベースから `Box::leak` を完全排除。
  - **実機環境ファイルアクセス分離**: テスト実行時の `%USERPROFILE%\.vivivi` 配下への読み書きをインメモリでサンドボックス化。
  - **TUI 設定画面キャンセル時ロールバック保証**: `Esc` / `q` で閉じた際に開く直前の設定へ完全復元する処理を統一。

---

## [0.9.12-beta] - 2026-11-02

### Added / Improved
- **GUI 設定ダイアログの操作性・レイアウト刷新 (`settings_dialog.rs`, `input.rs`, `canvas.rs`)**:
  - **縦長・コンパクトプロポーションへの刷新**: 横広がりと画面はみ出しを解消するため、ウィンドウサイズを `580x620`、最大幅 `660px` に最適化。親の横並びレイアウト漏れを解消し、上から下へ整然と配置。
  - **モーダル暗転（Dim）＆エディタ完全操作不能化（Input Block）**: ダイアログ背後全画面に半透明暗転オーバーレイとイベントブロッカーを配置し、ダイアログ表示中のエディタ本文へのキー入力（`j`/`k`移動等）およびマウスクリックを100%遮断。
  - **キャンセル動作の完全復旧**: キャンセルボタンおよび右上の「×」ボタンで確実に開いた時点のバックアップ設定へ復元して閉じるように修正。
  - **ホバー時ポインター（指アイコン）対応**: 左ペインのカテゴリ項目および各種アクションボタンに `.on_hover_cursor(PointingHand)` を付与。モーダル表示中はエディタ中央のIビームカーソル設定を自動抑制。
  - **検索バーの整理**: 6カテゴリのシンプルな構成に合わせて不要な検索バーを撤廃し、上端からスッキリ並ぶレイアウトに改善。
- **TUI 設定ダイアログの垂直整列改善 (`settings.rs`)**:
  - **左ペインの数字（`1.`〜`6.`）・アイコン・日本語名の厳格な垂直整列**: 数字を左端に配置し、フォントや端末環境に左右されず確実に2カラム目から揃うレイアウトを確立。
  - **半角文字幅アイコン（`eaw=N`）への統一**: 全角絵文字によるガタつきを排除するため、2番を `☼`（外観・テーマ）、5番を `⚒`（ツール・道具箱）の半角幅記号へ統一。
  - **右ペイン全カラムの垂直整列**: ラベル幅を30カラム、現在値幅を22カラムに設定し、最長項目でも値や説明文の開始位置が縦一直線に美しく揃うようにパディングロジックを全面刷新。
- **ドキュメント拡充**:
  - `README.md` および `README_JA.md` の「インストール & ビルド」セクションに `cargo install`（ローカルおよびGitHub直接）のコマンド手順を追記。

---

## [0.9.11-beta] - 2026-11-01

### Added / Improved
- **Phase 5 (Phase 1〜3) 未実装機能の完全実装とUX統合**:
  - **Windowsライク操作体系とviモードの自然な共存 (`windows_keys.rs`)**:
    - `Shift + 矢印（←/→/↑/↓）`: モードを問わず現在のカーソルをアンカーとして自動的にビジュアルモードを開始し、選択範囲を直感的に拡張・縮小。
    - `Ctrl+C`: ビジュアル選択範囲のクリップボードコピー（ヤンク）およびノーマルモード安全復帰。
    - `Ctrl+X`: ビジュアル選択範囲の切り取り（カット＆クリップボード格納）。
    - `Ctrl+V`: 挿入モード中および Windows プリセット時のクリップボード貼り付け（ペースト）。
    - `Ctrl+A`: バッファ全体の全選択（行ビジュアルモード）。
    - `Ctrl+Z` / `Ctrl+Y`: 挿入中・通常時を問わないアンドゥ（取り消し）およびリドゥ（やり直し）。
    - `Ctrl+S`: 即時上書き保存（`:w` 相当）。
  - **選択テキストの部分実行・外部プロセス連携 (`process.rs`, `tools.rs`)**:
    - `App::execute_selected_text()` / `App::pipe_selected_text()`: ビジュアル選択されたテキストを OS シェル（`cmd /C` または `sh -c`）で直接コマンド実行、または標準入力経由で外部プロセスにパイプ渡しして出力を取得。
    - Exコマンド `:!`（引数ありで外部コマンド実行、選択時はパイプ入力）および `:w !<cmd>`（バッファまたは選択範囲を外部プロセスに流し込み）を実装。
  - **TUI (Ratatui) への同一テーマロジック展開・動的同期 (`editor.rs`, `status.rs`, `tab_bar.rs`)**:
    - `App` コアに `active_theme` を統合し、`:colorscheme` コマンドや設定ダイアログでのテーマ切り替えに TUI の構文強調、ステータスライン、タブバー、選択ハイライトが即時連動する仕組みを確立。
  - **GUI フラットデザイン化・Iビームカーソル・リアクティブ徹底 (`canvas.rs`, `theme.rs`, `panels.rs`)**:
    - エディタ中央ペイン領域でのマウスホバー連動「Iビーム（テキスト入力）」カーソル変更（`CursorIcon::Text`）。
    - ボタン・タブ・ウィンドウ角丸の 2.0px 統一（`CornerRadius::same(2)`）、境界線 1px 以下のフラットデザイン徹底。
    - 行間パディング（Line Height 1.4: 21.0 / 15.0）の維持と、入力・点滅・アニメーション時のみ描画するリアクティブ動作（アイドル時 CPU 0%）の保証。
  - **テーマ専用ヘルプドキュメント配備 (`doc/help/theme.md`, `doc/help/index.md`)**:
    - 内蔵5大テーマ、TOMLスキーマ、`:colorscheme` コマンド、設定ファイルでの指定方法を網羅した詳細ヘルプを新規配備。目次テーブルに垂直整列で追加。
  - **オフラインヘルプシステムの全面拡充・記載漏れ解消 (`doc/help/*.md`)**:
    - `config.md`: 6大カテゴリ設定仕様（TOML）、GUI設定ダイアログ、TUI中央フローティング設定ダイアログ、Exコマンド（`:preferences`, `:mkvivivirc`, `:source`）、一時反映原則、最新の`:set`オプションを網羅改訂。
    - `basic.md`: Viモードと共存するWindowsライクな操作体系（`Shift+矢印`, `Ctrl+C/X/V/A/Z/Y/S`）および設定画面起動（`Ctrl+,`）を追記。
    - `tools.md`: 外部プロセス連携・選択テキスト部分実行（`:!`, `:w !`）の解説を追加。
    - `visual.md`: ミニマップ（俯瞰プレビュー・スクロール同期）および削除文字落下アニメーション（重力演出）の解説を追加。
    - `index.md`: クイックリファレンスおよびexコマンド一覧に最新の全機能・コマンドを完全網羅。全テーブルの垂直整列を適用。
- **TUI 設定パネル（Preferences Modal: Ratatui 中央フローティング・Vi操作完結）の実装 (`settings.rs`, `event/mod.rs`)**:
  - **中央フローティング2カラム構成**: 画面中央（76% × 76%）に枠線付きフローティングウィンドウを展開し、全角文字境界の安全クリア（`clear_modal_area`）により文字化け・ゴミ残りを完全に防止。左カラム（24幅）に6大カテゴリ、右カラムに詳細設定項目リストを配置。
  - **Viキーバインド完全準拠の快適操作**:
    - `j` / `k` / `↓` / `↑`: カテゴリまたは項目間の移動。
    - `h` / `l` / `Tab`: 左（カテゴリ一覧）と右（項目リスト）のペインフォーカス切り替え。
    - `Space` / `Enter`: 設定項目のトグル・値順次変更（文字コード、改行コード、行番号、折り返し、タブ幅、不可視文字、テーマ、罫線保護など即時エディタ反映）。
    - `s`: 現在のインメモリ設定を `%USERPROFILE%\.vivivi\config.toml` へ即時保存して閉じる。
    - `Esc` / `q`: 設定パネルを閉じる（キャンセル時は保存せずメモリ状態を維持）。
  - **Exコマンド統合**: コマンドラインからの `:preferences`, `:pref`, `:settings`, `:dialog` でシームレスにポップアップ。
- **GUI 設定パネル（Preferences Dialog: 左右2ペイン・モーダルダイアログ）の実装 (settings_dialog.rs)**:
  - **左右2ペイン構成**: 左ペインに6大カテゴリ（一般、表示・外観、不可視文字、入力・編集、独自ツール、キーマップ）ツリーおよびリアルタイムインクリメンタル検索バー、右ペインに各カテゴリの詳細設定コントロールを配置。
  - **リアルタイムプレビュー & 永続化**: ダイアログを開いたまま背景のエディタへ設定変更を即時反映する「適用」ボタン、初期状態へ戻す「デフォルトに戻す」ボタン、元の状態に安全復帰する「キャンセル」ボタン、および %USERPROFILE%\.vivivi\config.toml へ即時保存する「保存して閉じる」ボタンを配備。
  - **起動トリガーの多重接続**: メニューバー（「Edit」→「Preferences / 設定... (Ctrl+,)」）、ショートカットキー（Ctrl+,）、および Exコマンド（:preferences, :pref, :settings, :dialog）からのシームレスなポップアップに対応。
- **Exコマンド（設定・外観操作）の全面拡充 (settings.rs)**:
  - **カラーテーマ操作 (:colorscheme <name> / :colo <name>)**: コマンドラインからのテーマ動的切り替え、引数なしまたは ? での現在テーマクエリ、存在しないテーマ指定時の E185 エラーハンドリングを実装。セッション限定のメモリ反映原則を遵守。
  - **現在設定のワンタッチ永続化 (:mkvivivirc [path] / :wconfig [path])**: 現在のインメモリ設定値（一時変更内容を含む）を %USERPROFILE%\.vivivi\config.toml または指定ファイルへ即座に書き出すコマンドを実装。
  - **外部設定再読込・スクリプト実行 (:source [path] / :so [path])**: ディスク上の TOML 設定ファイルの即時再読込、および 1行1コマンドの Ex スクリプト順次実行（Vim互換の初期化スクリプト実行）に対応。
  - **表示・外観系オプション拡充 (:set)**: :set minimap / :set nominimap（ミニマップ表示）、:set particles / :set noparticles（文字削除落下演出）、:set bg=dark / light（背景明暗切替）、:set listchars=...（不可視文字記号カスタム設定）、:set all（全オプション一覧表示）を実装。
  - **GUI 即時双方向同期**: Exコマンドによるテーマやミニマップの変更が 
ivivi-gui の描画スタイル・ペイン表示へリアルタイムに連動する双方向同期機構を配備。

### Fixed / Improved
- **ミニマップ描画・操作性の完全線形同期＆ドラッグ追従改修 (`canvas.rs`)**:
  - **後半ズレ・終端欠落の完全解消**: ミニラインサンプリングを整数切り捨てから浮動小数点線形補間へ刷新し、ファイルの先頭から最終行までがミニマップの高さ全体に寸分違わず均等描画されるよう修正。
  - **ビューポート矩形・スクロール位置の幾何学的完全整合**: スクロール可能域（`max_scroll`）とビューポート可動域（`scrollable_h`）を1:1同期させ、先頭・末尾・途中いずれをクリックしても矩形とテキスト表示が完全一致するよう数学的逆変換を確立。
  - **マウスクリック＆ドラッグ追従**: ミニマップ上で左マウスボタンを押したままドラッグすることでリアルタイムにテキストが滑らかに高速スクロールする操作性を実現。
- **外部テーマTOML分離＆内蔵5大テーマ自動展開 (`theme.rs`)**:
  - `Theme` / `ThemeColor` 構造体を策定し、TrueColor (24bit RGB) に基づく TUI / GUI 共通テーマスキーマを確立。
  - 内蔵5大プリセットテーマ（*Tokyo Night*, *OpenViVi*, *ViVi Classic*, *vivivi Dark*, *vivivi Light*）をビルトイン配備。
  - `%USERPROFILE%\.vivivi\themes\<name>.toml` からの動的テーマロードと、GUI メニューバー（「View」→「Color Theme」）からの動的切り替え・即時再描画を実装。
- **6大カテゴリ対応設定管理＆自動ブートストラップ (`config.rs`)**:
  - `config_spec.md` に準拠した6大カテゴリ（`general`, `appearance`, `invisibles`, `editing`, `tools`, `keymap`）対応の `AppConfig` 構造体へ刷新。
  - 初回起動時に `%USERPROFILE%\.vivivi\`、`cache/`、`themes/`、および日本語解説コメント付き `config.toml` テンプレートを自律配備するブートストラップを実装。
  - 旧形式（`[editor]`, `[gutter]`, `[invisible]`）からの後方互換マッピングを維持。
- **GUI ウィンドウ状態の永続化とマルチモニター安全ガードの実装 (`window_state.rs`)**:
  - `WindowState` 構造体を策定し、`%USERPROFILE%\.vivivi\cache\window_state.json` へのウィンドウ座標（X, Y）、サイズ（幅, 高さ）、最大化状態の自動追跡・終了時保存を実装。
  - Windows API（`GetSystemMetrics` の `SM_XVIRTUALSCREEN`, `SM_CXVIRTUALSCREEN` 等）を用いた仮想画面交差判定（Intersection）を実装。
  - 外部ディスプレイ切断時や80%以上が画面外へはみ出している場合に安全にプライマリモニター中央へフォールバックする安全ガードを配備。
  - 最大化中は通常時のウィンドウサイズを保持し、最大化解除時に直前のサイズへ安全に復帰できる状態分離ロジックを確立。
- **コンパイラ警告・Clippyリント完全解消**:
  - `vivivi-gui`: `canvas.rs` の `Stroke::new` における `float_literal_f32_fallback` 型推論警告を修正（`2.0_f32`）。
  - `vivivi-vi`: `text_object.rs` の固定長チャンク処理を `chunks_exact(2)` から `as_chunks::<2>().0` に更新し、Clippy リント警告をゼロ化。
  - `cargo fmt` によるプロジェクト全体のコード自動整形適用。
- **設定アーキテクチャのモジュール化・ドキュメント拡充**:
  - `SETTINGS_DESIGN.md` を統合ナビゲーション・ハブへ再構成。
  - `docs/ja/settings/` ディレクトリを新設し、4つの詳細仕様書へ分割（`config_spec.md`, `themes_spec.md`, `window_state.md`, `dialog_ui.md`）。
  - GUI ウィンドウ位置・サイズ・最大化の記憶と画面外脱出防止安全ガード（マルチモニター対策）仕様を策定。
  - ViVi 3 / 4 の2大設定体系（共通プロパティ・タイプ別プロパティ）の歴史的調査および現代的マッピングの体系化。
- **CLI / GUI インストール環境整備**:
  - `cargo install` による `%USERPROFILE%\.cargo\bin` への最新バイナリ配備。

## [0.9.10-beta] - 2026-10-30

### Added / Improved
- **大容量ファイル起動高速化 & 境界判定改善**:
  - `TextBuffer` に行境界インデックスキャッシュ（`line_starts`）を導入し、行頭・行数計算を $O(1)$ 化。
  - `ChangeTracker` 初期化の一括取得（`all_lines`）により、大容量ファイル（30MB等）の起動・描画を大幅高速化。
  - EUC-JP の2バイト文字境界判定ロジックを修正し、Shift_JIS との誤判定を防止。
- **GUI 操作性向上**:
  - OS からのドラッグ＆ドロップファイル読み込みと UI オーバーレイ表示に対応。
  - タブバーおよびファイルツリーのホバーカーソルをポインター/矢印へ調整。
- **設定設計**:
  - 設定画面設計書（`SETTINGS_DESIGN.md`）初版策定。

## [0.9.9-beta] - 2026-10-29

### Added / Improved
- **GUI 設定パネル（Preferences Dialog: 左右2ペイン・モーダルダイアログ）の実装 (settings_dialog.rs)**:
  - **左右2ペイン構成**: 左ペインに6大カテゴリ（一般、表示・外観、不可視文字、入力・編集、独自ツール、キーマップ）ツリーおよびリアルタイムインクリメンタル検索バー、右ペインに各カテゴリの詳細設定コントロールを配置。
  - **リアルタイムプレビュー & 永続化**: ダイアログを開いたまま背景のエディタへ設定変更を即時反映する「適用」ボタン、初期状態へ戻す「デフォルトに戻す」ボタン、元の状態に安全復帰する「キャンセル」ボタン、および %USERPROFILE%\.vivivi\config.toml へ即時保存する「保存して閉じる」ボタンを配備。
  - **起動トリガーの多重接続**: メニューバー（「Edit」→「Preferences / 設定... (Ctrl+,)」）、ショートカットキー（Ctrl+,）、および Exコマンド（:preferences, :pref, :settings, :dialog）からのシームレスなポップアップに対応。
- **Exコマンド（設定・外観操作）の全面拡充 (settings.rs)**:
  - **カラーテーマ操作 (:colorscheme <name> / :colo <name>)**: コマンドラインからのテーマ動的切り替え、引数なしまたは ? での現在テーマクエリ、存在しないテーマ指定時の E185 エラーハンドリングを実装。セッション限定のメモリ反映原則を遵守。
  - **現在設定のワンタッチ永続化 (:mkvivivirc [path] / :wconfig [path])**: 現在のインメモリ設定値（一時変更内容を含む）を %USERPROFILE%\.vivivi\config.toml または指定ファイルへ即座に書き出すコマンドを実装。
  - **外部設定再読込・スクリプト実行 (:source [path] / :so [path])**: ディスク上の TOML 設定ファイルの即時再読込、および 1行1コマンドの Ex スクリプト順次実行（Vim互換の初期化スクリプト実行）に対応。
  - **表示・外観系オプション拡充 (:set)**: :set minimap / :set nominimap（ミニマップ表示）、:set particles / :set noparticles（文字削除落下演出）、:set bg=dark / light（背景明暗切替）、:set listchars=...（不可視文字記号カスタム設定）、:set all（全オプション一覧表示）を実装。
  - **GUI 即時双方向同期**: Exコマンドによるテーマやミニマップの変更が 
ivivi-gui の描画スタイル・ペイン表示へリアルタイムに連動する双方向同期機構を配備。

### Fixed / Improved
- **全域品質監査に基づく潜在バグ修正・エッジケース対応・堅牢化（計34件以上）**:
  - **Core & Vi エンジン堅牢化**:
    - `vivivi-core`: 保存直後の追記時に `is_modified` が正しく遷移するようフラグ凍結を防止。
    - `undo`: undofile 保存時のパスエスケープを刷新し、Windows/Unix の特殊文字・ドライブレターを含むファイルパスを安全に永続化。
    - `encoding`: UTF-16 デコード時の先頭文字欠落および CRLF/LF 混在テキストでの改行コード誤判定を修正。
    - `paren`: ネスト括弧の多段走査におけるインデックス境界ガードを強化。
    - `vi/text_object`: 引用符テキストオブジェクト（`ci"` 等）で同一行内に複数クォートが存在する場合の検出範囲精度を向上。
    - `vi/ex`: Ex置換コマンド（`:s`）の行単位確定処理と正確な置換件数カウント（複数行にわたる置換の整合性担保）。
    - `vi/motion`: 空行および行末境界における単語移動（`w`, `b`, `e` 等）のインデックス安全化と境界クランプ処理を修正。
  - **Modes 拡張編集モジュール堅牢化（全22件）**:
    - **日本語・全角文字対応**:
      - `line_edit`: 全角空白インデント時の `split_at` UTF-8 バイト境界クラッシュを解消。
      - `invisible`: 不可視文字表示において全角文字（表示幅2）を正しく反映したタブストップ位置計算に修正。
      - `keisen`: 全角文字を含むテキスト枠内整列のズレ防止および端点での同一セル直線化防止。
      - `todo`: 全角文字を含むコメント行の列番号（col）を UTF-8 文字数で正確にカウントするよう修正。
      - `conv`: 日本語の波ダッシュ（`〜` U+301C）と半角チルダ（`~`）の相互変換に対応。
      - `dabbrev`: 全角約物記号（「」、。）が動的補完単語に誤混入するのを防止。
    - **安全性・ゼロ除算・OOMガード**:
      - `diff`: 共通 Prefix / Suffix の事前剥離による差分計算の超高速化およびセル数上限（最大100万セル）ガードによる OOM 防止。
      - `folding` / `invisible`: `tab_width == 0` 指定時のゼロ除算クラッシュを防止。
      - `print`: 1ページあたり行数が極小（`lines_per_page <= 4`）の際の無限ページ生成およびメモリ枯渇を防止。
      - `filer`: 同一パスへの誤コピーによる元ファイル破損防止、およびクロスデバイス移動時の `EXDEV` コピー＆削除フォールバックを実装。
    - **編集・解析・フォーマット精度向上**:
      - `align`: 比較演算子（`==`, `!=`, `<=`, `>=`, `=>`）およびスコープ演算子（`::`）が空白で分断される不具合を修正。
      - `csv`: RFC 4180 準拠のクォート内 `""` エスケープ対応、および英文アポストロフィ（`'`）によるセル誤分割を防止。
      - `calc`: BOX 計算においてスペースを含まないカンマ区切り数値（`1,234` 等）が誤結合される問題を修正。
      - `renumber`: ネストされたサブリスト（インデントされた子項目）の連番階層を正確に保持。
      - `difflog`: 簡易 blame の Unified Diff パッチ追加行追跡ロジックを刷新し、正確な変更世代・コミット追跡を実現。
      - `expr_subst`: `re.captures_iter` による `$0`, `$1` 等のキャプチャ変数の確実な置換・保持を担保。
      - `syntax`: 数値リテラル判定でのメソッド呼び出し（`123.to_string()`）識別子分離を修正。
      - `project`: tags 生成における `async fn`, `pub(crate) fn` 等の可視性・修飾子付き関数宣言の抽出に対応。
      - `template`: 複数 `%Cursor%` プレースホルダーの完全除去および不正なマクロ名のサニタイズ処理を追加。
  - **TUI フロントエンド操作性向上 & バグ修正（12件）**:
    - **未保存変更保護**: `:e`, ファイラー, 履歴, Grep, `:tabclose`, `:tabonly`, `:q`, `:qa` での未保存警告ガードを徹底。
    - **タブ管理**: 複数タブ表示中にウィンドウツリーの `:close` を実行した際のエディタ誤終了を防止（他タブが存在する場合はタブを保持）。
    - **キーバインド改善**: 全モードおよびモーダルウィンドウで `Ctrl+[` を Esc の代替キーとして完全サポート。コマンドライン入力中に `Ctrl+u`, `Ctrl+w`, `Ctrl+h` での編集に対応。
    - **表示・スクロール改善**: `:set nonumber` 設定時のカーソル描画ズレ解消、Migemo 検索カーソル幅補正、水平スクロール時の全角文字途中分断による描画崩れ防止、履歴・クリップボードモーダルのスクロール追従、アウトライン/Migemo ジャンプ時の画面中央スクロール同期、Ex置換でのエスケープスラッシュ（`\/`）対応、狭幅端末でのステータスライン折り返し崩れ防止。
  - **GUI フロントエンド最適化 & バグ修正（11件）**:
    - **描画パフォーマンス最適化**: 構文トークン行キャッシュ導入、描画バッファ（Vec）のゼロアロケーション再利用、PlemolJP 最優先スマートフォントローダー、外部クレートの `opt-level=3` 最適化。
    - **操作性 & 安全性**: マウスクリック時の全角文字・タブ・水平スクロール対応 Char Index 計算、`Ctrl+[` の Esc マッピング、非アクティブタブおよび OS 閉じるボタン押下時の未保存変更保護（E37警告）、モーダル表示中のキー突き抜け防止とナビゲーション優先処理、ファイルオープン時の空白パス安全化、アウトライン・ミニマップクリック時のスクロール位置追従、画面外カーソル時の IME 候補ウィンドウ座標クランプ、数字キー（0-9）および `Ctrl+6`（`^`）ショートカット対応、パーティクル描画のヒープ割り当て削減。

---

## [0.9.7-beta] - 2026-10-27

### Changed
- **プロジェクトライセンスの変更 (GPL-3.0-or-later)**:
  - ライセンスを従来の MIT License から GNU General Public License v3.0 以降（GPL-3.0-or-later）へと変更。
  - `LICENSE` ファイルを GNU GPL v3 全文に更新。
  - `Cargo.toml` の `license` メタデータおよびドキュメント（`README.md`, `README_JA.md`）のライセンス表記・バッジを GPL-3.0-or-later へ更新。

---

## [0.9.6-beta] - 2026-10-26

### Refactored
- **巨大モジュールの単一責任サブモジュール分割リファクタリング**:
  - プロダクションコードの 1,000 行制限規約に基づき、肥大化していた 3 つの主要モジュールを分割・整理（すべての公開 API の 100% 後方互換を維持）：
    1. **`vivivi-gui` メインモジュール分割 (`crates/vivivi-gui/src/app/`)**:
       - 2,000 行を超えていた `app.rs` を、`mod.rs`（構造体・`eframe::App` 実装）、`input.rs`（キー・テキスト・IME 入力ハンドラおよびパーティクル発火）、`panels.rs`（上部メニュー＆タブ、左サイドバー、下部ステータスバー）、`canvas.rs`（中央エディタ分割ビュー、等幅グリッド描画、IME Preedit 下線、OS IME 座標通知、ミニマップ）、`modals.rs`（各種モーダルウィンドウ）の 5 モジュールに分割。
    2. **`vivivi-app` 編集支援ツールモジュール分割 (`crates/vivivi-app/src/tui/app/tools/`)**:
       - 1,000 行に達していた `tools.rs` を、`mod.rs`（アウトライン解析、文字種変換、BOX集計、クリップボード履歴、Migemo検索、ヘルプ等）と `macros.rs`（テキスト整列、リナンバ、一括挿入、dabbrev、abbrev、Zen-Coding、Dynamic Macro、LexEdit、キーボードマクロ記録）に分割。
    3. **`vivivi-vi` キー入力パーサー分割 (`crates/vivivi-vi/src/parser/`)**:
       - 1,000 行直前（983行）に達していた `parser.rs` を、`mod.rs`（パーサー状態機械定義、コマンドライン入力、多打鍵待機遷移）と `idle.rs`（Visual モード入力解釈、Idle 状態単発コマンド解決、単独モーション解決）に分割。

---

## [0.9.5-beta] - 2026-10-26

### Added / Improved
- **デスクトップ GUI フロントエンドの全面実装 (`vivivi-gui` クレート新設 / ステップ 0〜4 完了)**:
  - **ステップ 0 (`vivivi-app` のヘッドレス共通ライブラリ化)**:
    - `vivivi-app` に `[lib]` ターゲット（`src/lib.rs`, `src/types.rs`）を追加し、TUI と GUI の双方からエディタの全状態（`App`, `Tab`, `WindowTreeNode`, `EditorConfig`, `handle_key_event`, `execute_ex_command`）を共有可能に刷新。
    - フロントエンド非依存の論理矩形 `LogicalRect` および論理キーイベント `AppKeyEvent` を導入し、`:undo` / `:u`, `:redo`, `:vsp` 等の Ex コマンドエイリアスを拡充。
  - **ステップ 1 (Tokyo Night テーマ ＆ PlemolJP 最優先フォントローダー / `theme.rs`, `fonts.rs`)**:
    - 完全な漆黒を避け、エディタ背景 (`#1A1B26`)・パネル背景 (`#16161E`)・ステータスライン (`#292E42`) の3段階コントラスト、余計な枠線（`Stroke::NONE`）の排除、角丸 `4px` を適用。
    - 実行ファイル同階層 `fonts/`、カレント `fonts/`、`%LOCALAPPDATA%\Microsoft\Windows\Fonts`、`C:\Windows\Fonts` から `PlemolJP` を最優先探索し、`BIZ UDゴシック` / `Consolas` 等へ多段フォールバックするフォント構成器を実装。
  - **ステップ 2 (4ペイン画面骨格レイアウト ＆ Viewport Culling ミニマップ / `app.rs`)**:
    - 上部メニューバー＆マルチタブバー、左端の折りたたみ式サイドバー（ファイルエクスプローラー `..` 親移動・サブフォルダ展開 ／ アウトラインツリー切替）、下部2段ステータスバー（モードバッジ、罫線/CSV/マクロ表示、文字コード・改行・行/列番号、最下段コマンドライン）、中央の分割エディタビュー＋右端ミニマップを構築。
  - **ステップ 3 (共通 `App` コア接続 ＆ 日本語 IME インライン統合 / `app.rs`)**:
    - `egui` 標準の `TextEdit` を一切使用せず、`ctx.input` から `Event::Key`, `Event::Text`, `Event::Ime(Preedit/Commit)` を直接取得して共通 `App` へディスパッチ。IME 変換中（`Preedit` 非空）の `Backspace` / `Enter` 等による誤爆ガードを実装。
    - `ui.painter()` によるカスタム等幅グリッド描画により、行番号、変更追跡ガターマーカー（未保存黄・保存済緑）、コード折り畳み、CSV整列、不可視文字・全角スペース背景ハイライト、対応括弧強調、ビジュアル選択、検索ハイライト、および IME 未確定文字列（シアン下線付きインラインプレビュー）を描画。
    - モード別カーソル（Normal/Visual=ブロック、Insert=Iビーム、Replace=下線）の描画と、`ctx.output_mut(|o| o.ime = ...)` による OS IME 候補ウィンドウ座標の毎フレーム通知を実装。
    - `:help` (`F1`), `:preview`, `F6` (クリップボード履歴), `:recent` (`F7`), `:filer` の各モーダル状態を `egui::Window` フローティングウィンドウとして完全統合。
  - **ステップ 4 (削除文字落下物理アニメーション ＆ 省電力ハイブリッド制御 / `particles.rs`)**:
    - `x`, `dd`, `dw`, `Backspace` 等で削除された文字グリフを抽出し、初速・重力加速度（`720.0 px/s²`）・0.5秒フェードアウトを持つ `Particle` 配列として2D物理更新・オーバーレイ描画する `ParticleManager` を実装。
    - パーティクルが存在する間のみ `ctx.request_repaint()` を呼び出し、消滅後は再描画要求を停止して `egui` のリアクティブ待機（アイドル時 CPU 0%）を維持。
- **特有文字・決定打による文字コードおよび改行コードの超高速早期自動判別 (`vivivi-core::encoding`)**:
  - 従来の全文走査集計から、各文字コード特有の排他的バイトシーケンスが出現した瞬間に即座に確定・リターンする早期判別エンジンへと大幅刷新。
  - **BOM即時確定**: UTF-8 BOM (`EF BB BF`)、UTF-16LE (`FF FE`)、UTF-16BE (`FE FF`) を先頭数バイトで即座に確定。
  - **UTF-8 妥当性判定**: `std::str::from_utf8` によるSIMD高速検証。合法な UTF-8 テキストであれば即座に UTF-8 確定。
  - **Shift_JIS 決定打（1文字目で即時確定）**:
    - 第1バイトが `0x81..=0x9F`（ひらがな `0x82`、カタカナ `0x83`、JIS第1水準漢字等）の場合、EUC-JP や UTF-8 には存在しないため1文字目で即座に Shift_JIS 確定。
    - 第2バイトが `0x40..=0x7E`（カタカナ「テ」`83 65` やダメ文字「表」`95 5C` 等）の場合、EUC-JP には絶対に来ないため1文字目で即座に Shift_JIS 確定。
  - **EUC-JP 決定打**: EUC-JP ひらがな（`0xA4` + `0xA1..=0xF3`）またはカタカナ（`0xA5` + `0xA1..=0xF6`）が出現した時点で即座に EUC-JP 確定。
  - **改行コード 3 行早期確定**: 同一改行形式（CRLF, LF, CR）が 3 回連続で出現した時点でファイル走査を打ち切り、即座に改行コードを確定（大半のファイルが先頭数十〜数百バイトで判定完了）。
- **文字コード・改行コードの包括的テストスイート拡充 (`tests/encoding_api.rs`)**:
  - Shift_JIS カタカナ・ひらがな・ダメ文字（`表構十申能`）、EUC-JP、UTF-8＋絵文字、改行コード早期確定、ASCII 単独、混在改行等の個別テストケースを網羅。
  - UTF-8, UTF-8 BOM, Shift_JIS, EUC-JP $\times$ LF, CRLF, CR の全 12 パターンによる保存・再読込ラウンドトリップ検証を実装し、完全一致を保証。

---

## [0.9.2-beta] - 2026-10-19

### Added / Improved
- **GUI 設定パネル（Preferences Dialog: 左右2ペイン・モーダルダイアログ）の実装 (settings_dialog.rs)**:
  - **左右2ペイン構成**: 左ペインに6大カテゴリ（一般、表示・外観、不可視文字、入力・編集、独自ツール、キーマップ）ツリーおよびリアルタイムインクリメンタル検索バー、右ペインに各カテゴリの詳細設定コントロールを配置。
  - **リアルタイムプレビュー & 永続化**: ダイアログを開いたまま背景のエディタへ設定変更を即時反映する「適用」ボタン、初期状態へ戻す「デフォルトに戻す」ボタン、元の状態に安全復帰する「キャンセル」ボタン、および %USERPROFILE%\.vivivi\config.toml へ即時保存する「保存して閉じる」ボタンを配備。
  - **起動トリガーの多重接続**: メニューバー（「Edit」→「Preferences / 設定... (Ctrl+,)」）、ショートカットキー（Ctrl+,）、および Exコマンド（:preferences, :pref, :settings, :dialog）からのシームレスなポップアップに対応。
- **Exコマンド（設定・外観操作）の全面拡充 (settings.rs)**:
  - **カラーテーマ操作 (:colorscheme <name> / :colo <name>)**: コマンドラインからのテーマ動的切り替え、引数なしまたは ? での現在テーマクエリ、存在しないテーマ指定時の E185 エラーハンドリングを実装。セッション限定のメモリ反映原則を遵守。
  - **現在設定のワンタッチ永続化 (:mkvivivirc [path] / :wconfig [path])**: 現在のインメモリ設定値（一時変更内容を含む）を %USERPROFILE%\.vivivi\config.toml または指定ファイルへ即座に書き出すコマンドを実装。
  - **外部設定再読込・スクリプト実行 (:source [path] / :so [path])**: ディスク上の TOML 設定ファイルの即時再読込、および 1行1コマンドの Ex スクリプト順次実行（Vim互換の初期化スクリプト実行）に対応。
  - **表示・外観系オプション拡充 (:set)**: :set minimap / :set nominimap（ミニマップ表示）、:set particles / :set noparticles（文字削除落下演出）、:set bg=dark / light（背景明暗切替）、:set listchars=...（不可視文字記号カスタム設定）、:set all（全オプション一覧表示）を実装。
  - **GUI 即時双方向同期**: Exコマンドによるテーマやミニマップの変更が 
ivivi-gui の描画スタイル・ペイン表示へリアルタイムに連動する双方向同期機構を配備。

### Fixed / Improved
- **PDF出力における日本語（CJK）文字化けの完全解消**:
  - 従来の欧文専用フォント（`Type 1 / Courier`）およびASCII外文字の `?` 置換処理を廃止し、主要PDFリーダー（Windows Edge / Chrome / Acrobat Reader、macOS Preview、Linux等）標準の日本語ゴシック体で美麗に表示される **Adobe 標準 CIDFont（`Type 0` / `HeiseiKakuGo-W5` / `UniJIS-UTF16-H`）** を実装。
  - `/DW 1000 /W [ 1 230 500 ]` を適用し、半角英数字（CID 1..230）は幅500、全角日本語は幅1000の厳密な **2:1 等幅グリッド** による印字レイアウトを実現。
  - テキストストリームへの出力を **UTF-16BE 16進テキスト形式 (`<HEX> '`)** に刷新し、カッコやバックスラッシュ等の特殊文字エスケープ漏れや構文破壊リスクを完全排除。
- **`unicode-width` による表示幅ベースの正確な行折り返しと中央揃え**:
  - ページ分割（`paginate_text`）およびフッター中央揃え（`center_text`）において、従来の文字数カウント（`chars().count()`）から文字表示幅（全角2桁、半角1桁）への計算へ刷新。日本語とASCIIが混在するコード行でも、設定された用紙桁数（デフォルト80桁）ピッタリで美しく自動折り返し・整列されるよう改善。

---

## [0.9.1-beta] - 2026-10-19

### Added
- **Vi系基本操作コマンド群の本格拡充（Phase 1 ＆ Phase 2）**:
  - **テキストオブジェクト（Text Objects）の完全実装**:
    - 単語・大単語オブジェクト: `iw` / `aw`, `iW` / `aW`
    - 引用符オブジェクト: `i"` / `a"`（ダブルクォート）、`i'` / `a'`（シングルクォート）、`` i` `` / `` a` ``（バッククォート）
    - 括弧オブジェクト: `i(` / `a(` (`ib`/`ab`)、`i{` / `a{` (`iB`/`aB`)、`i[` / `a[`、`i<` / `a<`
    - ノーマルモードでの各種オペレータ結合（`diw`, `ci"`, `ya(`, `guiw` 等）
    - ビジュアルモードでの選択範囲自動拡張（`v` + `i"`, `v` + `iw` 等）
  - **大文字小文字変換オペレータ**:
    - `gu<motion>` / `gU<motion>`: 指定モーション・テキストオブジェクト範囲の一括小文字化 / 大文字化（例: `guw`, `gU$`, `gui"`）
    - `guu` / `gug`, `gUU` / `gUg`: 現在行（またはカウント行）の一括小文字化 / 大文字化
    - ビジュアルモードでの一括変換: `u`（小文字化）、`U`（大文字化）
  - **インデントオペレータ**:
    - 行単位インデント: `>>`（右シフト / 4スペース追加）、`<<`（左シフト / アンインデント）
    - モーション指定インデント: `>` + motion、`<` + motion
    - ビジュアルモード選択範囲一括インデント: `>`、`<`
  - **ドットリピート（`.`）の本格実装**:
    - 直前に行ったバッファ変更操作（文字削除 `x`、オペレータ変更 `cw`/`ciw`、行変更 `cc`、インデント `>>`/`<<`、大文字小文字変換、文字挿入操作等）をワンキーで正確に反復実行するリピートエンジンを実装。
  - **画面スクロール位置調整コマンド**:
    - `zz`: カーソル行を画面中央にスクロール調整
    - `zt`: カーソル行を画面最上段にスクロール調整
    - `zb`: カーソル行を画面最下段にスクロール調整
  - **段落単位ジャンプモーション**:
    - `{`: 前の空行（段落先頭）へジャンプ
    - `}`: 次の空行（段落末尾）へジャンプ

### Added / Improved
- **GUI 設定パネル（Preferences Dialog: 左右2ペイン・モーダルダイアログ）の実装 (settings_dialog.rs)**:
  - **左右2ペイン構成**: 左ペインに6大カテゴリ（一般、表示・外観、不可視文字、入力・編集、独自ツール、キーマップ）ツリーおよびリアルタイムインクリメンタル検索バー、右ペインに各カテゴリの詳細設定コントロールを配置。
  - **リアルタイムプレビュー & 永続化**: ダイアログを開いたまま背景のエディタへ設定変更を即時反映する「適用」ボタン、初期状態へ戻す「デフォルトに戻す」ボタン、元の状態に安全復帰する「キャンセル」ボタン、および %USERPROFILE%\.vivivi\config.toml へ即時保存する「保存して閉じる」ボタンを配備。
  - **起動トリガーの多重接続**: メニューバー（「Edit」→「Preferences / 設定... (Ctrl+,)」）、ショートカットキー（Ctrl+,）、および Exコマンド（:preferences, :pref, :settings, :dialog）からのシームレスなポップアップに対応。
- **Exコマンド（設定・外観操作）の全面拡充 (settings.rs)**:
  - **カラーテーマ操作 (:colorscheme <name> / :colo <name>)**: コマンドラインからのテーマ動的切り替え、引数なしまたは ? での現在テーマクエリ、存在しないテーマ指定時の E185 エラーハンドリングを実装。セッション限定のメモリ反映原則を遵守。
  - **現在設定のワンタッチ永続化 (:mkvivivirc [path] / :wconfig [path])**: 現在のインメモリ設定値（一時変更内容を含む）を %USERPROFILE%\.vivivi\config.toml または指定ファイルへ即座に書き出すコマンドを実装。
  - **外部設定再読込・スクリプト実行 (:source [path] / :so [path])**: ディスク上の TOML 設定ファイルの即時再読込、および 1行1コマンドの Ex スクリプト順次実行（Vim互換の初期化スクリプト実行）に対応。
  - **表示・外観系オプション拡充 (:set)**: :set minimap / :set nominimap（ミニマップ表示）、:set particles / :set noparticles（文字削除落下演出）、:set bg=dark / light（背景明暗切替）、:set listchars=...（不可視文字記号カスタム設定）、:set all（全オプション一覧表示）を実装。
  - **GUI 即時双方向同期**: Exコマンドによるテーマやミニマップの変更が 
ivivi-gui の描画スタイル・ペイン表示へリアルタイムに連動する双方向同期機構を配備。

### Fixed / Improved
- **PDF出力連携の二重ファイル生成バグ修正**:
  - 印刷プレビュー内での `p` キー保存および `:pdf` コマンド実行時に、タイムスタンプ付きPDFファイルと入力元拡張子付きPDFファイルが重複して2つ生成されていた不具合を解消し、常に単一の完全なPDFファイルのみを出力するよう改善。
- **世代バックアップ差分ログ命名規則の遵守**:
  - 編集セッション差分ログ（DiffLog）ファイル名を仕様通り先頭ドット付きの `.<filename>.difflog` に統一し、`.gitignore` に登録してリポジトリ管理から安全に除外。
- **複数行ビジュアルモードでのヤンク＆ペースト不具合の修正**:
  - 複数行にまたがる文字ビジュアル選択（`v`）でのヤンク（`y`）後にペースト（`p`）を実行した際、行単位（LineWise）レジスタとして認識されずに崩れる問題を修正し、正確な行挿入ペーストを実現。
- **ファイラー（Filer）内での `d` キー競合解消**:
  - 2ペインファイラー表示中に `d` キーを押した際、Viの削除オペレータ受付状態と誤衝突してダイアログが出なかった問題を修正し、ファイラー内でのファイル削除確認ダイアログが即座に起動するよう改善。

---

## [0.9.0-beta] - 2026-10-19 (Initial Beta)

### Added
- **行番号・行折り返し動的制御コマンド群の実装**:
  - `:se nu` / `:se nonu` / `:set nu` / `:set nonu`（行番号表示切替）、`:se rnu` / `:se nornu`（相対行番号切替）の実装。
  - `:se wrap` / `:se nowrap` / `:set wrap` / `:set nowrap`（画面端での行折り返し表示切替）の実装。通常時の水平スクロール描画と折り返し描画を動的トグル可能。
  - 現在の設定状態を確認するクエリコマンド（`:se nu?`, `:se wrap?`, `:se rnu?` 等）の実装。
  - `config.toml` の `[editor]` セクションへの `wrap = false` オプション追加と永続化対応。
- **挿入モード・置換モードでの Tab キー入力対応**:
  - 挿入モード（`handle_insert_mode`）および置換モード（`handle_replace_mode`）において、未処理だった `KeyCode::Tab` イベントのハンドリングを実装し、タブ文字 `\t` の確実な挿入・置換に対応。

### Added / Improved
- **GUI 設定パネル（Preferences Dialog: 左右2ペイン・モーダルダイアログ）の実装 (settings_dialog.rs)**:
  - **左右2ペイン構成**: 左ペインに6大カテゴリ（一般、表示・外観、不可視文字、入力・編集、独自ツール、キーマップ）ツリーおよびリアルタイムインクリメンタル検索バー、右ペインに各カテゴリの詳細設定コントロールを配置。
  - **リアルタイムプレビュー & 永続化**: ダイアログを開いたまま背景のエディタへ設定変更を即時反映する「適用」ボタン、初期状態へ戻す「デフォルトに戻す」ボタン、元の状態に安全復帰する「キャンセル」ボタン、および %USERPROFILE%\.vivivi\config.toml へ即時保存する「保存して閉じる」ボタンを配備。
  - **起動トリガーの多重接続**: メニューバー（「Edit」→「Preferences / 設定... (Ctrl+,)」）、ショートカットキー（Ctrl+,）、および Exコマンド（:preferences, :pref, :settings, :dialog）からのシームレスなポップアップに対応。
- **Exコマンド（設定・外観操作）の全面拡充 (settings.rs)**:
  - **カラーテーマ操作 (:colorscheme <name> / :colo <name>)**: コマンドラインからのテーマ動的切り替え、引数なしまたは ? での現在テーマクエリ、存在しないテーマ指定時の E185 エラーハンドリングを実装。セッション限定のメモリ反映原則を遵守。
  - **現在設定のワンタッチ永続化 (:mkvivivirc [path] / :wconfig [path])**: 現在のインメモリ設定値（一時変更内容を含む）を %USERPROFILE%\.vivivi\config.toml または指定ファイルへ即座に書き出すコマンドを実装。
  - **外部設定再読込・スクリプト実行 (:source [path] / :so [path])**: ディスク上の TOML 設定ファイルの即時再読込、および 1行1コマンドの Ex スクリプト順次実行（Vim互換の初期化スクリプト実行）に対応。
  - **表示・外観系オプション拡充 (:set)**: :set minimap / :set nominimap（ミニマップ表示）、:set particles / :set noparticles（文字削除落下演出）、:set bg=dark / light（背景明暗切替）、:set listchars=...（不可視文字記号カスタム設定）、:set all（全オプション一覧表示）を実装。
  - **GUI 即時双方向同期**: Exコマンドによるテーマやミニマップの変更が 
ivivi-gui の描画スタイル・ペイン表示へリアルタイムに連動する双方向同期機構を配備。

### Fixed / Improved
- **全角スペースの可視化改善（幅2マス維持 ＆ 背景ハイライト）**:
  - 全角スペース（`\u{3000}`）の不可視文字表示において、曖昧幅（Ambiguous）で文字が半角に縮みやすい記号 `□` への置換を廃止し、文字自体は `\u{3000}` の全角幅（2マス）を完全維持するよう改善。
  - 不可視文字有効時（`:set list`）に全角スペースを上品なワインレッド背景（`Color::Rgb(120, 35, 35)`）でハイライト表示するよう描画エンジンを強化。
  - カレント行の背景色が全角スペースのハイライト色を打ち消していた描画順序のバグを修正。
- **タブ描画とカーソル位置計算の完全同期**:
  - 通常表示時（`:set nolist`）のエディタ描画で、タブ文字をタブ幅設定（`tab_width`）に応じた正確な個数の空白スペースに展開して画面描画するよう改善。
  - カーソル画面位置計算（`visual_col_at`）でハードコードされていたタブ幅 `4` を動的設定値 `tab_width` に同期。
- **機能凍結（Feature Freeze）とベータ版テストへの移行**:
  - 全計画機能（Phase 1〜4.8）の実装完了およびモジュール分割リファクタリングの完了に伴い、開発フェーズを「α版（機能構築）」から「β版（実用検証・熟成）」へ移行。
  - ボスの日常実務におけるドッグフーディングおよび手動テストガイド（`MANUAL_TEST_GUIDE.md`）に基づく品質・安定性・操作感の検証を開始。

---

## [0.9.0-alpha] - 2026-10-16 (Alpha Final)

### Added
- **Phase 4.8 高度エディタ機能 & 堅牢化の全面実装**:
  - **マルチタブ管理 (Tab Bar UI)**:
    - 独立した画面分割構造・カレントバッファ・カーソル位置を保持する `TabPage` 実装。
    - 2つ以上のタブオープン時に画面最上部にタブバーを自動描画し、アクティブタブを強調表示。
    - `gt`, `gT`, `[count]gt`, `:tabnew [file]`, `:tabclose` (`:tabc`), `:tabnext`, `:tabprev`, `:tabonly` の完全サポート。
  - **矩形選択一括編集 (Visual Block Operations)**:
    - `Ctrl-v` 矩形選択に対する `I<text>Esc`（左端一括挿入）、`A<text>Esc`（右端一括追加）、`c<text>Esc`（一括置換）、`r<char>`（一括塗りつぶし）、`d` / `x`（一括削除と文字詰め）を実装。
  - **設定ファイルと永続カスタマイズ (`config.toml` / `vivivirc`)**:
    - `%USERPROFILE%\.vivivi\config.toml`（または `~/.vivivi/config.toml`）からの自動設定ロード。
    - エディタ設定（`tab_stop`, `number`, `relative_number`, `gutter`, `hlsearch`, `clipboard`, `theme`）、不可視文字設定、キーマップ（Normal/Insert）の永続化。
    - 起動中の `:config` 再読込コマンド、および `:set number`, `:set relativenumber`, `:set tabstop`, `:set clipboard` コマンドの実装。
  - **文字コード・改行明示変換 (:e ++enc, :set fenc, :set ff)**:
    - `:e ++enc=sjis [file]`, `:e ++enc=euc-jp [file]`: 文字コードを指定した再読込。
    - `:set fenc=utf-8 / sjis / euc-jp`: ファイル保存文字コードの動的指定。
    - `:set ff=unix / dos`: 保存時の改行コード（LF / CRLF）変換指定。
  - **クラッシュリカバリ・スワップファイル (.swp)**:
    - 20打鍵ごとおよびEscキー復帰時におけるバックグラウンドスワップ自動保存（`.<filename>.swp` 形式）。
    - 異常終了後の次回起動時におけるスワップファイル検出と警告プロンプト表示。
    - `:recover`（未保存データの完全復元）および `:swap`（スワップ詳細情報確認）コマンドの実装。
    - 保存時および未変更終了時におけるスワップファイルの安全な自動消去。
  - **システム共有クリップボード連携 ("+y, "*p)**:
    - `arboard` クレートを用いた `SystemClipboard` プロバイダの実装。
    - `"+y`, `"*y` によるOSクリップボードへの直接ヤンク、`"+p`, `"*p` による直接貼り付け。
    - `:set clipboard=unnamed / unnamedplus / none` による通常ヤンク/プットとOSクリップボードの透過同期。
  - **シンタックスハイライト対応言語の拡充 (全18言語対応)**:
    - Go (`.go`), Ruby (`.rb`), TOML (`.toml`), PowerShell (`.ps1`, `.psm1`, `.psd1`), YAML (`.yaml`, `.yml`), XML (`.xml`), Windows Batch (`.bat`, `.cmd`) の構文解析トークナイザーとステータスバーバッジ表示を実装。
  - **内蔵ヘルプシステムの拡充**:
    - `doc/help/tab.md`, `doc/help/config.md`, `doc/help/recovery.md`, `doc/help/clipboard.md` を新設。
    - `doc/help/index.md`, `doc/help/syntax.md`, `doc/help/visual.md`, `doc/help/basic.md` を最新機能に同期。

### Changed / Refactored
- **大規模モジュール分割リファクタリング（肥大化ソースコードの責務分離・可読性向上）**:
  - 1,000行を超えて肥大化していた全モジュールを対象に、公開APIや機能の完全な後方互換性を維持したまま責務ごとにサブモジュールへ構造分割：
    - `vivivi-app/src/tui/app.rs` (3,440行) $\to$ `tui/app/` (`mod.rs`, `tabs.rs`, `windows.rs`, `files.rs`, `tools.rs`, `tests.rs`): アプリ状態管理、タブ制御、画面分割、ファイルI/O、内蔵ツールを完全分離。
    - `vivivi-app/src/tui/event.rs` (1,696行) $\to$ `tui/event/` (`mod.rs`, `modes.rs`, `ex.rs`): イベントループディスパッチ、モード別キーハンドラ、exコマンド実行ループを分離。
    - `vivivi-modes/src/syntax.rs` (1,563行) $\to$ `syntax/` (`mod.rs`, `keywords.rs`, `tests.rs`): 構文解析ロジックと言語キーワード定義テーブルを分離。
    - `vivivi-modes/src/keisen.rs` (1,240行) $\to$ `keisen/` (`mod.rs`, `draw.rs`, `protect.rs`, `tests.rs`): 罫線ステートマシン、描画ロジック、文字保護ロジックを分離。
    - `vivivi-vi/src/engine/mod.rs` (1,182行) $\to$ `engine/` (`mod.rs`, `exec.rs`): コア状態機械とコマンド実行ディスパッチを分離。
    - `vivivi-core/src/undo.rs` (960行) $\to$ `undo/` (`mod.rs`, `serialize.rs`, `tests.rs`): トランザクション管理本体とundofile永続化を分離。
  - テスト専用ファイルを除く全プロダクションコードで1,000行未満（最大800〜900行）を達成。全354件超のテスト合格。

---

## [0.8.0-alpha] - 2026-10-15

### Added
- **Vim互換ウィンドウ階層ツリーレイアウト (`window.rs`, `app.rs`)**:
  - 二分木構造 `WindowTreeNode` による再帰的分割管理。
  - 幾何学的近傍判定による `Ctrl-W h / j / k / l` および矢印キーでの直感的なウィンドウ移動。
  - ウィンドウごとの独立スクロールオフセットおよび独立バッファ表示。
- **表示幅（Visual Column）基準の水平スクロール (`editor.rs`, `app.rs`)**:
  - 全角文字（2幅）やタブ文字を含む80文字超長行での滑らかな自動追従とターミナル物理カーソル同期。
- **アウトライン表示の操作性向上 & キー操作統一 (`outline.rs`, `event.rs`)**:
  - `F2`（OpenViVi準拠）と `F8`（モダン準拠）の両対応、起動直後の自動フォーカス、`Tab`/`Esc` 相互切替。
  - 多階層見出し対応（H1〜H6）および言語自動判定（`detect_language_from_content`）、カーソル追従自動縦スクロール。
- **Vim互換 `Insert` キーによるモード切替・トグル (`event.rs`)**:
  - NormalモードでInsert、InsertモードでReplace、ReplaceモードでInsertへとトグル遷移。
- **Migemo（ローマ字日本語検索）独自MIT辞書の内蔵 & 約物記号対応 (`migemo.rs`)**:
  - クリーンな独自MIT辞書内蔵による約物記号（`kakko`, `yajirushi`, `maru`, `ten` 等）一括マッチ。
  - 外部公式SKK辞書の自動探索・透過マルチエンコーディング読み込み。
- **実機手動テストガイドの整備 (`docs/ja/MANUAL_TEST_GUIDE.md`, `docs/en/MANUAL_TEST_GUIDE.md`)**:
  - 画面分割、罫線保護、アウトライン、水平スクロール、Migemo、文字コード等の包括的テスト手順書を作成。

---

## [0.7.0-alpha] - 2026-10-14

### Added
- **TUI/UX編集・視覚支援機能 (Phase 4.6)**:
  - **変更行ガター強調表示 (Change Markers)**: 行番号右隣に未保存変更行（黄色の `▌`）および保存済み変更行（緑色の `▌`）を表示（`:set gutter`）。
  - **最近使ったファイル (MRU) & お気に入り (Favorites) モーダル**: `F7` または `:recent` で一覧表示、ワンキーオープン、お気に入り登録。
  - **不可視文字・空白文字の可視化**: `:set list` で全角スペース（赤色 `□`）、タブ（`▸---`）、改行記号（`$`）を表示。
- **罫線モード角結合アルゴリズムの刷新**:
  - 上下左右の隣接セルの接続状況を幾何学的に検査し、不要な突き出し成分を自動消去して綺麗な角（`┌`, `┐`, `└`, `┘`）を形成。
- **モード別カーソル形状連動 (Terminal Cursor Style)**:
  - Normal/Visual: ブロック（`SteadyBlock`）、Insert: 縦棒（`SteadyBar`）、Replace: 下線（`SteadyUnderScore`）。
- **置換モード (`R`) のTUI編集ハンドリング**:
  - カーソル下文字の上書き、行末自動拡張、Undo統合。
- **検索ハイライト (`hlsearch`) & 消去 (`:noh`, `Esc` 2回連打)**:
  - 一致箇所のリアルタイム色反転、`:noh` コマンド、ノーマルモードでのダブルEsc消去。
- **罫線モードのキー修飾キーガード**:
  - `Ctrl`/`Alt`（描画）または `Shift`（消去）時のみ罫線操作とし、素の矢印キーや `h/j/k/l` は通常カーソル移動として保護。

---

## [0.6.0-alpha] - 2026-10-14

### Added
- **ツール機能・ファイル管理 TUI 統合 (Phase 4.5)**:
  - **世代バックアップ (DiffLog / `.difflog`)**: 保存ごとの差分蓄積、任意世代復元、行別更新世代表示（簡易blame）。
  - **永続Undo (Persistent Undo / `undofile`)**: 終了後もUndoスタックを保持し次回起動時に自動復元。
  - **印刷プレビュー & 自己完結型 PDF 1.4 直接出力 (`print.rs`)**: A4ページ分割、プレビュー表示、PDF直接出力。
  - **テンプレート自動読み込み (`.template.<ext>`)**: 新規作成時のマクロ展開テンプレート自動挿入。
  - **コード内 ToDo 抽出 (`todo.rs`)**: ソース内コメントの ToDo/FIXME 自動収集と該当行ワンキージャンプ。
  - **コード折り畳みエンジン (`folding.rs`)**: インデント階層解析と開閉コマンド（`zc`, `zo`, `za`, `zM`, `zR`, `z<lvl>`）。
  - **プロジェクト内高速 Grep 検索 (`grep.rs`)**: 再帰走査、正規表現マッチ、QuickFixセッション（`:cnext`, `:cprev`）。
  - **2ペイン ディレクトリビュー (ファイラー / `filer.rs`)**: 左右独立ペイン、Tab切替、1キーファイル操作。
  - **プロジェクト管理 (`project.rs`)**: 統合ツリー管理、一括tags生成（`:maketags`）。

---

## [0.5.0-alpha] - 2026-10-14

### Added
- **式置換エンジン (`expr_subst.rs`)**:
  - `:s/pattern/expression/e` での動的数式評価（四則演算、`$0`〜`$9` キャプチャ展開、`$i`/`$n` 連番、`$line` 行番号）。
- **ViVi独自vi拡張コマンド・ナビゲーション (Phase 4.4)**:
  - **全角文字透過マッチ (`fftt.rs`)**: 半角英数記号入力時に対応する全角文字（括弧・数字・記号）へ自動マッチ。
  - **単語前後検索**: `*`, `#` 完全一致、`g*`, `g#` 部分一致、`g<` 前方一致、`g=` 後方一致。
  - **数値・英字増減**: `#+`, `##`, `#-` によるインクリメント/デクリメント、および `#!` による真偽値トグル。
  - **直前編集復帰**: `@`, `'@`, `` `@ `` による直前編集位置ジャンプ、および `=<char>` による前行文字列複製。
  - **マーク管理**: ローカル `ma`〜`mz`、永続グローバル `mA`〜`mZ`、ジャンプ `'a`、一覧 `:marks`。
  - **タグジャンプ**: `Ctrl-]`, `Ctrl-t`, `Ctrl-[`, `:tag`, `:tags`（`tags` ファイル＆AST構文解析フォールバック）。

---

## [0.4.0-alpha] - 2026-10-14

### Added
- **Gvim常用機能・実務レイアウト (Phase 4.1〜4.3)**:
  - **画面分割・マルチビュー**: `:split`, `:vsplit`, `:close`, `:only`, `Ctrl-w` ウィンドウキーバインド。
  - **BOX選択・矩形編集の完全対応**: `Ctrl-v` による矩形選択、ヤンク（`y`）、削除（`d`, `x`）、一括挿入（`I`, `A`）、スマート矩形ペースト。
  - **アウトライン解析サイドペイン**: Markdown見出しツリー、Rust関数の関数・構造体ツリー解析と即時ジャンプ。
  - **文字変換 ex コマンド**: `:%zenkaku`, `:%hankaku`, `:%hiragana`, `:%katakana`, `:%toupper`, `:%tolower` 等の一括変換。
  - **テキストアライン・リナンバ・行編集支援**: `:align <target>`, `:renumber [start] [step]`, `:insbeg`, `:insend`, `:begend`。
  - **高速入力・マクロ機能**:
    - 動的単語補完 (dabbrev / `Ctrl-l`, `Ctrl-m`)
    - 静的略語展開 (abbrev / `Ctrl-;`, `Alt-;`, `F4`, `:abbrev`)
    - ダイナミックマクロ (増井式リピート / `Alt-m`, `Ctrl-Alt-m`, `:dmacro`)
    - 字句編集予測 (LexEdit / `Ctrl-j`, `:lexedit`)
    - Zen-Coding (Emmet / `Ctrl-,`, `Alt-,`, `:zen`)
    - キーボードマクロ (`Ctrl-Alt-r` / `Ctrl-Alt-p`, `F9` / `F10`, `:macro`)
  - **BOX選択数値集計**: 矩形範囲の合計・平均・標準偏差計算（`:calc`, `:sum`, `:total`）。
  - **クリップボード履歴**: `F6` / `:cbhist` ダイアログ。
  - **内蔵ヘルプビューア**: `F1`, `:help [topic]`。

---

## [0.3.0-alpha] - 2026-10-13

### Added
- **TUIフロントエンドの実装 (`vivivi-app`)**:
  - `ratatui` (v0.29) と `crossterm` (v0.28) によるフルスクリーン端末制御。
  - 代替スクリーンとRawモード制御、パニック耐性復元フック。
  - エディタバッファ描画、リアルタイムステータスバー、コマンドライン入力UI。
- **文字コード・改行自動判別モジュール (`encoding.rs`)**:
  - BOM判定、UTF-8, Shift_JIS/CP932, EUC-JP, UTF-16LE/BE 対応。
  - CRLF, LF, CR 改行コードの自動判別と相互変換。
- **対応括弧探索モジュール (`paren.rs`)**:
  - `()`, `{}`, `[]`, `<>` の文字列・コメントスキップ探索、`%` ジャンプ。
- **基本シンタックスハイライト (`syntax.rs`)**:
  - Rust, C/C++, Python, JS, JSON のキーワード・型・文字列・コメント色分け。

---

## [0.2.0-alpha] - 2026-10-13

### Added
- **Viコマンドエンジン基礎 (`vivivi-vi`)**:
  - モード定義（Normal, Insert, Visual, VisualLine, CommandLine）。
  - カーソルモーション（`h/j/k/l`, `w/b/e`, `0/^/$`, `gg/G`）。
  - オペレータと削除・変更・ヤンク・貼り付け（`d/c/y/p/P`, `dd/yy/cc`, `D/C/Y`, `x/X`）。
  - レジスタ管理（無名レジスタ, `"a`〜`"z`, 大文字アペンド, 行/文字指向判定）。
  - パターン検索（`/`, `?`, `n`, `N`）および基本exコマンド（`:w`, `:q`, `:wq`, `:s`, `:%s`）。
  - ステートフルな `CommandParser`。
- **独自拡張モード基礎 (`vivivi-modes`)**:
  - Unicode罫線モード（`Ctrl+矢印` で描画・十字自動結合、`Shift+矢印` で消去）。
  - 罫線枠内文字列の整列アルゴリズム（左・中央・右揃え）。
  - インラインCSV/TSVモード（カラム幅自動整列、クォート透過編集、アクティブ行の生テキスト表示）。

---

## [0.1.0-alpha] - 2026-10-13

### Added
- **コアデータ構造基盤 (`vivivi-core`)**:
  - OpenViVi準拠の `GapBuffer<T>` 実装（$O(1)$ 局所編集・動的容量倍増・ギャップスライド）。
  - トランザクション対応 `UndoMgr` 実装（Undoブロック、連続タイピング自動マージ、保存点追跡）。
  - `GapBuffer` と `UndoMgr` を統合した `TextBuffer` 実装。

---

## [0.0.1-alpha] - 2026-10-13

### Added
- **初期開発環境整備**:
  - マルチクレートワークスペース構成の整備（`vivivi-core`, `vivivi-vi`, `vivivi-modes`, `vivivi-app`）。
  - エージェント運用基盤（`.agents/`, `GEMINI.md`, `RULES.md`）の導入。
  - 日英バイリンガルドキュメント体系の立ち上げ（`docs/ja/`, `docs/en/`）。
