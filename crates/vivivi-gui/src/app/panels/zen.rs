//! QuMaEditor 風 Zen モード（集中執筆モード）およびポモドーロタイマー描画・状態モジュール。

use std::time::Instant;

use eframe::egui;
use egui::{Color32, CornerRadius, Frame, Margin, Stroke};

use super::super::ViviviGuiApp;
use crate::theme::GuiPalette;

/// ポモドーロタイマーの現在フェーズ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PomodoroPhase {
    /// 集中作業フェーズ（既定 25 分）
    Work,
    /// 休憩フェーズ（既定 5 分）
    Break,
}

impl PomodoroPhase {
    /// フェーズの短い日本語表示名を返します（後方互換）。
    pub fn label_ja(self) -> &'static str {
        match self {
            Self::Work => "作業",
            Self::Break => "休憩",
        }
    }

    /// 言語フラグに応じたフェーズ表示名を返します。
    pub fn label(self, is_ja: bool) -> &'static str {
        match (is_ja, self) {
            (true, Self::Work) => "作業",
            (true, Self::Break) => "休憩",
            (false, Self::Work) => "Work",
            (false, Self::Break) => "Break",
        }
    }
}

/// ポモドーロタイマーの実行状態。
#[derive(Debug, Clone)]
pub struct PomodoroTimerState {
    /// 計測中かどうか
    pub running: bool,
    /// 現在のフェーズ（作業 / 休憩）
    pub phase: PomodoroPhase,
    /// 作業時間（分）
    pub work_minutes: u32,
    /// 休憩時間（分）
    pub break_minutes: u32,
    /// 残り秒数
    pub remaining_secs: f32,
    /// 完了した作業サイクル数
    pub completed_cycles: u32,
    /// 前回ティック時刻
    pub last_tick: Option<Instant>,
}

impl Default for PomodoroTimerState {
    fn default() -> Self {
        let work_minutes = 25;
        Self {
            running: false,
            phase: PomodoroPhase::Work,
            work_minutes,
            break_minutes: 5,
            remaining_secs: (work_minutes.saturating_mul(60)) as f32,
            completed_cycles: 0,
            last_tick: None,
        }
    }
}

impl PomodoroTimerState {
    /// 計測開始 / 一時停止を切り替えます。
    pub fn toggle(&mut self) {
        self.running = !self.running;
        self.last_tick = if self.running {
            Some(Instant::now())
        } else {
            None
        };
    }

    /// 現在のフェーズを初期秒数にリセットして停止します。
    pub fn reset(&mut self) {
        self.running = false;
        self.last_tick = None;
        self.phase = PomodoroPhase::Work;
        self.remaining_secs = (self.work_minutes.saturating_mul(60)) as f32;
    }

    /// 経過時間分だけ残り時間を進め、フェーズ完了時は次のフェーズへ切り替えて完了したフェーズを返します。
    pub fn advance(&mut self, delta_secs: f32) -> Option<PomodoroPhase> {
        if !self.running || !delta_secs.is_finite() || delta_secs <= 0.0 {
            return None;
        }
        self.remaining_secs -= delta_secs;
        if self.remaining_secs <= 0.0 {
            let finished = self.phase;
            match finished {
                PomodoroPhase::Work => {
                    self.completed_cycles = self.completed_cycles.saturating_add(1);
                    self.phase = PomodoroPhase::Break;
                    self.remaining_secs = (self.break_minutes.saturating_mul(60)) as f32;
                }
                PomodoroPhase::Break => {
                    self.phase = PomodoroPhase::Work;
                    self.remaining_secs = (self.work_minutes.saturating_mul(60)) as f32;
                }
            }
            Some(finished)
        } else {
            None
        }
    }

    /// 現在時刻との差分からタイマーを更新します。
    pub fn tick(&mut self) -> Option<PomodoroPhase> {
        if !self.running {
            self.last_tick = None;
            return None;
        }
        let now = Instant::now();
        let dt = self
            .last_tick
            .map(|prev| now.duration_since(prev).as_secs_f32())
            .unwrap_or(0.0);
        self.last_tick = Some(now);
        self.advance(dt)
    }

    /// `MM:SS` 形式の残り時間文字列を返します。
    pub fn formatted_time(&self) -> String {
        let secs = if self.remaining_secs.is_finite() {
            self.remaining_secs.ceil().max(0.0) as u32
        } else {
            0
        };
        let mins = secs / 60;
        let rem = secs % 60;
        format!("{mins:02}:{rem:02}")
    }
}

impl ViviviGuiApp {
    /// QuMaEditor 風 Zen モード（集中執筆モード）の ON / OFF を切り替えます。
    pub fn toggle_zen_mode(&mut self) {
        self.zen_mode = !self.zen_mode;
        self.menu_bar.close();
        if self.zen_mode {
            self.core.status_message = Some(
                self.tr(
                    "🧘 Zen モードを開始しました (F11 で通常表示へ戻る)",
                    "Zen mode enabled (press F11 to exit)",
                )
                .to_string(),
            );
        } else {
            self.ambient_audio.stop();
            self.core.status_message = Some(
                self.tr("Zen モードを終了しました", "Zen mode disabled")
                    .to_string(),
            );
        }
    }

    /// Zen モード時にエディタ本文を中央寄せするための左右余白パネルを描画します。
    pub(crate) fn render_zen_margins(&self, ui: &mut egui::Ui, pal: &GuiPalette) {
        if !self.zen_max_width.is_finite() || self.zen_max_width <= 0.0 {
            return;
        }
        let total_w = ui.ctx().content_rect().width();
        let margin_w = ((total_w - self.zen_max_width) * 0.5).max(0.0);
        if margin_w < 24.0 {
            return;
        }
        egui::Panel::left("zen_left_margin")
            .exact_size(margin_w)
            .resizable(false)
            .frame(Frame::NONE.fill(pal.bg_editor))
            .show(ui, |_| {});
        egui::Panel::right("zen_right_margin")
            .exact_size(margin_w)
            .resizable(false)
            .frame(Frame::NONE.fill(pal.bg_editor))
            .show(ui, |_| {});
    }

    /// Zen モード時に画面右上へポモドーロタイマーと解除ボタンのフローティングバーを描画します。
    pub(crate) fn render_zen_overlay(&mut self, ctx: &egui::Context, pal: &GuiPalette) {
        if !self.zen_mode {
            return;
        }
        let is_ja = self.is_ja();
        let tr = |ja: &'static str, en: &'static str| vivivi_app::tr(is_ja, ja, en);
        if let Some(err) = self.ambient_audio.poll_error() {
            self.core.status_message = Some(if is_ja {
                format!("集中音響エラー: {err}")
            } else {
                format!("Ambient audio error: {err}")
            });
        }

        let phase_color = match self.pomodoro.phase {
            PomodoroPhase::Work => pal.accent_blue,
            PomodoroPhase::Break => pal.accent_green,
        };

        egui::Area::new(egui::Id::unique("zen_mode_floating_overlay"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-12.0, 12.0))
            .show(ctx, |ui| {
                Frame::popup(ui.style())
                    .fill(Color32::from_rgba_unmultiplied(
                        pal.bg_panel.r(),
                        pal.bg_panel.g(),
                        pal.bg_panel.b(),
                        225,
                    ))
                    .stroke(Stroke::new(1.0, pal.border))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                super::ui_icons::ui_icon(
                                    ui,
                                    super::ui_icons::UiIcon::Stopwatch,
                                    14.0,
                                    phase_color,
                                );
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{} [{}]",
                                        self.pomodoro.formatted_time(),
                                        self.pomodoro.phase.label(is_ja)
                                    ))
                                    .color(phase_color)
                                    .strong()
                                    .monospace()
                                    .size(12.5),
                                );

                                let toggle_icon = if self.pomodoro.running {
                                    super::ui_icons::UiIcon::Pause
                                } else {
                                    super::ui_icons::UiIcon::Play
                                };
                                if super::ui_icons::ui_icon_button(ui, toggle_icon, "")
                                    .on_hover_text(tr(
                                        "ポモドーロ開始 / 一時停止",
                                        "Start / Pause Pomodoro",
                                    ))
                                    .clicked()
                                {
                                    self.pomodoro.toggle();
                                }

                                if super::ui_icons::ui_icon_button(
                                    ui,
                                    super::ui_icons::UiIcon::Refresh,
                                    "",
                                )
                                .on_hover_text(tr("タイマーをリセット", "Reset timer"))
                                .clicked()
                                {
                                    self.pomodoro.reset();
                                }

                                if self.pomodoro.completed_cycles > 0 {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "×{}",
                                            self.pomodoro.completed_cycles
                                        ))
                                        .color(pal.fg_dimmed)
                                        .size(11.0),
                                    );
                                }

                                ui.separator();

                                if ui
                                    .small_button(tr("Zen 終了 (F11)", "Exit Zen (F11)"))
                                    .on_hover_text(tr(
                                        "通常レイアウトに戻る",
                                        "Return to normal layout",
                                    ))
                                    .clicked()
                                {
                                    self.toggle_zen_mode();
                                }
                            });

                            ui.separator();

                            // 集中音響コントロール行
                            ui.horizontal(|ui| {
                                let is_playing = self.ambient_audio.is_playing();
                                let audio_icon = if is_playing {
                                    super::ui_icons::UiIcon::VolumeOn
                                } else {
                                    super::ui_icons::UiIcon::VolumeMuted
                                };
                                if super::ui_icons::ui_icon_button(ui, audio_icon, "")
                                    .on_hover_text(tr(
                                        "集中音響の再生 / 停止",
                                        "Play / Stop ambient sound",
                                    ))
                                    .clicked()
                                {
                                    match self.ambient_audio.toggle() {
                                        Ok(true) => {
                                            let kind_label = self.ambient_audio.kind().label(is_ja);
                                            self.core.status_message = Some(if is_ja {
                                                format!("🎧 集中音響を再生中: {kind_label}")
                                            } else {
                                                format!("Playing ambient audio: {kind_label}")
                                            });
                                        }
                                        Ok(false) => {
                                            self.core.status_message = Some(
                                                tr(
                                                    "集中音響を停止しました",
                                                    "Ambient audio stopped",
                                                )
                                                .to_string(),
                                            );
                                        }
                                        Err(err) => {
                                            self.core.status_message = Some(if is_ja {
                                                format!("集中音響エラー: {err}")
                                            } else {
                                                format!("Ambient audio error: {err}")
                                            });
                                        }
                                    }
                                }

                                let current_kind = self.ambient_audio.kind();
                                let mut selected_kind = current_kind;
                                egui::ComboBox::from_id_salt("zen_ambient_sound_kind")
                                    .selected_text(current_kind.label(is_ja))
                                    .width(116.0)
                                    .show_ui(ui, |ui| {
                                        for kind in crate::ambient_audio::AmbientSoundKind::ALL {
                                            ui.selectable_value(
                                                &mut selected_kind,
                                                kind,
                                                kind.label(is_ja),
                                            )
                                            .on_hover_text(kind.description(is_ja));
                                        }
                                    })
                                    .response
                                    .on_hover_text(current_kind.description(is_ja));
                                if selected_kind != current_kind {
                                    self.ambient_audio.set_kind(selected_kind);
                                }

                                let mut vol = self.ambient_audio.volume();
                                let slider_resp = ui.add_sized(
                                    [80.0, 16.0],
                                    egui::Slider::new(&mut vol, 0.0..=1.0).show_value(false),
                                );
                                if slider_resp.changed() {
                                    self.ambient_audio.set_volume(vol);
                                }
                                ui.label(
                                    egui::RichText::new(format!("{:>3}%", (vol * 100.0).round()))
                                        .color(pal.fg_dimmed)
                                        .monospace()
                                        .size(11.0),
                                );
                            });
                        });
                    });
            });
    }
}
