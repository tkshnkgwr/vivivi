//! 左サイドバー（ファイルツリー / アウトライン）描画モジュール。

use eframe::egui;
use egui::{Color32, Frame, Margin, Sense, Vec2};
use std::path::PathBuf;

use super::super::{SidebarTab, ViviviGuiApp};

/// サイドバーの 1 行（ファイルツリー／アウトライン共通）描画用パラメータ。
pub(super) struct SidebarTreeRowSpec<'a> {
    /// ツリー階層の深さ
    pub(super) depth: usize,
    /// フォルダの展開状態（フォルダ以外は `None`）
    pub(super) expanded: Option<bool>,
    /// 非フォルダ行でも開閉シェブロン分の余白を確保するか
    pub(super) reserve_chevron_space: bool,
    /// 絵文字・記号アイコン文字列
    pub(super) icon: &'a str,
    /// 単色線画アイコン種別（`file_icon` が `None` のときに優先描画）
    pub(super) ui_icon: Option<super::ui_icons::UiIcon>,
    /// ベクターファイルアイコン種別とテーマ
    pub(super) file_icon: Option<(
        super::icon_renderer::FileIconKind,
        vivivi_app::config::IconTheme,
    )>,
    /// 表示ラベル文字列
    pub(super) label: &'a str,
    /// ラベル文字色
    pub(super) text_color: Color32,
    /// アイコン文字色
    pub(super) icon_color: Color32,
    /// アクティブ行として強調表示するか
    pub(super) is_active: bool,
    /// 右端バッジ（文字列・色）
    pub(super) badge: Option<(&'a str, Color32)>,
}

/// Zed 風のサイドバー 1 行（全幅ホバーハイライト・アクティブ上下枠線・縦インデントガイド・指カーソル・全幅クリック）を描画します。
pub(super) fn render_sidebar_tree_row(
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

    // アイコン描画（ベクターテーマまたは単色線画アイコンまたは絵文字／記号テキスト）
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
    } else if let Some(ui_icon) = spec.ui_icon {
        let icon_rect =
            egui::Rect::from_center_size(egui::Pos2::new(x + 7.5, cy), Vec2::new(13.0, 13.0));
        super::ui_icons::paint_ui_icon(&painter, icon_rect, ui_icon, spec.icon_color);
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

    // 右端バッジ (Git ステータス / フォルダ配下ファイル数) を先に計測してラベル描画領域を確保
    let badge_galley = spec
        .badge
        .filter(|(text, _)| !text.is_empty())
        .map(|(text, color)| {
            (
                painter.layout_no_wrap(text.to_string(), egui::FontId::proportional(11.0), color),
                color,
            )
        });
    let badge_w = badge_galley
        .as_ref()
        .map(|(g, _)| g.size().x)
        .unwrap_or(0.0);

    // ラベル描画（右端バッジとの重なりを防ぐためクリップ領域を制限）
    let label_right = if badge_w > 0.0 {
        (rect.right() - badge_w - 12.0).max(x)
    } else {
        (rect.right() - 4.0).max(x)
    };
    let label_clip = egui::Rect::from_min_max(
        egui::Pos2::new(x, rect.top()),
        egui::Pos2::new(label_right, rect.bottom()),
    );
    let label_painter = ui.painter_at(label_clip);
    let label_galley = label_painter.layout_no_wrap(
        spec.label.to_string(),
        egui::FontId::proportional(13.0),
        spec.text_color,
    );
    let label_pos = egui::Pos2::new(x, cy - label_galley.size().y * 0.5);
    label_painter.galley(label_pos, label_galley, spec.text_color);

    // 右端バッジ描画 (M / U / A / R / ! またはフォルダ配下ファイル数)
    if let Some((badge_galley, badge_color)) = badge_galley {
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
    is_ja: bool,
    file_to_open: &mut Option<PathBuf>,
    file_to_open_in_new_tab: &mut Option<PathBuf>,
    file_to_stage: &mut Option<PathBuf>,
    can_stage: bool,
) {
    let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
    row_resp.context_menu(|ui| {
        if super::ui_icons::ui_icon_button(
            ui,
            super::ui_icons::UiIcon::ExternalLink,
            tr("新しいタブで開く", "Open in New Tab"),
        )
        .clicked()
        {
            *file_to_open_in_new_tab = Some(path.to_path_buf());
            ui.close();
        }
        if super::ui_icons::ui_icon_button(
            ui,
            super::ui_icons::UiIcon::FileText,
            tr("開く", "Open"),
        )
        .clicked()
        {
            *file_to_open = Some(path.to_path_buf());
            ui.close();
        }
        if can_stage {
            ui.separator();
            if super::ui_icons::ui_icon_button(
                ui,
                super::ui_icons::UiIcon::Plus,
                tr("Git ステージング (git add)", "Stage File (git add)"),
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
    is_ja: bool,
    dir_to_navigate: &mut Option<PathBuf>,
) {
    let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
    row_resp.context_menu(|ui| {
        if super::ui_icons::ui_icon_button(
            ui,
            super::ui_icons::UiIcon::Folder,
            tr("フォルダを開く（ルートに設定）", "Open Folder as Root"),
        )
        .clicked()
        {
            *dir_to_navigate = Some(path.to_path_buf());
            ui.close();
        }
    });
}

/// Files タブ内のクリック・コンテキストメニュー操作を集約する一時構造体。
#[derive(Default)]
struct FilesTabActions {
    dir_to_navigate: Option<PathBuf>,
    dir_to_toggle: Option<PathBuf>,
    file_to_open: Option<PathBuf>,
    file_to_open_in_new_tab: Option<PathBuf>,
    file_to_stage: Option<PathBuf>,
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
                        self.tr("ファイル", "Files"),
                    )
                    .clicked()
                    {
                        self.sidebar_tab = SidebarTab::Files;
                    }
                    let search_tab_label = self.tr("検索", "Search");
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
                        self.tr("アウトライン", "Outline"),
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

    /// Files タブ上部の見出し・一括折りたたみボタン・手動更新ボタンを描画します。
    fn render_files_tab_header(&mut self, ui: &mut egui::Ui, pal: &crate::theme::GuiPalette) {
        let mut manual_refresh_clicked = false;
        let mut collapse_all_clicked = false;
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
                        .on_hover_text(self.tr(
                            "ファイル一覧を更新 (裏での追加・削除を反映)",
                            "Refresh file list",
                        ));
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

                let (collapse_rect, collapse_resp) =
                    ui.allocate_exact_size(egui::Vec2::splat(18.0), egui::Sense::click());
                let collapse_btn = collapse_resp
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(self.tr("全て折りたたむ", "Collapse all"));
                if ui.is_rect_visible(collapse_rect) {
                    let color = if collapse_btn.hovered() {
                        pal.fg_text
                    } else {
                        pal.fg_dimmed
                    };
                    super::ui_icons::paint_ui_icon(
                        ui.painter(),
                        collapse_rect,
                        super::ui_icons::UiIcon::CollapseAll,
                        color,
                    );
                }
                if collapse_btn.clicked() {
                    collapse_all_clicked = true;
                }
            });
        });
        if collapse_all_clicked {
            self.async_tree.collapse_all();
        }
        if manual_refresh_clicked {
            self.refresh_sidebar_files();
        }
    }

    /// 非同期ツリー走査のステータス（読込中・タイムアウト・エラー）を描画します。
    fn render_files_scan_status(&mut self, ui: &mut egui::Ui, pal: &crate::theme::GuiPalette) {
        let is_ja = self.is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        match &self.async_tree.status {
            crate::app::async_tree::ScanStatus::Scanning { .. }
                if !self.async_tree.is_silent_refreshing() =>
            {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(
                        egui::RichText::new(tr("読み込み中...", "Loading..."))
                            .color(pal.accent_blue)
                            .size(11.0),
                    );
                });
                ui.add_space(2.0);
            }
            crate::app::async_tree::ScanStatus::Scanning { .. } => {}
            crate::app::async_tree::ScanStatus::Timeout => {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    super::ui_icons::ui_icon(
                        ui,
                        super::ui_icons::UiIcon::AlertTriangle,
                        12.0,
                        pal.accent_yellow,
                    );
                    ui.label(
                        egui::RichText::new(tr("読込タイムアウト (2.0s)", "Scan timed out (2.0s)"))
                            .color(pal.accent_yellow)
                            .size(11.0),
                    );
                });
                ui.label(
                    egui::RichText::new(tr(
                        "クラウド/SMB共有が遅延しています",
                        "Cloud or SMB share is responding slowly",
                    ))
                    .color(pal.fg_dimmed)
                    .size(10.0),
                );
                if super::ui_icons::ui_icon_button(
                    ui,
                    super::ui_icons::UiIcon::Sync,
                    tr("再試行", "Retry"),
                )
                .clicked()
                {
                    self.async_tree.request_scan(self.current_dir.clone());
                }
                ui.add_space(4.0);
            }
            crate::app::async_tree::ScanStatus::Error(err) => {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    super::ui_icons::ui_icon(
                        ui,
                        super::ui_icons::UiIcon::AlertTriangle,
                        12.0,
                        pal.accent_red,
                    );
                    ui.label(egui::RichText::new(err).color(pal.accent_red).size(11.0));
                });
                if super::ui_icons::ui_icon_button(
                    ui,
                    super::ui_icons::UiIcon::Sync,
                    tr("再試行", "Retry"),
                )
                .clicked()
                {
                    self.async_tree.request_scan(self.current_dir.clone());
                }
                ui.add_space(4.0);
            }
            _ => {}
        }
    }

    /// 非同期走査済みの可視ファイルツリー行一覧を描画します。
    fn render_async_tree_rows(
        &self,
        ui: &mut egui::Ui,
        pal: &crate::theme::GuiPalette,
        visible_rows: Vec<crate::app::async_tree::VisibleTreeRow>,
        in_git_repo: bool,
        actions: &mut FilesTabActions,
    ) {
        let is_ja = self.is_ja();
        let icon_theme = self.core.config.appearance.gui.icon_theme;
        let show_file_count = self.core.config.appearance.gui.show_tree_file_count;
        for row in visible_rows {
            let (icon, ui_icon, file_icon) = if row.is_dir {
                (
                    if row.is_expanded { "📂" } else { "📁" },
                    None,
                    Some((
                        super::icon_renderer::classify_file_icon(
                            &row.path,
                            row.is_dir,
                            row.is_expanded,
                        ),
                        icon_theme,
                    )),
                )
            } else if row.is_cloud_placeholder {
                ("", Some(super::ui_icons::UiIcon::Cloud), None)
            } else if row.is_symlink {
                ("", Some(super::ui_icons::UiIcon::Link), None)
            } else {
                (
                    super::file_icon_for_path(&row.path),
                    None,
                    Some((
                        super::icon_renderer::classify_file_icon(
                            &row.path,
                            row.is_dir,
                            row.is_expanded,
                        ),
                        icon_theme,
                    )),
                )
            };
            let label = if row.is_loading {
                if is_ja {
                    format!("{} (読込中...)", row.name)
                } else {
                    format!("{} (loading...)", row.name)
                }
            } else {
                row.name
            };
            let is_active = !row.is_dir && self.core.file_path.as_ref() == Some(&row.path);
            let git_st = self.core.git_status_for_path(&row.path);
            let (row_text_color, row_badge) = git_row_style(pal, git_st);
            let dir_count_label = (row.is_dir && show_file_count)
                .then_some(row.file_count)
                .flatten()
                .map(|fc| fc.format_label());
            let badge = if row.is_dir {
                dir_count_label.as_deref().map(|text| (text, pal.fg_dimmed))
            } else {
                row_badge
            };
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
                            ui_icon,
                            file_icon,
                            label: &label,
                            text_color: row_text_color,
                            icon_color: if row.is_dir {
                                pal.accent_blue
                            } else {
                                pal.fg_dimmed
                            },
                            is_active,
                            badge,
                        },
                    )
                })
                .inner;

            if !row.is_dir {
                attach_file_context_menu(
                    &row_resp,
                    &row.path,
                    is_ja,
                    &mut actions.file_to_open,
                    &mut actions.file_to_open_in_new_tab,
                    &mut actions.file_to_stage,
                    in_git_repo,
                );
            } else {
                attach_folder_context_menu(
                    &row_resp,
                    &row.path,
                    is_ja,
                    &mut actions.dir_to_navigate,
                );
            }

            if row_resp.clicked() {
                if row.is_dir {
                    actions.dir_to_toggle = Some(row.path);
                } else {
                    actions.file_to_open = Some(row.path);
                }
            }
        }
    }

    /// フォールバック用の同期キャッシュファイル一覧を描画します。
    fn render_cached_file_rows(
        &self,
        ui: &mut egui::Ui,
        pal: &crate::theme::GuiPalette,
        in_git_repo: bool,
        actions: &mut FilesTabActions,
    ) {
        let is_ja = self.is_ja();
        let icon_theme = self.core.config.appearance.gui.icon_theme;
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
                            ui_icon: None,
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
                    is_ja,
                    &mut actions.file_to_open,
                    &mut actions.file_to_open_in_new_tab,
                    &mut actions.file_to_stage,
                    in_git_repo,
                );
            } else {
                attach_folder_context_menu(&row_resp, path, is_ja, &mut actions.dir_to_navigate);
            }

            if row_resp.clicked() {
                if is_dir {
                    actions.dir_to_navigate = Some(path.clone());
                } else {
                    actions.file_to_open = Some(path.clone());
                }
            }
        }
    }

    /// サイドバーの Files（ファイルツリー）タブを描画します。
    fn render_files_tab(&mut self, ui: &mut egui::Ui, pal: &crate::theme::GuiPalette) {
        self.render_files_tab_header(ui, pal);
        ui.add_space(4.0);

        let current_dir_name = self
            .current_dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("workspace");

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            super::ui_icons::ui_icon(ui, super::ui_icons::UiIcon::Folder, 14.0, pal.accent_blue);
            ui.label(
                egui::RichText::new(current_dir_name)
                    .strong()
                    .color(pal.fg_text),
            );
        });

        let mut actions = FilesTabActions::default();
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
                        icon: "",
                        ui_icon: Some(super::ui_icons::UiIcon::ArrowUp),
                        file_icon: None,
                        label: "..",
                        text_color: pal.accent_blue,
                        icon_color: pal.accent_blue,
                        is_active: false,
                        badge: None,
                    },
                );
                if up_resp.clicked() {
                    actions.dir_to_navigate = Some(parent_path);
                }
            }

            // 非同期走査ステータスに応じた耐障害表示（サイレント更新中は既存リストをチラつきなく維持）
            self.render_files_scan_status(ui, pal);

            if self.core.config.appearance.gui.show_tree_file_count {
                self.async_tree.request_missing_file_counts();
            }

            let visible_rows = self.async_tree.visible_rows();
            if !visible_rows.is_empty() {
                self.render_async_tree_rows(ui, pal, visible_rows, in_git_repo, &mut actions);
            } else {
                self.render_cached_file_rows(ui, pal, in_git_repo, &mut actions);
            }
        });

        if let Some(target_dir) = actions.dir_to_toggle {
            self.async_tree.toggle_expand(&target_dir);
        }
        if let Some(target_dir) = actions.dir_to_navigate {
            self.navigate_sidebar_dir(target_dir);
        }
        if let Some(target_path) = actions.file_to_stage
            && let Err(e) = self.core.stage_file_path(&target_path)
        {
            self.core.status_message = Some(e);
        }
        if let Some(target_path) = actions.file_to_open_in_new_tab {
            self.core.new_tab(Some(target_path));
        } else if let Some(target_path) = actions.file_to_open {
            if self.core.buffer.is_modified() {
                self.core.new_tab(Some(target_path));
            } else if let Err(e) = self.core.open_file(target_path) {
                self.core.status_message = Some(if self.is_ja() {
                    format!("ファイル読込エラー: {e}")
                } else {
                    format!("Failed to open file: {e}")
                });
            }
        }
    }
}
