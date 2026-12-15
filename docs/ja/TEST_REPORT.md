# vivivi: テスト実行報告書 (TEST_REPORT)

本書は、`vivivi` ワークスペース（全6クレート）の単体テスト、公開API統合テスト、ドキュメンテーションテスト、および静的解析の実行結果を記録したレポートです。

---

## 1. 総合検証サマリー

- **実行日時**: 2026-12-15
- **対象バージョン**: `v1.5.0`
- **Rust バージョン**: rustc 1.100.0 / Cargo 1.100.0 (2024 edition)
- **総合結果**: **全テスト合格 (864 passed, 0 failed / 47 ignored) / Clippy 警告 0 件 / Rustdoc 警告 0 件 (網羅率 100.0%) / フォーマット合格**

---

## 2. クレート別テスト結果

| クレート名     | テスト数 |  成功   | 失敗  | 状態 | 主な検証内容                                                                                                                               |
| :------------- | :------: | :-----: | :---: | :--: | :----------------------------------------------------------------------------------------------------------------------------------------- |
| `vivivi-core`  |   132    |   132   |   0   | PASS | GapBuffer局所編集、Undoブロック・マージ、undofile永続化、文字コード/改行早期判別、括弧探索、mmap大容量、全doctest                          |
| `vivivi-vi`    |    98    |    98   |   0   | PASS | モーション、オペレータ、矩形選択編集、レジスタ履歴、マクロ、ex置換、式置換、引用符オブジェクト、`:sort`、`]c`/`[c`、全50件doctest          |
| `vivivi-modes` |   416    |   416   |   0   | PASS | RFC 4180 CSV、罫線結合、文字変換、BOX集計、Migemo、LCS Diff、Zed風Git統合、Folding、Grep、Trim、Hex、LSP、Tree-sitter AST、全224件doctest  |
| `moult-update` |   10     |   10    |   0   | PASS | SemVer比較、SHA-256必須検証、ETag 304、DLキャンセル、ローカルモックHTTP E2E、ログローテーション、実機TLS疎通(1 ignore)、1件doctest         |
| `vivivi-app`   |   116    |   116   |   0   | PASS | 二分木分割、マルチタブ、`:q`/`:qa`分離、Windowsキー、外部プロセス、未保存再起動保護、Git統合E2E、Hex/LSP/AST統合、doctest (46件 ignore)    |
| `vivivi-gui`   |    92    |    92   |   0   | PASS | 5大テーマ、3レーンOverview Ruler、Save As、9種アイコンテーマ、`:mdp`/`:help`末尾スクロール、Git統合UI、IME自動制御、2ペイン設定、全doctest |
| **合計**       | **864**  | **864** | **0** | PASS | **全項目合格 (864 passed, 0 failed / 47 ignored)**                                                                                         |

---

## 3. 静的解析 (Clippy) & ドキュメント & フォーマット結果

- **テスト**: `cargo test -j 4 --workspace --lib --tests` / `cargo test -j 4 --workspace --doc` → **864 passed, 0 failed (47 ignored)**
- **Clippy**: `cargo clippy -j 4 --workspace --all-targets -- -D warnings` → **エラー・警告 0 件 (Clean)**
- **Rustdoc**: `RUSTDOCFLAGS="-D warnings" cargo doc -j 4 --workspace --no-deps --document-private-items` → **リンク切れ・構文警告 0 件 / 公開要素網羅率 100.0% (Clean)**
- **rustfmt**: `cargo fmt --check` → **フォーマット違反 0 件 (Clean)**
