# vivivi: Test Execution Report (TEST_REPORT)

This document records the unit test, public API integration test, doctest, and static analysis results across the 6-crate `vivivi` workspace.

---

## 1. Overall Summary

- **Execution Date**: 2026-12-28
- **Target Version**: `v1.15.1`
- **Rust Version**: rustc 1.100.1 / Cargo 1.100.1 (2024 edition)
- **Overall Result**: **All Tests Passed (926 passed, 0 failed / 47 ignored) / Clippy 0 Warnings / Rustdoc 0 Warnings (100.0% coverage) / rustfmt Passed**

---

## 2. Test Results by Crate

| Crate Name     |  Tests  | Passed  | Failed | Status | Verified Features                                                                                                                                             |
| :------------- | :-----: | :-----: | :----: | :----: | :------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `vivivi-core`  |   133   |   133   |   0    |  PASS  | GapBuffer local edits, PieceTreeBuffer (Lv.3), Undo blocks & auto-merge, undofile persistence, early charset/newline detection, bracket search, mmap, doctests |
| `vivivi-vi`    |   99    |   99    |   0    |  PASS  | Motions, operators, visual block editing, register history, macros, ex substitution, expr subst, quote text-objects, `:sort`, `]c`/`[c`, 51 doctests          |
| `vivivi-modes` |   429   |   429   |   0    |  PASS  | RFC 4180 CSV/TSV, keisen, char conv, box math, Migemo, LCS diff, Git engine (incl. untracked dir inheritance), ZIP, folding, grep, Hex, LSP, AST, 225 doctests |
| `moult-update` |   10    |   10    |   0    |  PASS  | Semver, mandatory SHA-256, ETag 304, cancel, local mock HTTP E2E, rotating `update.log`, live TLS connectivity (1 ignored), 1 doctest                         |
| `vivivi-app`   |   129   |   129   |   0    |  PASS  | Binary split tree, multi-tab, `:q`/`:qa`, TSV labels, unnamed filer, Mermaid print PDF, error guard, Git E2E, Large File Lv.3, Hex/LSP/AST, doctests (46 ign) |
| `vivivi-gui`   |   126   |   126   |   0    |  PASS  | Themes, Overview Ruler, Save As, Mermaid/SVG preview, raster image viewer, Zen/5 color noises, Diff, Sidebar Git Panel, Grep, async tree, IME, 2-pane settings, doctests |
| **Total**      | **926** | **926** | **0**  |  PASS  | **All Items Passed (926 passed, 0 failed / 47 ignored)**                                                                                                      |

---

## 3. Static Analysis (Clippy), Documentation & Formatting Results

- **Tests**: `cargo test -j 4 --workspace --lib --tests -- --test-threads=1` & `cargo test -j 4 --workspace --doc` → **926 passed, 0 failed (47 ignored)**
- **Clippy**: `cargo clippy -j 4 --workspace --all-targets -- -D warnings` → **0 errors, 0 warnings (Clean)**
- **Rustdoc**: `RUSTDOCFLAGS="-D warnings" cargo doc -j 4 --workspace --no-deps --document-private-items` → **0 broken links, 0 warnings / 100.0% public coverage (Clean)**
- **rustfmt**: `cargo fmt --check` → **0 formatting violations (Clean)**
