# vivivi: Test Execution Report (TEST_REPORT)

This document records the unit test, public API integration test, doctest, and static analysis results across the 6-crate `vivivi` workspace.

---

## 1. Overall Summary

- **Execution Date**: 2026-12-14
- **Target Version**: `v1.4.0`
- **Rust Version**: rustc 1.100.0 / Cargo 1.100.0 (2024 edition)
- **Overall Result**: **All Tests Passed (858 passed, 0 failed / 46 ignored doctests in vivivi-app) / Clippy 0 Warnings / Rustdoc 0 Warnings (100.0% coverage) / rustfmt Passed**

---

## 2. Test Results by Crate

| Crate Name     |  Tests  | Passed  | Failed | Status | Verified Features                                                                                                                                             |
| :------------- | :-----: | :-----: | :----: | :----: | :------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `vivivi-core`  |   132   |   132   |   0    |  PASS  | GapBuffer local edits, Undo blocks & auto-merge, undofile persistence, early charset/newline detection, bracket search, mmap large files, doctests            |
| `vivivi-vi`    |   98    |   98    |   0    |  PASS  | Motions, operators, visual block editing, register history, macros, ex substitution, expr subst, quote text-objects, `:sort`, `]c`/`[c`, 50 doctests          |
| `vivivi-modes` |   416   |   416   |   0    |  PASS  | RFC 4180 CSV, keisen joining, char conv, box math, Migemo, LCS diff, Zed-style Git engine, folding, grep, trimming, Hex, LSP, Tree-sitter AST, 224 doctests   |
| `moult-update` |    9    |    9    |   0    |  PASS  | Semver comparison, mandatory SHA-256, ETag 304 cache, cancel, local mock HTTP server E2E, Windows in-place binary swap & cleanup, 1 doctest                   |
| `vivivi-app`   |   116   |   116   |   0    |  PASS  | Binary split tree, multi-tab, `:q`/`:qa` split, Windows keys, external piping, unsaved restart guard, Git integration E2E, Hex/LSP/AST, doctests (46 ignored) |
| `vivivi-gui`   |   87    |   87    |   0    |  PASS  | 5 themes, custom grid, minimap, sidebar right-click, Git integration UI, Windows IME auto-control, particles, 2-pane settings, 2D graph, doctests             |
| **Total**      | **858** | **858** | **0**  |  PASS  | **All Items Passed (858 passed, 0 failed / 46 ignored)**                                                                                                      |

---

## 3. Static Analysis (Clippy), Documentation & Formatting Results

- **Tests**: `cargo test -j 4 --workspace --lib --tests` & `cargo test -j 4 --workspace --doc` → **858 passed, 0 failed (46 ignored)**
- **Clippy**: `cargo clippy -j 4 --workspace --all-targets -- -D warnings` → **0 errors, 0 warnings (Clean)**
- **Rustdoc**: `RUSTDOCFLAGS="-D warnings" cargo doc -j 4 --workspace --no-deps --document-private-items` → **0 broken links, 0 warnings / 100.0% public coverage (Clean)**
- **rustfmt**: `cargo fmt --check` → **0 formatting violations (Clean)**
