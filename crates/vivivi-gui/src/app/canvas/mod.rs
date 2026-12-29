//! 中央エディタ分割ビュー・`ui.painter()` 等幅グリッド描画・IME 座標通知・ミニマップ描画モジュール。

mod csv_grid;
mod cursor;
mod editor_pane;
mod editor_pane_line;
mod editor_pane_pointer;
mod helpers;
mod hex;
mod image_view;
mod minimap;
mod scrollbar;

use eframe::egui;
use egui::{Align2, Color32, CornerRadius, FontId, Frame, Pos2, Rect, Stroke, Vec2};
use vivivi_app::LogicalRect;
use vivivi_vi::ViMode;

use super::ViviviGuiApp;

impl ViviviGuiApp {
    /// 0.5 入力イベント (`Event::Key`, `Event::Text`, `Event::Ime`, D&D) の先行ディスパッチ
    pub fn process_frame_inputs(&mut self, ctx: &egui::Context) {
        self.inputs_processed_this_frame = true;
        let (events, current_modifiers, dropped_files) =
            ctx.input(|i| (i.events.clone(), i.modifiers, i.raw.dropped_files.clone()));
        self.egui_wants_keyboard = ctx.egui_wants_keyboard_input();
        if !self.handle_menu_bar_keyboard_input(&events, current_modifiers) {
            self.process_egui_events_without_wheel(&events, current_modifiers);
        }
        self.sync_ime_mode_transition(ctx);
        self.handle_drag_and_drop_files(&dropped_files);
        self.core.sync_treesitter_if_dirty();
        self.core.sync_csv_widths_if_dirty();
        self.core.sync_crash_dump_snapshot();
    }

    /// Vi モード遷移に応じて OS の IME ON/OFF 状態を自動制御・復元する。
    fn sync_ime_mode_transition(&mut self, ctx: &egui::Context) {
        let current_mode = self.core.mode();
        let is_text_edit = matches!(current_mode, ViMode::Insert | ViMode::Replace);

        if current_mode != self.last_vi_mode {
            let was_text_edit = matches!(self.last_vi_mode, ViMode::Insert | ViMode::Replace);
            if was_text_edit && !is_text_edit {
                // Insert / Replace → Normal 等へ抜ける際: 現在の IME 状態を記憶して強制 OFF
                if let Some(open) = crate::ime_ctrl::get_ime_open_status() {
                    self.saved_ime_open = open;
                }
                let _ = crate::ime_ctrl::set_ime_open_status(false);
                self.ime_preedit.clear();
                self.pending_ime_restore_frames = 0;
            } else if !was_text_edit && is_text_edit {
                // Normal 等 → Insert / Replace へ入る際:
                // このフレームの末尾で `o.ime = Some(...)` により winit が IME を再有効化するため、
                // 次フレーム以降で `ImmGetContext` が取得でき次第 ON へ復元する。
                if self.core.config.appearance.gui.ime_auto_restore && self.saved_ime_open {
                    self.pending_ime_restore_frames = 4;
                    ctx.request_repaint();
                }
            }
            self.last_vi_mode = current_mode;
            return;
        }

        // `winit` の IME 再有効化完了後に保留していた IME ON 復元を実行する
        if self.pending_ime_restore_frames > 0 {
            if is_text_edit && self.core.config.appearance.gui.ime_auto_restore {
                if crate::ime_ctrl::set_ime_open_status(true) {
                    self.pending_ime_restore_frames = 0;
                } else {
                    self.pending_ime_restore_frames -= 1;
                    if self.pending_ime_restore_frames > 0 {
                        ctx.request_repaint();
                    }
                }
            } else {
                self.pending_ime_restore_frames = 0;
            }
        }
    }

    /// OS の IME へカーソル矩形座標を毎フレーム通知します。
    fn update_ime_output(
        &mut self,
        ctx: &egui::Context,
        active_cursor_screen_rect: Option<Rect>,
        line_height: f32,
    ) {
        self.last_cursor_rect = active_cursor_screen_rect;
        let mode = self.core.mode();
        let should_enable_ime = !self.is_any_modal_open()
            && (matches!(mode, ViMode::Insert | ViMode::Replace | ViMode::CommandLine)
                || self.core.is_migemo_search);

        if should_enable_ime {
            let fallback_rect =
                Rect::from_min_size(self.last_active_text_origin, Vec2::new(2.0, line_height));
            let is_cmd_ime = matches!(mode, ViMode::CommandLine) || self.core.is_migemo_search;
            let cursor_rect = if is_cmd_ime {
                self.last_cmdline_cursor_rect
                    .or(active_cursor_screen_rect)
                    .unwrap_or(fallback_rect)
            } else {
                active_cursor_screen_rect.unwrap_or(fallback_rect)
            };
            ctx.output_mut(|o| {
                o.ime = Some(egui::output::IMEOutput {
                    purpose: egui::IMEPurpose::Normal,
                    rect: cursor_rect,
                    cursor_rect,
                    should_interrupt_composition: false,
                });
            });
        } else {
            ctx.output_mut(|o| {
                o.ime = None;
            });
        }
    }

    /// 4. 中央エディタ分割ビュー ＆ ミニマップ領域の描画（`ui.painter()` によるカスタム等幅レンダリング）
    pub fn render_central_panel(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let ctx = &ctx;
        if !self.inputs_processed_this_frame {
            self.process_frame_inputs(ctx);
        }
        self.inputs_processed_this_frame = false;
        let pal = self.palette();
        let (events, hovered_files) =
            ctx.input(|i| (i.events.clone(), i.raw.hovered_files.clone()));

        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(pal.bg_editor))
            .show(ui, |ui| {
                let available_rect = ui.available_rect_before_wrap();

                // プロジェクト可視化グラフ (Visualize / ViVi 4) の描画
                if let Some(ref mut graph) = self.visualize_graph {
                    ctx.output_mut(|o| {
                        o.ime = None;
                    });
                    let file_to_open = graph.ui(ui, available_rect);
                    if let Some(path) = file_to_open {
                        if self.core.buffer.is_modified() {
                            self.core.new_tab(Some(path));
                        } else if let Err(e) = self.core.open_file(path) {
                            self.core.status_message = Some(format!("ファイル読込エラー: {e}"));
                        }
                        self.visualize_graph = None;
                        self.core.show_visualize_graph = false;
                    }
                    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                        self.visualize_graph = None;
                        self.core.show_visualize_graph = false;
                    }
                    return;
                }

                // バイナリモード (Hex Editor) の描画
                if self.core.is_hex_mode {
                    self.last_h_scrollbar_rect = None;
                    ctx.output_mut(|o| {
                        o.ime = None;
                    });
                    self.render_hex_editor(ui, available_rect);
                    return;
                }

                // 画像ファイル（SVG / 限定ラスター画像）のプレビュー描画
                let active_image = self
                    .core
                    .file_path
                    .clone()
                    .and_then(|p| crate::image_viewer::classify_image_path(&p).map(|k| (p, k)));
                let mut available_rect = available_rect;
                if let Some((img_path, img_kind)) = active_image {
                    if !img_kind.is_svg() || !self.image_viewer.is_svg_source_mode(&img_path) {
                        self.last_h_scrollbar_rect = None;
                        ctx.output_mut(|o| {
                            o.ime = None;
                        });
                        self.render_image_viewer(ui, &pal, &img_path, img_kind);
                        return;
                    }
                    self.render_svg_source_banner(ui, &pal, &img_path);
                    available_rect = ui.available_rect_before_wrap();
                }
                let scrollbar_width = super::canvas::scrollbar::VERTICAL_SCROLLBAR_WIDTH;
                let show_h_scrollbar = !self.core.wrap || self.core.is_csv_active;
                let h_scrollbar_height = if show_h_scrollbar {
                    super::canvas::scrollbar::HORIZONTAL_SCROLLBAR_HEIGHT
                } else {
                    0.0
                };
                let minimap_width =
                    if self.minimap_open && !self.core.is_large_file_mode && !self.zen_mode {
                        self.minimap_width
                    } else {
                        0.0
                    };
                let editor_width =
                    (available_rect.width() - minimap_width - scrollbar_width).max(100.0);
                let editor_height = (available_rect.height() - h_scrollbar_height).max(40.0);

                // エディタ描画前に最新のバッファ状態に基づきガター変更マーカー（Diffキャッシュ）を更新
                self.core.update_change_markers();

                let editor_rect =
                    Rect::from_min_size(available_rect.min, Vec2::new(editor_width, editor_height));
                let minimap_rect_opt =
                    if self.minimap_open && !self.core.is_large_file_mode && !self.zen_mode {
                        Some(Rect::from_min_size(
                            Pos2::new(editor_rect.max.x, available_rect.min.y),
                            Vec2::new(minimap_width, editor_height),
                        ))
                    } else {
                        None
                    };
                let scrollbar_x = minimap_rect_opt
                    .map(|r| r.max.x)
                    .unwrap_or(editor_rect.max.x);
                let scrollbar_rect = Rect::from_min_size(
                    Pos2::new(scrollbar_x, available_rect.min.y),
                    Vec2::new(scrollbar_width, editor_height),
                );
                let h_scrollbar_rect_opt = if show_h_scrollbar {
                    Some(Rect::from_min_size(
                        Pos2::new(editor_rect.min.x, editor_rect.max.y),
                        Vec2::new(editor_width, h_scrollbar_height),
                    ))
                } else {
                    None
                };
                let h_corner_rect_opt = if show_h_scrollbar {
                    Some(Rect::from_min_size(
                        Pos2::new(editor_rect.max.x, editor_rect.max.y),
                        Vec2::new(minimap_width + scrollbar_width, h_scrollbar_height),
                    ))
                } else {
                    None
                };
                self.last_editor_rect = Some(editor_rect);
                self.last_minimap_rect = minimap_rect_opt;
                self.last_scrollbar_rect = Some(scrollbar_rect);
                self.last_h_scrollbar_rect = h_scrollbar_rect_opt;

                // 等幅フォントメトリクスの算出（glyph_width と実レイアウト幅の大きい方を採用）
                let font_id = FontId::monospace(self.font_size);
                let char_width = ui
                    .fonts_mut(|f| {
                        let sample_w =
                            f.layout_no_wrap(
                                "MMMMMMMMMM".to_owned(),
                                font_id.clone(),
                                Color32::WHITE,
                            )
                            .size()
                            .x / 10.0;
                        f.glyph_width(&font_id, 'M').max(sample_w)
                    })
                    .max(self.font_size * 0.5);
                let line_height = self.line_height;
                let padding = 6.0;

                // 分割ウィンドウの論理矩形算出および App 側キャッシュの更新（Ctrl-W h/j/k/l 用）
                let clamp_to_u16 = |v: f32| -> u16 {
                    if v.is_finite() {
                        v.clamp(1.0, f32::from(u16::MAX)) as u16
                    } else {
                        1
                    }
                };
                let logical_full_rect = LogicalRect::new(
                    0,
                    0,
                    clamp_to_u16(editor_rect.width()),
                    clamp_to_u16(editor_rect.height()),
                );
                let window_rects = self
                    .core
                    .window_tree
                    .compute_logical_rects(logical_full_rect);
                self.core.window_rects = window_rects.clone();

                // アクティブウィンドウの可視行数・列数に合わせてスクロール位置を自動調整
                let has_ruler = self.core.show_ruler || self.core.is_csv_active;
                let calc_visible_rows = |rect_h: f32| -> usize {
                    let top_inset = if has_ruler { line_height } else { padding };
                    ((rect_h - top_inset - padding).max(0.0) / line_height)
                        .floor()
                        .max(1.0) as usize
                };
                let gutter_cols = if self.core.show_line_numbers {
                    6.5
                } else {
                    2.0
                };
                let gutter_px = gutter_cols * char_width;
                let calc_visible_cols = |rect_w: f32| -> usize {
                    ((rect_w - gutter_px - padding * 2.0) / char_width)
                        .floor()
                        .max(1.0) as usize
                };
                let mut active_visible_rows_for_hscroll = 1usize;
                let mut active_visible_cols_for_hscroll = 1usize;
                if let Some((_, active_lrect)) = window_rects
                    .iter()
                    .find(|(idx, _)| *idx == self.core.active_window)
                {
                    let view_height = calc_visible_rows(active_lrect.height as f32);
                    let view_width = calc_visible_cols(active_lrect.width as f32);
                    active_visible_rows_for_hscroll = view_height;
                    active_visible_cols_for_hscroll = view_width;

                    let current_hscroll_anchor = (
                        self.core.cursor.pos,
                        self.core.buffer.revision(),
                        self.core.active_window,
                    );
                    let keep_manual_hscroll = show_h_scrollbar
                        && self.manual_hscroll_anchor == Some(current_hscroll_anchor);
                    let saved_hscroll = self.core.scroll.1;

                    self.core.adjust_scroll(view_height, view_width);
                    if keep_manual_hscroll {
                        self.core.scroll.1 = saved_hscroll;
                        if let Some(win) = self.core.windows.get_mut(self.core.active_window) {
                            win.scroll.1 = saved_hscroll;
                        }
                    } else {
                        self.manual_hscroll_anchor = None;
                    }

                    // ソフトラップ有効時: 折り返しによる視覚行数増加を考慮し、カーソル行が画面下に見切れないよう補正
                    if self.core.wrap && !self.core.is_csv_active {
                        let cur_line = self.core.cursor.pos.line;
                        let cur_col = self.core.cursor.pos.col;
                        let wrap_cols = Some(view_width.max(1));
                        let mut vis_rows = 0usize;
                        let mut line = self.core.scroll.0;
                        let mut row_spans: Vec<(usize, usize)> = Vec::new();
                        while line <= cur_line && line < self.core.buffer.line_count() {
                            if self.core.vi.fold_manager.is_line_hidden(line + 1) {
                                line += 1;
                                continue;
                            }
                            let span =
                                self.line_visual_rows(line, wrap_cols, Some((cur_line, cur_col)));
                            vis_rows += span;
                            row_spans.push((line, span));
                            line += 1;
                        }
                        if vis_rows > view_height {
                            let mut excess = vis_rows - view_height;
                            for (ln, span) in row_spans {
                                if ln >= cur_line || excess == 0 {
                                    break;
                                }
                                self.core.scroll.0 = ln + 1;
                                excess = excess.saturating_sub(span);
                            }
                            if let Some(win) = self.core.windows.get_mut(self.core.active_window) {
                                win.scroll = self.core.scroll;
                            }
                        }
                    } else if !self.ime_preedit.is_empty() && !self.core.is_csv_active {
                        // nowrap 時: IME Preedit 入力中に画面右端で見切れないよう横スクロールを追従
                        let cur_line_str = self
                            .core
                            .buffer
                            .get_line(self.core.cursor.pos.line)
                            .unwrap_or_default();
                        let tab_w = self.core.tab_width.max(1);
                        let mut vcol = 0usize;
                        for ch in cur_line_str.chars().take(self.core.cursor.pos.col) {
                            vcol += helpers::char_display_width(ch, vcol, tab_w);
                        }
                        for pch in self.ime_preedit.chars() {
                            vcol += helpers::char_display_width(pch, vcol, tab_w);
                        }
                        let right_edge = self.core.scroll.1 + view_width.saturating_sub(1);
                        if vcol > right_edge {
                            self.core.scroll.1 = vcol.saturating_sub(view_width.saturating_sub(1));
                        }
                    }

                    self.core
                        .update_csv_widths_for_visible_range(self.core.scroll.0, view_height);
                }

                // マウスホイール処理（ポインタがエディタ領域またはミニマップ・スクロールバー領域上にある場合のみ有効化）
                if !self.is_any_modal_open()
                    && self.core.lsp_hover_text.is_none()
                    && !self.core.lsp_show_diagnostics_panel
                    && (ui.rect_contains_pointer(editor_rect)
                        || minimap_rect_opt.is_some_and(|mr| ui.rect_contains_pointer(mr))
                        || ui.rect_contains_pointer(scrollbar_rect)
                        || h_scrollbar_rect_opt.is_some_and(|hr| ui.rect_contains_pointer(hr)))
                {
                    let pointer_pos =
                        ui.input(|i| i.pointer.hover_pos().or(i.pointer.latest_pos()));
                    let pointer_on_h_scrollbar =
                        h_scrollbar_rect_opt.is_some_and(|hr| ui.rect_contains_pointer(hr));
                    let (target_win_idx, target_view_height, target_view_width) = pointer_pos
                        .and_then(|pos| {
                            window_rects.iter().find_map(|(idx, lrect)| {
                                let wrect = Rect::from_min_size(
                                    Pos2::new(
                                        editor_rect.min.x + lrect.x as f32,
                                        editor_rect.min.y + lrect.y as f32,
                                    ),
                                    Vec2::new(lrect.width as f32, lrect.height as f32),
                                );
                                if wrect.contains(pos) {
                                    Some((
                                        *idx,
                                        calc_visible_rows(lrect.height as f32),
                                        calc_visible_cols(lrect.width as f32),
                                    ))
                                } else {
                                    None
                                }
                            })
                        })
                        .unwrap_or_else(|| {
                            let (active_w, active_h) = window_rects
                                .iter()
                                .find(|(idx, _)| *idx == self.core.active_window)
                                .map(|(_, r)| (r.width as f32, r.height as f32))
                                .unwrap_or((editor_rect.width(), editor_rect.height()));
                            (
                                self.core.active_window,
                                calc_visible_rows(active_h),
                                calc_visible_cols(active_w),
                            )
                        });

                    for event in &events {
                        if let egui::Event::MouseWheel {
                            delta, modifiers, ..
                        } = event
                        {
                            let h_delta = if delta.x.abs() > 0.1 {
                                Some(delta.x)
                            } else if (modifiers.shift || pointer_on_h_scrollbar)
                                && delta.y.abs() > 0.1
                            {
                                Some(delta.y)
                            } else {
                                None
                            };
                            if show_h_scrollbar && let Some(dx) = h_delta {
                                let max_cols =
                                    self.estimate_max_visual_cols(active_visible_rows_for_hscroll);
                                let max_hscroll =
                                    max_cols.saturating_sub(active_visible_cols_for_hscroll);
                                let cols = (dx.abs().ceil() as usize * 3).clamp(1, 16);
                                if dx < 0.0 {
                                    self.core.scroll.1 =
                                        self.core.scroll.1.saturating_add(cols).min(max_hscroll);
                                } else {
                                    self.core.scroll.1 = self.core.scroll.1.saturating_sub(cols);
                                }
                                if let Some(win) =
                                    self.core.windows.get_mut(self.core.active_window)
                                {
                                    win.scroll.1 = self.core.scroll.1;
                                }
                                self.manual_hscroll_anchor = Some((
                                    self.core.cursor.pos,
                                    self.core.buffer.revision(),
                                    self.core.active_window,
                                ));
                            } else {
                                self.apply_editor_mouse_wheel(
                                    delta.y,
                                    target_win_idx,
                                    target_view_height,
                                    target_view_width,
                                );
                            }
                        }
                    }
                }

                // エディタ領域のインタラクション判定（ダブル/トリプルクリック、右クリックコンテキストメニュー）
                let editor_response = if !self.is_any_modal_open() {
                    Some(ui.interact(
                        editor_rect,
                        ui.scope_id().with("editor_canvas_interact"),
                        egui::Sense::click_and_drag(),
                    ))
                } else {
                    None
                };

                let context_menu_open = editor_response
                    .as_ref()
                    .is_some_and(|r| r.context_menu_opened());

                // エディタ中央ペイン領域のマウスホバー連動「Iビーム（テキスト入力）」カーソル変更
                // ※ ドロップダウンメニューやコンテキストメニュー等の前面レイヤーが重なっている時は
                //    `hovered()` が false となり、メニュー操作中のカーソルは矢印（Default）に統一される。
                if !self.is_any_modal_open()
                    && !context_menu_open
                    && !self.menu_bar.dropdown_open
                    && !egui::Popup::is_any_open(ctx)
                    && editor_response.as_ref().is_some_and(|r| r.hovered())
                {
                    ctx.set_cursor_icon(egui::CursorIcon::Text);
                }

                // マウスクリック・ドラッグ選択によるウィンドウフォーカス＆カーソル/範囲選択判定（モーダル・右クリックメニュー表示中は無効化）
                let pointer_input = if self.is_any_modal_open() || context_menu_open {
                    self.mouse_drag_window = None;
                    super::canvas::editor_pane::EditorPointerInput::default()
                } else {
                    let (double_clicked, triple_clicked) = editor_response
                        .as_ref()
                        .map(|r| {
                            (
                                r.double_clicked_by(egui::PointerButton::Primary),
                                r.triple_clicked_by(egui::PointerButton::Primary),
                            )
                        })
                        .unwrap_or((false, false));
                    let input = ui.input(|i| {
                        let primary_down = i.pointer.primary_down();
                        let pressed_pos = if i.pointer.primary_pressed() {
                            i.pointer.interact_pos()
                        } else {
                            None
                        };
                        let drag_pos = if primary_down || double_clicked || triple_clicked {
                            i.pointer.interact_pos().or_else(|| i.pointer.latest_pos())
                        } else {
                            None
                        };
                        super::canvas::editor_pane::EditorPointerInput {
                            pressed_pos,
                            drag_pos,
                            shift_held: i.modifiers.shift,
                            primary_down,
                            double_clicked,
                            triple_clicked,
                        }
                    });
                    if !input.primary_down {
                        self.mouse_drag_window = None;
                    }
                    input
                };

                let mut active_cursor_screen_rect: Option<Rect> = None;

                // 対応括弧ペアの計算
                let total_lines = self.core.buffer.line_count();
                let active_cur_offset = self.core.buffer.cursor_to_position(self.core.cursor_pos());
                let paren_positions = if self.core.config.editing.match_paren {
                    vivivi_core::get_cursor_matching_paren(&self.core.buffer, active_cur_offset)
                        .map(|(p1, p2)| {
                            (
                                self.core.buffer.position_to_cursor(p1),
                                self.core.buffer.position_to_cursor(p2),
                            )
                        })
                } else {
                    None
                };

                // 各分割ウィンドウを Painter で描画
                let window_count = window_rects.len();
                let pane_params = super::canvas::editor_pane::PaneRenderParams {
                    window_count,
                    pointer_input,
                    font_id: &font_id,
                    char_width,
                    line_height,
                    padding,
                    total_lines,
                    paren_positions,
                    pal: &pal,
                };
                for (win_idx, lrect) in &window_rects {
                    let win_min = Pos2::new(
                        editor_rect.min.x + lrect.x as f32,
                        editor_rect.min.y + lrect.y as f32,
                    );
                    let win_rect = Rect::from_min_size(
                        win_min,
                        Vec2::new(lrect.width as f32, lrect.height as f32),
                    );
                    if let Some(rect) =
                        self.render_window_pane(ui, *win_idx, win_rect, &pane_params)
                    {
                        active_cursor_screen_rect = Some(rect);
                    }
                }

                // 4.3.5 エディタ右クリックコンテキストメニュー
                if let Some(resp) = editor_response {
                    let is_ja = self.is_ja();
                    let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
                    resp.context_menu(|ui| {
                        let has_selection = self.core.mode().is_visual();
                        if ui
                            .add_enabled_ui(has_selection, |ui| {
                                super::panels::ui_icons::ui_icon_button(
                                    ui,
                                    super::panels::ui_icons::UiIcon::Copy,
                                    tr("コピー (Ctrl+C)", "Copy (Ctrl+C)"),
                                )
                            })
                            .inner
                            .clicked()
                        {
                            self.copy_selection_to_clipboard();
                            ui.close();
                        }
                        if ui
                            .add_enabled_ui(has_selection, |ui| {
                                super::panels::ui_icons::ui_icon_button(
                                    ui,
                                    super::panels::ui_icons::UiIcon::Scissors,
                                    tr("切り取り (Ctrl+X)", "Cut (Ctrl+X)"),
                                )
                            })
                            .inner
                            .clicked()
                        {
                            self.cut_selection_to_clipboard();
                            ui.close();
                        }
                        if super::panels::ui_icons::ui_icon_button(
                            ui,
                            super::panels::ui_icons::UiIcon::Clipboard,
                            tr("貼り付け (Ctrl+V)", "Paste (Ctrl+V)"),
                        )
                        .clicked()
                        {
                            if !self.core.guard_read_only()
                                && let Some(clip_text) = self.core.get_clipboard_text()
                            {
                                if self.core.mode().is_visual() {
                                    self.core.delete_selected_text();
                                }
                                self.core.insert_text_at_cursor(&clip_text);
                                let count = clip_text.chars().count();
                                self.core.status_message = Some(if is_ja {
                                    format!("{count} 文字を貼り付けました")
                                } else {
                                    format!("Pasted {count} chars")
                                });
                            }
                            ui.close();
                        }
                        ui.separator();
                        if super::panels::ui_icons::ui_icon_button(
                            ui,
                            super::panels::ui_icons::UiIcon::SelectAll,
                            tr("すべて選択 (Ctrl+A)", "Select All (Ctrl+A)"),
                        )
                        .clicked()
                        {
                            self.select_all_buffer();
                            ui.close();
                        }
                    });
                }

                // 4.4 削除文字落下パーティクルの物理更新 ＆ オーバーレイ描画
                if self.particles.is_active() {
                    let dt = ctx.input(|i| i.stable_dt);
                    self.particles.update(dt);
                    let overlay_painter = ui.painter().with_clip_rect(editor_rect);
                    self.particles.render(&overlay_painter, &font_id);
                    ctx.request_repaint();
                }

                // 4.5 OS の IME へカーソル矩形座標を毎フレーム通知
                self.update_ime_output(ctx, active_cursor_screen_rect, line_height);

                // --- 右端ミニマップ領域 ---
                if let Some(minimap_rect) = minimap_rect_opt {
                    let prev_scroll = self.core.scroll;
                    let prev_cursor_pos = self.core.cursor.pos;
                    self.render_minimap(
                        ui,
                        &super::canvas::minimap::MinimapRenderArgs {
                            minimap_rect,
                            editor_height: editor_rect.height(),
                            window_rects: &window_rects,
                            padding,
                            line_height,
                            minimap_width,
                            pal: &pal,
                        },
                    );
                    if self.core.scroll != prev_scroll || self.core.cursor.pos != prev_cursor_pos {
                        ctx.request_repaint();
                    }
                }

                // --- 右端縦スクロールバー（Git 差分 Overview Ruler 兼務） ---
                {
                    let prev_scroll = self.core.scroll;
                    let prev_cursor_pos = self.core.cursor.pos;
                    self.render_vertical_scrollbar(
                        ui,
                        &super::canvas::scrollbar::ScrollbarRenderArgs {
                            scrollbar_rect,
                            editor_height: editor_rect.height(),
                            window_rects: &window_rects,
                            padding,
                            line_height,
                            pal: &pal,
                        },
                    );
                    if self.core.scroll != prev_scroll || self.core.cursor.pos != prev_cursor_pos {
                        ctx.request_repaint();
                    }
                }

                // --- 下端横スクロールバー（`:se nowrap` / CSV モード時のみ） ---
                if let Some(h_scrollbar_rect) = h_scrollbar_rect_opt {
                    let prev_scroll = self.core.scroll;
                    self.render_horizontal_scrollbar(
                        ui,
                        &super::canvas::scrollbar::HorizontalScrollbarRenderArgs {
                            scrollbar_rect: h_scrollbar_rect,
                            corner_rect: h_corner_rect_opt,
                            active_visible_rows: active_visible_rows_for_hscroll,
                            active_visible_cols: active_visible_cols_for_hscroll,
                            pal: &pal,
                        },
                    );
                    if self.core.scroll != prev_scroll {
                        ctx.request_repaint();
                    }
                }

                // 4.6 ファイルホバー中のオーバーレイガイダンス
                if !hovered_files.is_empty() {
                    let overlay_painter = ui.painter_at(available_rect);
                    let ov_c = pal.bg_editor;
                    overlay_painter.rect_filled(
                        available_rect,
                        CornerRadius::ZERO,
                        Color32::from_rgba_unmultiplied(ov_c.r(), ov_c.g(), ov_c.b(), 200),
                    );
                    overlay_painter.rect_stroke(
                        available_rect.shrink(8.0),
                        CornerRadius::same(8),
                        Stroke::new(2.0_f32, pal.accent_blue),
                        egui::StrokeKind::Inside,
                    );
                    overlay_painter.text(
                        available_rect.center(),
                        Align2::CENTER_CENTER,
                        self.tr(
                            "ここにファイルをドロップして開く",
                            "Drop files here to open",
                        ),
                        FontId::proportional(20.0),
                        pal.fg_text,
                    );
                }
            });
    }

    /// 指定論理行が現在の折り返し幅・折り畳み状態で占める視覚行数（最低 1 行）を算出します。
    pub(crate) fn line_visual_rows(
        &self,
        line: usize,
        wrap_cols: Option<usize>,
        preedit_target: Option<(usize, usize)>,
    ) -> usize {
        let tab_w = self.core.tab_width.max(1);
        let raw_line = self.core.buffer.get_line(line).unwrap_or_default();
        if let Some(ph) = self
            .core
            .vi
            .fold_manager
            .get_fold_placeholder(line + 1, &raw_line)
        {
            let ph_chars: Vec<char> = ph.chars().collect();
            helpers::count_line_visual_rows(&ph_chars, tab_w, wrap_cols)
        } else {
            let line_chars: Vec<char> = raw_line.chars().collect();
            if let Some((cur_line, cur_col)) = preedit_target
                && line == cur_line
                && !self.ime_preedit.is_empty()
            {
                helpers::count_line_visual_rows_with_preedit(
                    &line_chars,
                    tab_w,
                    wrap_cols,
                    cur_col,
                    &self.ime_preedit,
                )
            } else {
                helpers::count_line_visual_rows(&line_chars, tab_w, wrap_cols)
            }
        }
    }

    /// `top_line` を画面最上行として描画したとき、可視領域 `view_height` 内に収まる最後の論理行インデックスを返します。
    ///
    /// ソフトラップ有効時は折り返し後の視覚行数と折り畳みを考慮し、次フレームの自動追従補正で
    /// スクロール位置が押し戻されない最大カーソル行を算出します。
    pub(crate) fn max_visible_line_from_scroll(
        &self,
        top_line: usize,
        view_height: usize,
        view_width: usize,
        preedit_target: Option<(usize, usize)>,
    ) -> usize {
        let total_lines = self.core.buffer.line_count();
        if total_lines == 0 {
            return 0;
        }
        let max_idx = total_lines.saturating_sub(1);
        let top = top_line.min(max_idx);
        let vh = view_height.max(1);

        if !self.core.wrap || self.core.is_csv_active {
            return top.saturating_add(vh.saturating_sub(1)).min(max_idx);
        }

        let wrap_cols = Some(view_width.max(1));
        let mut vis_rows = 0usize;
        let mut line = top;
        let mut last_fit_line = top;
        while line < total_lines {
            if self.core.vi.fold_manager.is_line_hidden(line + 1) {
                line += 1;
                continue;
            }
            let span = self.line_visual_rows(line, wrap_cols, preedit_target);
            if vis_rows > 0 && vis_rows + span > vh {
                break;
            }
            vis_rows += span;
            last_fit_line = line;
            if vis_rows >= vh {
                break;
            }
            line += 1;
        }
        last_fit_line
    }
}
