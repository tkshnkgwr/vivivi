# vivivi: Release Guide (RELEASE)

This document describes the release workflow, version tagging, and artifact packaging procedures for `vivivi`.

---

## 1. Pre-Release Checklist

- [ ] All workspace unit, integration, and doc tests pass (`cargo test -j 4 --workspace --all-targets` and `cargo test -j 4 --workspace --doc`)
- [ ] Clippy linter reports zero warnings (`cargo clippy -j 4 --workspace --all-targets -- -D warnings`)
- [ ] Formatting is clean (`cargo fmt --check`)
- [ ] Package version is updated in `Cargo.toml`
- [ ] Changelogs updated in both `docs/ja/CHANGELOG.md` and `docs/en/CHANGELOG.md`

---

## 2. Release Build

```powershell
# Build optimized release binaries (TUI & GUI)
cargo build --release --workspace

# Verify executables
ls target/release/vivivi.exe, target/release/vivivi-gui.exe
```

---

## 3. GitHub Actions Automated Release (`.github/workflows/release.yml`)

Pushing an annotated `v*` tag (e.g., `v1.0.0`) automatically triggers GitHub Actions to:

1. Verify `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace --all-targets`.
2. Build Windows x86_64 release binaries (`vivivi.exe` and `vivivi-gui.exe`).
3. Package `vivivi-<version>-windows-x86_64.zip` (including `doc/help/`, `README`, and `LICENSE`) along with `vivivi-<version>-windows-x86_64.zip.sha256`.
4. Publish to GitHub Releases (tags without `-` are published as official Latest Releases, integrating directly with `moult-update` `:update`).
