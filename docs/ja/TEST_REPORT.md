# vivivi: テスト実行報告書 (TEST_REPORT)

本書は、`vivivi` ワークスペース（全6クレート）の単体テスト、公開API統合テスト、ドキュメンテーションテスト、および静的解析の実行結果を記録したレポートです。

---

## 1. 総合検証サマリー

- **実行日時**: 2026-12-29
- **対象バージョン**: `v1.17.0`
- **Rust バージョン**: rustc 1.100.1 / Cargo 1.100.1 (2024 edition)
- **総合結果**: **全テスト合格 (926 passed, 0 failed / 47 ignored) / Clippy 警告 0 件 / Rustdoc 警告 0 件 (網羅率 100.0%) / フォーマット合格**

---

## 2. クレート別テスト結果

| クレート名     | テスト数 |  成功   | 失敗  | 状態 | 主な検証内容                                                                                                                                      |
| :------------- | :------: | :-----: | :---: | :--: | :------------------------------------------------------------------------------------------------------------------------------------------------ |
| `vivivi-core`  |   133    |   133   |   0   | PASS | GapBuffer局所編集、PieceTreeBuffer(Lv.3)、Undoブロック・マージ、undofile永続化、文字コード/改行早期判別、括弧探索、mmap大容量、全doctest          |
| `vivivi-vi`    |    99    |    99   |   0   | PASS | モーション、オペレータ、矩形選択編集、レジスタ履歴、マクロ、ex置換、式置換、引用符オブジェクト、`:sort`、`]c`/`[c`、全51件doctest                 |
| `vivivi-modes` |   429    |   429   |   0   | PASS | RFC 4180 CSV/TSV、罫線結合、文字変換、BOX集計、Migemo、LCS Diff、Git統合(未追跡親継承含む)、ZIP閲覧、Folding、Grep、Trim、Hex、LSP、AST、全225件doctest |
| `moult-update` |    10    |    10   |   0   | PASS | SemVer比較、SHA-256必須検証、ETag 304、DLキャンセル、ローカルモックHTTP E2E、ログローテーション、実機TLS疎通(1 ignore)、1件doctest                |
| `vivivi-app`   |   129    |   129   |   0   | PASS | 二分木分割、マルチタブ、`:q`/`:qa`、TSV表記、無名ファイラー、Mermaid印刷PDF、エラー誤爆防止、Git統合E2E、巨大ファイルLv.3、Hex/LSP/AST、doctest (46 ignore) |
| `vivivi-gui`   |   126    |   126   |   0   | PASS | テーマ、Overview Ruler、Save As、Mermaid/SVGプレビュー、ラスター画像ビューア、Zen/カラーノイズ5種、Diff、サイドバーGitパネル、Grep、非同期ツリー、IME、2ペイン設定、doctest |
| **合計**       | **926**  | **926** | **0** | PASS | **全項目合格 (926 passed, 0 failed / 47 ignored)**                                                                                                |

---

## 3. 静的解析 (Clippy) & ドキュメント & フォーマット結果

- **テスト**: `cargo test -j 4 --workspace --lib --tests -- --test-threads=1` / `cargo test -j 4 --workspace --doc` → **926 passed, 0 failed (47 ignored)**
- **Clippy**: `cargo clippy -j 4 --workspace --all-targets -- -D warnings` → **エラー・警告 0 件 (Clean)**
- **Rustdoc**: `RUSTDOCFLAGS="-D warnings" cargo doc -j 4 --workspace --no-deps --document-private-items` → **リンク切れ・構文警告 0 件 / 公開要素網羅率 100.0% (Clean)**
- **rustfmt**: `cargo fmt --check` → **フォーマット違反 0 件 (Clean)**
