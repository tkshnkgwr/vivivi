# vivivi: リリース手順書 (RELEASE)

本書は、`vivivi` のリリース手順、バージョンタグ付与、およびビルド成果物のパッケージング手順を定めます。

---

## 1. リリース前チェックリスト

- [ ] すべてのテストが成功すること (`cargo test -j 4 --workspace --all-targets` および `cargo test -j 4 --workspace --doc`)
- [ ] Clippy の警告が 0 件であること (`cargo clippy -j 4 --workspace --all-targets -- -D warnings`)
- [ ] コードフォーマットが整っていること (`cargo fmt --check`)
- [ ] `Cargo.toml` のバージョン番号が更新されていること
- [ ] `docs/ja/CHANGELOG.md` および `docs/en/CHANGELOG.md` に更新内容が記載されていること

---

## 2. リリースビルド手順

```powershell
# 最適化リリースバイナリ（TUI & GUI）のビルド
cargo build --release --workspace

# 生成された実行ファイルの確認
ls target/release/vivivi.exe, target/release/vivivi-gui.exe
```

---

## 3. GitHub Actions 自動リリース (`.github/workflows/release.yml`)

`v*` 形式の注釈付きタグ（例: `v1.0.0`）を Push するか、`workflow_dispatch` で対象タグ名（`inputs.tag`）を指定して手動実行すると、GitHub Actions が対象タグをチェックアウトして以下を実行します。

1. **`verify` ジョブ**: `cargo fmt --check` / `cargo clippy --workspace --all-targets -- -D warnings` / `cargo test --workspace --all-targets` / `cargo test --workspace --doc` / `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --document-private-items` を検証
2. **`build-release` ジョブ**（`verify` と並列実行）: タグと `Cargo.toml` バージョンの一致検証後、Windows x86_64 リリースビルド（`vivivi.exe` / `vivivi-gui.exe`）を実行し、ポータブルアーカイブ `vivivi-<version>-windows-x86_64.zip`（`doc/help/`・`README`・`LICENSE` 同梱）および `.sha256` を生成
3. **`publish-release` ジョブ**（両ジョブ完了後）: GitHub Releases へ自動公開（タグ名に `-` を含まない場合は正式版 Latest Release として公開、`moult-update` の `:update` 自己更新と自動連携）
