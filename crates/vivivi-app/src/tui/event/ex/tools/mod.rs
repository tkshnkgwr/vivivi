//! 外部ツール、プレビュー、検索およびナビゲーションコマンド処理モジュール (`:grep`, `:diff`, `:tags`, `:todo` など)。

mod diff_and_grep;
mod lsp_and_ast;
mod views_and_meta;

use crate::tui::app::App;

/// ツール・プレビュー・検索関連の ex コマンドを処理します。
///
/// コマンドを処理した場合は `true`、合致しなかった場合は `false` を返します。
pub(crate) fn handle_tools_command(app: &mut App, trimmed: &str) -> bool {
    if lsp_and_ast::handle(app, trimmed) {
        return true;
    }
    if diff_and_grep::handle(app, trimmed) {
        return true;
    }
    views_and_meta::handle(app, trimmed)
}
