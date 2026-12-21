//! 表示モード切替・プレビュー/PDF・タグ/マーク・ツリー/グラフ・アップデート・バージョンコマンド処理モジュール。

use crate::tui::app::App;

/// 各種表示・出力モード、タグ、折り畳み、アップデートおよびメタ情報コマンドを処理します。
pub(super) fn handle(app: &mut App, trimmed: &str) -> bool {
    // :cmdexec / :cmd (外部コマンド実行ダイアログ起動)
    if trimmed == "cmdexec" || trimmed == "cmd" {
        app.open_cmd_exec_dialog();
        app.status_message = Some("外部コマンド実行ダイアログを開きました".to_string());
        return true;
    }

    // :tips / :onepoint (OnePointTips 操作ヒントダイアログ起動)
    if trimmed == "tips" || trimmed == "onepoint" {
        app.open_tips_dialog();
        app.status_message = Some("OnePointTips を開きました".to_string());
        return true;
    }

    match trimmed {
        // --- 編集中バッファの Markdown 簡易プレビュー (:mdpreview, :mdp) ---
        "mdpreview" | "mdp" => {
            app.open_markdown_preview();
            true
        }

        // --- 大容量軽量モード手動トグル (:largemode, :large) ---
        "largemode" | "large" => {
            let next = !app.is_large_file_mode;
            app.set_large_file_mode(next);
            app.status_message = Some(if next {
                "[LargeFile] 大容量軽量モード: 有効（MiniMap/Tree-sitter/LSP/変更追跡/アウトライン等を抑制）"
                    .to_string()
            } else {
                "大容量軽量モード: 無効（通常モードへ復帰）".to_string()
            });
            true
        }

        // --- クラッシュダンプ集約保存 (:crashdump) ---
        "crashdump" => {
            match app.export_crash_dump(None) {
                Ok(Some(path)) => {
                    app.status_message = Some(format!(
                        "未保存バッファを集約ダンプしました: {}",
                        path.display()
                    ));
                }
                Ok(None) => {
                    app.status_message = Some("ダンプ対象の未保存バッファはありません".to_string());
                }
                Err(e) => {
                    app.status_message = Some(format!("クラッシュダンプ保存エラー: {e}"));
                }
            }
            true
        }

        // --- インラインCSV/TSVモードトグル (:csv, :tsv) ---
        "csv" | "tsv" => {
            let target_delim = if trimmed == "tsv" {
                vivivi_modes::Delimiter::Tab
            } else {
                vivivi_modes::Delimiter::Comma
            };
            if app.is_csv_active && app.csv_mode.options.delimiter != target_delim {
                app.csv_mode.options.delimiter = target_delim;
                app.refresh_csv_widths();
            } else {
                app.is_csv_active = !app.is_csv_active;
                if app.is_csv_active {
                    app.csv_mode.options.delimiter = target_delim;
                    app.refresh_csv_widths();
                }
            }
            let status = if app.is_csv_active {
                match app.csv_mode.options.delimiter {
                    vivivi_modes::Delimiter::Comma => {
                        "CSV モード: 有効 [CSV] (カンマ区切り表形式表示)"
                    }
                    vivivi_modes::Delimiter::Tab => {
                        "TSV モード: 有効 [TSV] (タブ区切り表形式表示)"
                    }
                }
            } else {
                match app.csv_mode.options.delimiter {
                    vivivi_modes::Delimiter::Comma => "CSV モード: 無効 (通常テキスト表示)",
                    vivivi_modes::Delimiter::Tab => "TSV モード: 無効 (通常テキスト表示)",
                }
            };
            app.status_message = Some(status.to_string());
            true
        }

        // --- 罫線モードトグル (:keisen) ---
        "keisen" => {
            app.keisen_mode.toggle();
            let status = if app.keisen_mode.is_active {
                "罫線モード: 有効 [罫線] (Ctrl+矢印で描画・十字自動結合, F5で終了)"
            } else {
                "罫線モード: 無効"
            };
            app.status_message = Some(status.to_string());
            true
        }

        // --- 2ペイン インラインファイラー (:filer [path], :explore [path]) ---
        "filer" | "explore" => {
            app.open_filer(None);
            true
        }
        _ if trimmed.starts_with("filer ") || trimmed.starts_with("explore ") => {
            let path_str = trimmed
                .strip_prefix("filer ")
                .or_else(|| trimmed.strip_prefix("explore "))
                .unwrap_or("")
                .trim();
            let path = std::path::Path::new(path_str);
            app.open_filer(Some(path));
            true
        }

        // --- 印刷プレビュー (:preview [幅], :print [幅]) ---
        cmd if cmd == "preview"
            || cmd == "print"
            || cmd.starts_with("preview ")
            || cmd.starts_with("print ") =>
        {
            let width_arg = trimmed
                .strip_prefix("preview")
                .or_else(|| trimmed.strip_prefix("print"))
                .unwrap_or("")
                .trim();
            if width_arg.is_empty() {
                app.open_print_preview(None);
            } else {
                match width_arg.parse::<usize>() {
                    Ok(cols) => {
                        app.open_print_preview(Some(cols));
                    }
                    Err(_) => {
                        app.status_message = Some(format!(
                            "横幅の指定が不正です: '{width_arg}' (例: :preview 120)"
                        ));
                    }
                }
            }
            true
        }

        // --- PDF直接出力 (:pdf [path]) ---
        cmd if cmd == "pdf" || cmd.starts_with("pdf ") => {
            let path_arg = trimmed.strip_prefix("pdf").unwrap_or("").trim();
            let target = if path_arg.is_empty() {
                None
            } else {
                Some(path_arg)
            };
            if let Err(e) = app.export_pdf(target) {
                app.status_message = Some(format!("PDF出力エラー: {e}"));
            }
            true
        }

        // --- タグジャンプ & タグ生成 (:tag <name>, :tags, :maketags, :tags gen) ---
        _ if trimmed.starts_with("tag ") => {
            let tag = trimmed
                .strip_prefix("tag ")
                .unwrap_or("")
                .trim()
                .to_string();
            let res = app.vi.execute(
                &vivivi_vi::ViCommand::TagJump(Some(tag)),
                &mut app.buffer,
                &mut app.cursor,
            );
            app.status_message = res.message;
            true
        }
        "tags" => {
            let res = app.vi.execute(
                &vivivi_vi::ViCommand::ListTags,
                &mut app.buffer,
                &mut app.cursor,
            );
            app.status_message = res.message;
            true
        }
        "maketags" | "tags gen" | "tags generate" => {
            let pm = vivivi_modes::ProjectManager::new(".");
            match pm.generate_tags() {
                Ok(count) => {
                    app.status_message = Some(format!(
                        "tags ファイルを生成しました ({count} 件のシンボル)"
                    ));
                }
                Err(e) => {
                    app.status_message = Some(format!("tags 生成エラー: {e}"));
                }
            }
            true
        }

        // --- マーク一覧表示 (:marks) ---
        "marks" => {
            let res = app.vi.execute(
                &vivivi_vi::ViCommand::ListMarks,
                &mut app.buffer,
                &mut app.cursor,
            );
            app.status_message = res.message;
            true
        }

        // --- 永続Undo手動保存 (:undofile) ---
        "undofile" => {
            if let Some(ref path) = app.file_path {
                match app.buffer.save_undofile(path) {
                    Ok(()) => {
                        app.status_message = Some(format!(
                            "永続 undofile を保存しました: .<filename>.undofile ({})",
                            path.display()
                        ));
                    }
                    Err(e) => {
                        app.status_message = Some(format!("undofile 保存エラー: {e}"));
                    }
                }
            } else {
                app.status_message =
                    Some("ファイル名のないバッファは undofile を保存できません".to_string());
            }
            true
        }

        // --- コード折り畳み自動検出 (:fold, :foldindent) ---
        "fold" | "foldindent" => {
            let content = app.buffer.to_string();
            app.vi.fold_manager.compute_indent_folds(&content, 4);
            let count = app.vi.fold_manager.folds.len();
            app.status_message = Some(format!(
                "コード折り畳み: {count} 箇所のブロックを検出しました (zc:閉じる, zo:開く, za:トグル)"
            ));
            true
        }

        // --- サイドバー / ファイルツリー (:tree, :Explore) ---
        "tree" | "Explore" => {
            app.toggle_tree_request = true;
            app.status_message = Some("ファイルツリーの表示をトグルしました".to_string());
            true
        }

        // --- プロジェクト可視化グラフ (:visualize, :graph) ---
        "visualize" | "graph" => {
            app.show_visualize_graph = !app.show_visualize_graph;
            let status = if app.show_visualize_graph {
                "プロジェクト可視化グラフを開きました (Esc でエディタに戻る)"
            } else {
                "プロジェクト可視化グラフを閉じました"
            };
            app.status_message = Some(status.to_string());
            true
        }

        // --- 自動アップデート (:checkupdate, :update, :restart) ---
        "checkupdate" | "checkup" => {
            app.status_message = Some("🔄 アップデートを確認中...".to_string());
            app.check_for_updates(true);
            true
        }
        "update" | "upgrade" => {
            if app.download_update() {
                app.status_message =
                    Some("🔄 新バージョンのダウンロードを開始しました...".to_string());
            } else {
                match app.update_status() {
                    moult_update::UpdateStatus::ReadyToApply { ref release, .. } => {
                        app.status_message = Some(format!(
                            "✨ v{} はダウンロード済みです。反映するには ':restart' を実行してください",
                            release.version
                        ));
                    }
                    moult_update::UpdateStatus::Downloading { .. } => {
                        app.status_message = Some("🔄 現在ダウンロード中です...".to_string());
                    }
                    _ => {
                        app.status_message = Some(
                            "利用可能な更新がありません。':checkupdate' で確認してください"
                                .to_string(),
                        );
                    }
                }
            }
            true
        }
        "restart" => match app.apply_update_for_graceful_restart_forced(false) {
            Ok(_) => {
                app.should_quit = true;
                true
            }
            Err(e) => {
                app.status_message = Some(e);
                true
            }
        },
        "restart!" => match app.apply_update_for_graceful_restart_forced(true) {
            Ok(_) => {
                app.should_quit = true;
                true
            }
            Err(e) => {
                app.status_message = Some(e);
                true
            }
        },
        "updatecancel" => {
            app.cancel_update_download();
            true
        }
        "updateskip" => {
            if let Err(e) = app.skip_available_update() {
                app.status_message = Some(e);
            }
            true
        }
        "updateweb" | "updatenotes" => match app.open_release_page() {
            Ok(url) => {
                app.status_message = Some(format!("🌐 リリースページを開きました: {url}"));
                true
            }
            Err(e) => {
                app.status_message = Some(e);
                true
            }
        },

        // --- Zed 風 Git 統合 (:gitdiff, :hunk, :gitnext, :gitprev, :gitrevert, :gitadd, :gitunstage, :gitstatus) ---
        "gitdiff" | "hunk" => {
            app.open_git_hunk_popup();
            true
        }
        "gitnext" => {
            app.jump_next_git_hunk();
            true
        }
        "gitprev" => {
            app.jump_prev_git_hunk();
            true
        }
        "gitrevert" | "hunkrevert" => {
            if let Err(e) = app.revert_git_hunk(None) {
                app.status_message = Some(e);
            }
            true
        }
        "gitadd" | "gitstage" => {
            if let Err(e) = app.stage_current_file() {
                app.status_message = Some(e);
            }
            true
        }
        "gitunstage" => {
            if let Err(e) = app.unstage_current_file() {
                app.status_message = Some(e);
            }
            true
        }
        "gitstatus" => {
            app.sync_git_diff_if_dirty();
            if let Some(ref snap) = app.git_snapshot {
                let sum = app.git_diff_summary;
                app.status_message = Some(format!(
                    "🔀 Git: {} | 変更ファイル: {}件 | 現在ファイル: +{} -{} ({} Hunks)",
                    snap.branch,
                    snap.file_statuses.len(),
                    sum.added,
                    sum.deleted,
                    sum.hunk_count
                ));
            } else {
                app.status_message = Some("Git リポジトリ外です".to_string());
            }
            #[cfg(not(test))]
            app.request_git_refresh(None);
            true
        }

        // --- バージョン情報表示 (:version, :ver) ---
        "version" | "ver" => {
            let pkg_version = env!("CARGO_PKG_VERSION");
            let os = std::env::consts::OS;
            let arch = std::env::consts::ARCH;
            app.status_message = Some(format!(
                "vivivi v{pkg_version} ({os}/{arch}) - ViVi & OpenViVi Rust Rebuild"
            ));
            true
        }

        _ => false,
    }
}
