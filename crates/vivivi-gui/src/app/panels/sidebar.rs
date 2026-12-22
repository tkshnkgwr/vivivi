//! 左サイドバー（ファイルツリー / アウトライン）描画モジュール。

use eframe::egui;
use egui::{Color32, Frame, Margin, Sense, Vec2};
use std::path::PathBuf;

use super::super::{SidebarTab, ViviviGuiApp};

/// サイドバーの 1 行（ファイルツリー／アウトライン共通）描画用パラメータ。
struct SidebarTreeRowSpec<'a> {
    depth: usize,
    expanded: Option<bool>,
    reserve_chevron_space: bool,
    icon: &'a str,
    file_icon: Option<(
        super::icon_renderer::FileIconKind,
        vivivi_app::config::IconTheme,
    )>,
    label: &'a str,
    text_color: Color32,
    icon_color: Color32,
    is_active: bool,
    badge: Option<(&'a str, Color32)>,
}

/// Zed 風のサイドバー 1 行（全幅ホバーハイライト・アクティブ上下枠線・縦インデントガイド・指カーソル・全幅クリック）を描画します。
fn render_sidebar_tree_row(
    ui: &mut egui::Ui,
    pal: &crate::theme::GuiPalette,
    spec: SidebarTreeRowSpec<'_>,
) -> egui::Response {
    const ROW_HEIGHT: f32 = 22.0;
    const INDENT_STEP: f32 = 14.0;
    const LEFT_PAD: f32 = 6.0;
    const CHEVRON_SLOT: f32 = 14.0;

    let row_width = ui.available_width().max(1.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(row_width, ROW_HEIGHT), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);

    let painter = ui.painter_at(rect);
    if spec.is_active {
        painter.rect_filled(rect, 0.0, pal.bg_selection);
        painter.hline(
            rect.left()..=rect.right(),
            rect.top() + 0.5,
            egui::Stroke::new(1.0_f32, pal.accent_blue),
        );
        painter.hline(
            rect.left()..=rect.right(),
            rect.bottom() - 0.5,
            egui::Stroke::new(1.0_f32, pal.accent_blue),
        );
    } else if response.hovered() {
        painter.rect_filled(rect, 0.0, pal.bg_hover);
    }

    // 階層インデントごとの縦ガイド線（Zed 風）
    let indent_base_x = rect.left() + LEFT_PAD;
    for lvl in 0..spec.depth {
        let gx = indent_base_x + (lvl as f32) * INDENT_STEP + 5.0;
        painter.line_segment(
            [
                egui::Pos2::new(gx, rect.top()),
                egui::Pos2::new(gx, rect.bottom()),
            ],
            egui::Stroke::new(1.0_f32, pal.border),
        );
    }

    let mut x = indent_base_x + (spec.depth as f32) * INDENT_STEP;
    let cy = rect.center().y;

    // フォルダ開閉シェブロン（v / >）または揃え用スロット
    if let Some(is_expanded) = spec.expanded {
        let cx = x + 5.0;
        let chevron_stroke = egui::Stroke::new(1.4_f32, pal.fg_dimmed);
        if is_expanded {
            painter.line_segment(
                [
                    egui::Pos2::new(cx - 3.0, cy - 1.5),
                    egui::Pos2::new(cx, cy + 2.0),
                ],
                chevron_stroke,
            );
            painter.line_segment(
                [
                    egui::Pos2::new(cx, cy + 2.0),
                    egui::Pos2::new(cx + 3.0, cy - 1.5),
                ],
                chevron_stroke,
            );
        } else {
            painter.line_segment(
                [
                    egui::Pos2::new(cx - 1.5, cy - 3.0),
                    egui::Pos2::new(cx + 2.0, cy),
                ],
                chevron_stroke,
            );
            painter.line_segment(
                [
                    egui::Pos2::new(cx + 2.0, cy),
                    egui::Pos2::new(cx - 1.5, cy + 3.0),
                ],
                chevron_stroke,
            );
        }
        x += CHEVRON_SLOT;
    } else if spec.reserve_chevron_space {
        x += CHEVRON_SLOT;
    }

    // アイコン描画（ベクターテーマまたは絵文字／記号テキスト）
    if let Some((kind, theme)) = spec.file_icon {
        let icon_rect =
            egui::Rect::from_center_size(egui::Pos2::new(x + 8.0, cy), Vec2::new(15.0, 15.0));
        super::icon_renderer::paint_file_icon(
            &painter,
            icon_rect,
            kind,
            theme,
            pal,
            (!spec.icon.is_empty()).then_some(spec.icon),
        );
        x += 20.0;
    } else if !spec.icon.is_empty() {
        let icon_galley = painter.layout_no_wrap(
            spec.icon.to_string(),
            egui::FontId::proportional(13.0),
            spec.icon_color,
        );
        let icon_pos = egui::Pos2::new(x, cy - icon_galley.size().y * 0.5);
        let icon_w = icon_galley.size().x;
        painter.galley(icon_pos, icon_galley, spec.icon_color);
        x += icon_w.max(15.0) + 5.0;
    }

    // ラベル描画
    let label_galley = painter.layout_no_wrap(
        spec.label.to_string(),
        egui::FontId::proportional(13.0),
        spec.text_color,
    );
    let label_pos = egui::Pos2::new(x, cy - label_galley.size().y * 0.5);
    painter.galley(label_pos, label_galley, spec.text_color);

    // 右端 Git ステータスバッジ描画 (M / U / A / R / !)
    if let Some((badge_text, badge_color)) = spec.badge
        && !badge_text.is_empty()
    {
        let badge_galley = painter.layout_no_wrap(
            badge_text.to_string(),
            egui::FontId::proportional(11.0),
            badge_color,
        );
        let badge_pos = egui::Pos2::new(
            rect.right() - badge_galley.size().x - 6.0,
            cy - badge_galley.size().y * 0.5,
        );
        painter.galley(badge_pos, badge_galley, badge_color);
    }

    response
}

/// Git ステータスに応じたテキスト色と右端バッジを返します。
pub(super) fn git_row_style(
    pal: &crate::theme::GuiPalette,
    status: Option<vivivi_modes::GitFileStatus>,
) -> (Color32, Option<(&'static str, Color32)>) {
    match status {
        Some(st @ vivivi_modes::GitFileStatus::Modified) => {
            (pal.accent_yellow, Some((st.badge(), pal.accent_yellow)))
        }
        Some(
            st @ (vivivi_modes::GitFileStatus::Untracked | vivivi_modes::GitFileStatus::Added),
        ) => (pal.accent_green, Some((st.badge(), pal.accent_green))),
        Some(
            st @ (vivivi_modes::GitFileStatus::Deleted | vivivi_modes::GitFileStatus::Conflicted),
        ) => (pal.accent_red, Some((st.badge(), pal.accent_red))),
        Some(st @ vivivi_modes::GitFileStatus::Renamed) => {
            (pal.accent_cyan, Some((st.badge(), pal.accent_cyan)))
        }
        Some(vivivi_modes::GitFileStatus::Ignored) => (pal.fg_dimmed, None),
        None => (pal.fg_text, None),
    }
}

/// Files ツリーのファイル行用右クリックコンテキストメニューを描画します。
fn attach_file_context_menu(
    row_resp: &egui::Response,
    path: &std::path::Path,
    file_to_open: &mut Option<PathBuf>,
    file_to_open_in_new_tab: &mut Option<PathBuf>,
    file_to_stage: &mut Option<PathBuf>,
    can_stage: bool,
) {
    row_resp.context_menu(|ui| {
        if ui.button("📑 新しいタブで開く").clicked() {
            *file_to_open_in_new_tab = Some(path.to_path_buf());
            ui.close();
        }
        if ui.button("📄 開く").clicked() {
            *file_to_open = Some(path.to_path_buf());
            ui.close();
        }
        if can_stage {
            ui.separator();
            if super::ui_icons::ui_icon_button(
                ui,
                super::ui_icons::UiIcon::Plus,
                "Git ステージング (git add)",
            )
            .clicked()
            {
                *file_to_stage = Some(path.to_path_buf());
                ui.close();
            }
        }
    });
}

/// Files ツリーのフォルダ行用右クリックコンテキストメニューを描画します。
fn attach_folder_context_menu(
    row_resp: &egui::Response,
    path: &std::path::Path,
    dir_to_navigate: &mut Option<PathBuf>,
) {
    row_resp.context_menu(|ui| {
        if ui.button("📂 フォルダを開く（ルートに設定）").clicked() {
            *dir_to_navigate = Some(path.to_path_buf());
            ui.close();
        }
    });
}

impl ViviviGuiApp {
    /// 2. ファイルツリー / アウトライン用折りたたみサイドバーの描画
    ///
    /// # 引数
    /// - `ui`: 描画先の `egui::Ui`
    pub fn render_sidebar(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        if !self.sidebar_open {
            return;
        }

        egui::Panel::left("sidebar_panel")
            .frame(Frame::NONE.fill(pal.bg_panel).inner_margin(Margin::same(6)))
            .default_size(self.sidebar_width)
            .size_range(160.0..=450.0)
            .resizable(true)
            .show(ui, |ui| {
                ui.style_mut().interaction.selectable_labels = false;
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    ui.spacing_mut().button_padding.x = 2.0;
                    if super::ui_icons::ui_icon_selectable(
                        ui,
                        self.sidebar_tab == SidebarTab::Files,
                        super::ui_icons::UiIcon::Folder,
                        "Files",
                    )
                    .clicked()
                    {
                        self.sidebar_tab = SidebarTab::Files;
                    }
                    let search_tab_label = if self.is_menu_japanese() {
                        "検索"
                    } else {
                        "Search"
                    };
                    if super::ui_icons::ui_icon_selectable(
                        ui,
                        self.sidebar_tab == SidebarTab::Search,
                        super::ui_icons::UiIcon::Search,
                        search_tab_label,
                    )
                    .clicked()
                    {
                        self.open_grep_search();
                    }
                    if super::ui_icons::ui_icon_selectable(
                        ui,
                        self.sidebar_tab == SidebarTab::Outline,
                        super::ui_icons::UiIcon::Outline,
                        "Outline",
                    )
                    .clicked()
                    {
                        self.sidebar_tab = SidebarTab::Outline;
                        self.core.sync_outline_if_dirty();
                    }
                    if super::ui_icons::ui_icon_selectable(
                        ui,
                        self.sidebar_tab == SidebarTab::Git,
                        super::ui_icons::UiIcon::GitBranch,
                        "Git",
                    )
                    .clicked()
                    {
                        self.sidebar_tab = SidebarTab::Git;
                        if self.core.git_snapshot.is_none() {
                            self.core
                                .request_git_refresh(Some(self.current_dir.clone()));
                        }
                    }
                });

                ui.separator();

                match self.sidebar_tab {
                    SidebarTab::Files => {
                        egui::ScrollArea::vertical().show(ui, |ui| self.render_files_tab(ui, &pal));
                    }
                    SidebarTab::Search => self.render_search_tab(ui, &pal),
                    SidebarTab::Outline => {
                        egui::ScrollArea::vertical()
                            .show(ui, |ui| self.render_outline_tab(ui, &pal));
                    }
                    SidebarTab::Git => self.render_git_tab(ui, &pal),
                }
            });
    }

    /// サイドバーの Files（ファイルツリー）タブを描画します。
    fn render_files_tab(&mut self, ui: &mut egui::Ui, pal: &crate::theme::GuiPalette) {
        let mut manual_refresh_clicked = false;
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("PROJECT EXPLORER")
                    .color(pal.fg_dimmed)
                    .size(11.0),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.async_tree.is_silent_refreshing() {
                    ui.add(egui::Spinner::new().size(12.0));
                } else {
                    let (icon_rect, resp) =
                        ui.allocate_exact_size(egui::Vec2::splat(18.0), egui::Sense::click());
                    let btn = resp
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text("ファイル一覧を更新 (裏での追加・削除を反映)");
                    if ui.is_rect_visible(icon_rect) {
                        let color = if btn.hovered() {
                            pal.fg_text
                        } else {
                            pal.fg_dimmed
                        };
                        super::ui_icons::paint_ui_icon(
                            ui.painter(),
                            icon_rect,
                            super::ui_icons::UiIcon::Sync,
                            color,
                        );
                    }
                    if btn.clicked() {
                        manual_refresh_clicked = true;
                    }
                }
            });
        });
        if manual_refresh_clicked {
            self.refresh_sidebar_files();
        }
        ui.add_space(4.0);

        let current_dir_name = self
            .current_dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("workspace");

        ui.label(
            egui::RichText::new(format!("📂 {}", current_dir_name))
                .strong()
                .color(pal.fg_text),
        );

        let mut dir_to_navigate: Option<PathBuf> = None;
        let mut dir_to_toggle: Option<PathBuf> = None;
        let mut file_to_open: Option<PathBuf> = None;
        let mut file_to_open_in_new_tab: Option<PathBuf> = None;
        let mut file_to_stage: Option<PathBuf> = None;
        let in_git_repo = self.core.git_snapshot.is_some();

        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;

            // 親ディレクトリ (..) への移動リンク
            if let Some(parent) = self.current_dir.parent() {
                let parent_path = parent.to_path_buf();
                let up_resp = render_sidebar_tree_row(
                    ui,
                    pal,
                    SidebarTreeRowSpec {
                        depth: 0,
                        expanded: None,
                        reserve_chevron_space: false,
                        icon: "⬆",
                        file_icon: None,
                        label: "..",
                        text_color: pal.accent_blue,
                        icon_color: pal.accent_blue,
                        is_active: false,
                        badge: None,
                    },
                );
                if up_resp.clicked() {
                    dir_to_navigate = Some(parent_path);
                }
            }

            // 非同期走査ステータスに応じた耐障害表示（サイレント更新中は既存リストをチラつきなく維持）
            match &self.async_tree.status {
                crate::app::async_tree::ScanStatus::Scanning { .. }
                    if !self.async_tree.is_silent_refreshing() =>
                {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(
                            egui::RichText::new("読み込み中...")
                                .color(pal.accent_blue)
                                .size(11.0),
                        );
                    });
                    ui.add_space(2.0);
                }
                crate::app::async_tree::ScanStatus::Scanning { .. } => {}
                crate::app::async_tree::ScanStatus::Timeout => {
                    ui.label(
                        egui::RichText::new("⚠️ 読込タイムアウト (2.0s)")
                            .color(pal.accent_yellow)
                            .size(11.0),
                    );
                    ui.label(
                        egui::RichText::new("クラウド/SMB共有が遅延しています")
                            .color(pal.fg_dimmed)
                            .size(10.0),
                    );
                    if super::ui_icons::ui_icon_button(ui, super::ui_icons::UiIcon::Sync, "再試行")
                        .clicked()
                    {
                        self.async_tree.request_scan(self.current_dir.clone());
                    }
                    ui.add_space(4.0);
                }
                crate::app::async_tree::ScanStatus::Error(err) => {
                    ui.label(
                        egui::RichText::new(format!("⚠️ {err}"))
                            .color(pal.accent_red)
                            .size(11.0),
                    );
                    if super::ui_icons::ui_icon_button(ui, super::ui_icons::UiIcon::Sync, "再試行")
                        .clicked()
                    {
                        self.async_tree.request_scan(self.current_dir.clone());
                    }
                    ui.add_space(4.0);
                }
                _ => {}
            }

            let icon_theme = self.core.config.appearance.gui.icon_theme;
            let visible_rows = self.async_tree.visible_rows();
            if !visible_rows.is_empty() {
                for row in visible_rows {
                    let icon = if row.is_dir {
                        if row.is_expanded { "📂" } else { "📁" }
                    } else if row.is_cloud_placeholder {
                        "☁"
                    } else if row.is_symlink {
                        "🔗"
                    } else {
                        super::file_icon_for_path(&row.path)
                    };
                    let file_icon = if row.is_cloud_placeholder || row.is_symlink {
                        None
                    } else {
                        Some((
                            super::icon_renderer::classify_file_icon(
                                &row.path,
                                row.is_dir,
                                row.is_expanded,
                            ),
                            icon_theme,
                        ))
                    };
                    let label = if row.is_loading {
                        format!("{} (読込中...)", row.name)
                    } else {
                        row.name
                    };
                    let is_active = !row.is_dir && self.core.file_path.as_ref() == Some(&row.path);
                    let git_st = self.core.git_status_for_path(&row.path);
                    let (row_text_color, row_badge) = git_row_style(pal, git_st);
                    let row_resp = ui
                        .push_id(&row.path, |ui| {
                            render_sidebar_tree_row(
                                ui,
                                pal,
                                SidebarTreeRowSpec {
                                    depth: row.depth,
                                    expanded: row.is_dir.then_some(row.is_expanded),
                                    reserve_chevron_space: true,
                                    icon,
                                    file_icon,
                                    label: &label,
                                    text_color: row_text_color,
                                    icon_color: if row.is_dir {
                                        pal.accent_blue
                                    } else {
                                        pal.fg_dimmed
                                    },
                                    is_active,
                                    badge: if row.is_dir { None } else { row_badge },
                                },
                            )
                        })
                        .inner;

                    if !row.is_dir {
                        attach_file_context_menu(
                            &row_resp,
                            &row.path,
                            &mut file_to_open,
                            &mut file_to_open_in_new_tab,
                            &mut file_to_stage,
                            in_git_repo,
                        );
                    } else {
                        attach_folder_context_menu(&row_resp, &row.path, &mut dir_to_navigate);
                    }

                    if row_resp.clicked() {
                        if row.is_dir {
                            dir_to_toggle = Some(row.path);
                        } else {
                            file_to_open = Some(row.path);
                        }
                    }
                }
            } else {
                for path in &self.cached_files {
                    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("?");
                    let is_dir = path.is_dir();
                    let icon = if is_dir {
                        "📁"
                    } else {
                        super::file_icon_for_path(path)
                    };
                    let file_icon = Some((
                        super::icon_renderer::classify_file_icon(path, is_dir, false),
                        icon_theme,
                    ));
                    let is_active = !is_dir && self.core.file_path.as_ref() == Some(path);
                    let git_st = self.core.git_status_for_path(path);
                    let (row_text_color, row_badge) = git_row_style(pal, git_st);
                    let row_resp = ui
                        .push_id(path, |ui| {
                            render_sidebar_tree_row(
                                ui,
                                pal,
                                SidebarTreeRowSpec {
                                    depth: 0,
                                    expanded: is_dir.then_some(false),
                                    reserve_chevron_space: true,
                                    icon,
                                    file_icon,
                                    label: name,
                                    text_color: row_text_color,
                                    icon_color: if is_dir {
                                        pal.accent_blue
                                    } else {
                                        pal.fg_dimmed
                                    },
                                    is_active,
                                    badge: if is_dir { None } else { row_badge },
                                },
                            )
                        })
                        .inner;

                    if !is_dir {
                        attach_file_context_menu(
                            &row_resp,
                            path,
                            &mut file_to_open,
                            &mut file_to_open_in_new_tab,
                            &mut file_to_stage,
                            in_git_repo,
                        );
                    } else {
                        attach_folder_context_menu(&row_resp, path, &mut dir_to_navigate);
                    }

                    if row_resp.clicked() {
                        if is_dir {
                            dir_to_navigate = Some(path.clone());
                        } else {
                            file_to_open = Some(path.clone());
                        }
                    }
                }
            }
        });

        if let Some(target_dir) = dir_to_toggle {
            self.async_tree.toggle_expand(&target_dir);
        }
        if let Some(target_dir) = dir_to_navigate {
            self.navigate_sidebar_dir(target_dir);
        }
        if let Some(target_path) = file_to_stage
            && let Err(e) = self.core.stage_file_path(&target_path)
        {
            self.core.status_message = Some(e);
        }
        if let Some(target_path) = file_to_open_in_new_tab {
            self.core.new_tab(Some(target_path));
        } else if let Some(target_path) = file_to_open {
            if self.core.buffer.is_modified() {
                self.core.new_tab(Some(target_path));
            } else if let Err(e) = self.core.open_file(target_path) {
                self.core.status_message = Some(format!("ファイル読込エラー: {e}"));
            }
        }
    }

    /// サイドバーの Outline（シンボルツリー）タブを描画します。
    fn render_outline_tab(&mut self, ui: &mut egui::Ui, pal: &crate::theme::GuiPalette) {
        self.core.sync_outline_if_dirty();
        ui.label(
            egui::RichText::new("SYMBOLS / OUTLINE")
                .color(pal.fg_dimmed)
                .size(11.0),
        );
        ui.add_space(4.0);

        if self.core.outline_items.is_empty() {
            ui.label(egui::RichText::new("(No symbols detected)").color(pal.fg_dimmed));
        } else {
            let cursor_line = self.core.cursor.pos.line;
            let active_outline_idx = if self.core.outline_focus {
                Some(self.core.selected_outline_idx)
            } else {
                self.core
                    .outline_items
                    .iter()
                    .rposition(|item| item.line_idx <= cursor_line)
            };
            let outline_sel_id = egui::Id::unique("vivivi_outline_last_sel");
            let outline_cur_sel = self
                .core
                .outline_focus
                .then_some(self.core.selected_outline_idx);
            let outline_prev_sel = ui.ctx().data_mut(|d| {
                let prev = d.get_temp::<Option<usize>>(outline_sel_id).flatten();
                d.insert_temp(outline_sel_id, outline_cur_sel);
                prev
            });
            let should_scroll_outline =
                outline_cur_sel.is_some() && outline_cur_sel != outline_prev_sel;
            let mut jump_line = None;
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for (idx, item) in self.core.outline_items.iter().enumerate() {
                    let depth = item.level.saturating_sub(1);
                    let (icon, icon_color) = match item.kind {
                        vivivi_modes::outline::OutlineKind::Heading(_) => ("#", pal.accent_blue),
                        vivivi_modes::outline::OutlineKind::Function => ("fn", pal.accent_purple),
                        vivivi_modes::outline::OutlineKind::Struct => ("S", pal.accent_yellow),
                        vivivi_modes::outline::OutlineKind::Enum => ("E", pal.accent_yellow),
                        vivivi_modes::outline::OutlineKind::Class => ("C", pal.accent_yellow),
                        vivivi_modes::outline::OutlineKind::Impl => ("I", pal.accent_cyan),
                        vivivi_modes::outline::OutlineKind::Trait => ("T", pal.accent_cyan),
                        vivivi_modes::outline::OutlineKind::Module => ("m", pal.accent_green),
                        vivivi_modes::outline::OutlineKind::Section => ("§", pal.fg_dimmed),
                    };
                    let symbol_label = format!("L{}: {}", item.line_idx + 1, item.title);
                    let row_resp = render_sidebar_tree_row(
                        ui,
                        pal,
                        SidebarTreeRowSpec {
                            depth,
                            expanded: None,
                            reserve_chevron_space: false,
                            icon,
                            file_icon: None,
                            label: &symbol_label,
                            text_color: pal.fg_text,
                            icon_color,
                            is_active: active_outline_idx == Some(idx),
                            badge: None,
                        },
                    );
                    if active_outline_idx == Some(idx) && should_scroll_outline {
                        row_resp.scroll_to_me(None);
                    }
                    if row_resp.clicked() {
                        jump_line = Some(item.line_idx);
                    }
                }
            });
            if let Some(line) = jump_line {
                self.core.outline_focus = false;
                self.core.cursor.pos.line = line;
                self.core.cursor.pos.col = 0;
                self.core.clamp_cursor();
                // 画面中央付近にジャンプ行が配置されるようスクロールを同期
                self.core.scroll.0 = line.saturating_sub(12);
            }
        }
    }

    /// サイドバーの Search（Grep 検索）タブを描画します。
    fn render_search_tab(&mut self, ui: &mut egui::Ui, pal: &crate::theme::GuiPalette) {
        ui.label(
            egui::RichText::new("GREP SEARCH")
                .color(pal.fg_dimmed)
                .size(11.0),
        );
        ui.add_space(4.0);

        let mut trigger_search = false;
        let mut trigger_cancel = false;
        let query_resp = ui.add(
            egui::TextEdit::singleline(&mut self.grep_query)
                .desired_width(f32::INFINITY)
                .hint_text("検索文字列 / 正規表現..."),
        );
        if self.grep_focus_input {
            query_resp.request_focus();
            self.grep_focus_input = false;
        }
        if query_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            trigger_search = true;
        }

        ui.add_space(4.0);
        let dir_hint = format!("対象フォルダ (既定: {})", self.current_dir.display());
        let dir_resp = ui.add(
            egui::TextEdit::singleline(&mut self.grep_dir)
                .desired_width(f32::INFINITY)
                .hint_text(dir_hint),
        );
        if dir_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            trigger_search = true;
        }

        ui.add_space(4.0);
        let ext_resp = ui.add(
            egui::TextEdit::singleline(&mut self.grep_ext_filter)
                .desired_width(f32::INFINITY)
                .hint_text("拡張子フィルタ (例: md,txt)"),
        );
        if ext_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            trigger_search = true;
        }

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.grep_ignore_case, "Aa 大小無視");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.grep_in_progress {
                    if super::ui_icons::ui_icon_button(ui, super::ui_icons::UiIcon::Close, "中止")
                        .clicked()
                    {
                        trigger_cancel = true;
                    }
                    ui.add(egui::Spinner::new().size(14.0));
                } else if super::ui_icons::ui_icon_button(
                    ui,
                    super::ui_icons::UiIcon::Search,
                    "検索",
                )
                .clicked()
                {
                    trigger_search = true;
                }
            });
        });

        if trigger_cancel {
            self.cancel_grep_search();
        } else if trigger_search {
            self.run_grep_search();
        }

        ui.separator();

        if let Some(ref err) = self.grep_error {
            ui.label(egui::RichText::new(err).color(pal.accent_red).size(11.5));
            return;
        }

        if self.grep_in_progress {
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(12.0));
                ui.label(
                    egui::RichText::new("検索中...")
                        .color(pal.accent_blue)
                        .size(11.0),
                );
            });
            return;
        }

        if self.grep_has_searched {
            let count_text = if self.grep_truncated {
                format!("{} 件の一致（上限のため打ち切り）", self.grep_results.len())
            } else {
                format!("{} 件の一致", self.grep_results.len())
            };
            let count_color = if self.grep_truncated {
                pal.accent_yellow
            } else {
                pal.fg_dimmed
            };
            ui.label(
                egui::RichText::new(count_text)
                    .color(count_color)
                    .size(11.0),
            );
            ui.add_space(2.0);
        }

        let mut clicked_match: Option<vivivi_modes::GrepMatch> = None;
        let base_dir = self.grep_active_dir.clone();
        let total_rows = self.grep_results.len();
        let row_height = 42.0;

        egui::ScrollArea::vertical()
            .id_salt("grep_results_scroll")
            .auto_shrink([false, false])
            .show_rows(ui, row_height, total_rows, |ui, row_range| {
                for idx in row_range {
                    let Some(m) = self.grep_results.get(idx) else {
                        continue;
                    };
                    let rel_path = m
                        .file_path
                        .strip_prefix(&base_dir)
                        .unwrap_or(&m.file_path)
                        .to_string_lossy();
                    let header = format!("{}:{}", rel_path, m.lineno);
                    let preview: String = m.line_text.trim().chars().take(120).collect();

                    let resp = ui
                        .push_id(("grep_match", idx), |ui| {
                            ui.allocate_ui_with_layout(
                                Vec2::new(ui.available_width(), row_height),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    let btn = egui::Button::new(
                                        egui::RichText::new(&header)
                                            .color(pal.accent_blue)
                                            .size(11.5),
                                    )
                                    .fill(Color32::TRANSPARENT)
                                    .stroke(egui::Stroke::NONE)
                                    .truncate()
                                    .min_size(Vec2::new(ui.available_width(), 0.0));
                                    let r = ui.add(btn);
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(&preview)
                                                .color(pal.fg_text)
                                                .size(11.0),
                                        )
                                        .truncate(),
                                    );
                                    ui.separator();
                                    r
                                },
                            )
                            .inner
                        })
                        .inner
                        .on_hover_text(format!(
                            "{}:{}\n{}",
                            m.file_path.display(),
                            m.lineno,
                            preview
                        ));

                    if resp.clicked() {
                        clicked_match = Some(m.clone());
                    }
                }
            });

        if let Some(matched) = clicked_match {
            self.open_grep_match(&matched);
        }
    }
}
