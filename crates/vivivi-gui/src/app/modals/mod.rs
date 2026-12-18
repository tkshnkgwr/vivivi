//! モーダルウィンドウ（ヘルプ・印刷/Diffプレビュー・クリップボード履歴・最近使ったファイル・2ペインファイラー・LSP・外部コマンド実行）描画モジュール。

mod diff_viewer;
mod git_hunk;
mod help_preview;
mod history_filer;
mod lsp_cmd;
mod markdown_preview;
mod save_as;
mod tips;

pub use diff_viewer::DiffViewerState;
pub use save_as::SaveAsDialogState;

use eframe::egui;

use super::ViviviGuiApp;

impl ViviviGuiApp {
    /// いずれかのモーダルウィンドウが開いているかどうかを返します。
    pub fn is_any_modal_open(&self) -> bool {
        self.core.show_help
            || self.core.show_preview
            || self.core.show_clipboard_hist
            || self.core.show_recent_modal
            || self.core.show_filer
            || self.core.show_cmd_exec_dialog
            || self.core.show_tips_dialog
            || self.core.show_visualize_graph
            || self.core.lsp_show_hover
            || self.core.lsp_hover_text.is_some()
            || self.core.lsp_show_diagnostics_panel
            || self.core.show_git_hunk_popup
            || self.save_as_dialog.open
            || self.diff_viewer.open
            || self.settings_dialog.is_open
            || self.mermaid_cache.viewer.open
    }

    /// 開いているすべてのモーダルウィンドウを閉じます。
    pub fn close_all_modals(&mut self) {
        self.core.show_help = false;
        self.core.show_preview = false;
        self.last_help_scroll = None;
        self.last_preview_scroll = None;
        self.core.show_clipboard_hist = false;
        self.core.show_recent_modal = false;
        self.core.lsp_hover_text = None;
        self.core.lsp_show_hover = false;
        self.core.lsp_show_diagnostics_panel = false;
        self.core.show_git_hunk_popup = false;
        self.core.show_visualize_graph = false;
        self.visualize_graph = None;
        if self.core.show_filer {
            self.core.close_filer();
        }
        if self.core.show_cmd_exec_dialog {
            self.core.close_cmd_exec_dialog();
        }
        if self.core.show_tips_dialog {
            self.core.close_tips_dialog();
        }
        self.save_as_dialog.open = false;
        self.save_as_dialog.error_message = None;
        self.diff_viewer.open = false;
        self.settings_dialog.close();
        self.mermaid_cache.close_viewer();
    }

    /// 共通 `App` コアのモーダル状態（ヘルプ・印刷プレビュー・履歴・クリップボード・ファイラー等）を
    /// フローティングウィンドウとして描画します。
    ///
    /// # 引数
    /// - `ctx`: 描画先の `egui::Context`
    pub fn render_modals(&mut self, ctx: &egui::Context) {
        let pal = self.palette();
        self.render_help_modal(ctx, &pal);
        self.render_tips_modal(ctx, &pal);
        self.render_preview_modal(ctx, &pal);
        self.render_clipboard_history_modal(ctx, &pal);
        self.render_recent_files_modal(ctx, &pal);
        self.render_filer_modal(ctx, &pal);
        self.render_lsp_hover_modal(ctx, &pal);
        self.render_lsp_diagnostics_modal(ctx, &pal);
        self.render_git_hunk_modal(ctx, &pal);
        self.render_save_as_modal(ctx, &pal);
        self.render_cmd_exec_modal(ctx, &pal);
        self.render_mermaid_viewer_modal(ctx, &pal);
        self.render_diff_viewer_modal(ctx, &pal);
    }
}
