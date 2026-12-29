//! Zen モード向けの集中音響（カラーノイズ5種：ホワイト・ピンク・ブラウン・グレー・グリーン）生成・再生モジュール。
//!
//! 外部音声アセットを持たず、純粋な Rust プロシージャル合成（高域の角取りローパス・超低速かつ浅いゆらぎ・
//! 軽いステレオクロスフィード）と `cpal` による遅延初期化ストリームで、軽量かつ聴き疲れしにくい背景音を実現します。

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SizedSample, Stream, StreamConfig};

/// 集中音響のカラーノイズプリセット。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AmbientSoundKind {
    /// ホワイトノイズ（全周波数均等を穏やかにローパスした柔らかい音）
    #[default]
    White,
    /// ピンクノイズ（1/f 特性・柔らかく聴き疲れしにくい）
    Pink,
    /// ブラウンノイズ（1/f^2 特性・低域中心で温かく深い音）
    Brown,
    /// グレーノイズ（等ラウドネス補正風で人間の耳にフラットに聞こえる音）
    Grey,
    /// グリーンノイズ（500Hz前後の中域中心・自然界の背景音に近い落ち着いた音）
    Green,
}

impl AmbientSoundKind {
    /// UI 表示・切替に用いる全プリセット一覧。
    pub const ALL: [Self; 5] = [
        Self::White,
        Self::Pink,
        Self::Brown,
        Self::Grey,
        Self::Green,
    ];

    /// 日本語表示名を返します。
    pub fn label_ja(&self) -> &'static str {
        match self {
            Self::White => "ホワイトノイズ",
            Self::Pink => "ピンクノイズ",
            Self::Brown => "ブラウンノイズ",
            Self::Grey => "グレーノイズ",
            Self::Green => "グリーンノイズ",
        }
    }

    /// 英語表示名を返します。
    pub fn label_en(&self) -> &'static str {
        match self {
            Self::White => "White Noise",
            Self::Pink => "Pink Noise",
            Self::Brown => "Brown Noise",
            Self::Grey => "Grey Noise",
            Self::Green => "Green Noise",
        }
    }

    /// 言語フラグに応じた表示名を返します。
    pub fn label(&self, is_ja: bool) -> &'static str {
        if is_ja {
            self.label_ja()
        } else {
            self.label_en()
        }
    }

    /// 各カラーノイズの特徴を説明する日本語ツールチップ文を返します。
    pub fn description_ja(&self) -> &'static str {
        match self {
            Self::White => {
                "全周波数帯を均等に含むノイズ（高域を穏やかに丸め済み）。周囲の雑音を均一にマスクしたいときに。"
            }
            Self::Pink => {
                "高域に向けて緩やかに減衰する 1/f 特性。柔らかく聴き疲れしにくい音で、長時間の集中作業向け。"
            }
            Self::Brown => {
                "低域が強く響く 1/f² 特性。滝や遠くの雷鳴のように深く落ち着いた音で、思考を落ち着けたいときに。"
            }
            Self::Grey => {
                "人間の聴覚特性（等ラウドネス）に合わせ中域を抑えた音。全帯域がフラットで自然に聞こえます。"
            }
            Self::Green => {
                "500Hz 前後の中域を中心としたノイズ。森の風や川のせせらぎに近い穏やかな背景音。"
            }
        }
    }

    /// 各カラーノイズの特徴を説明する英語ツールチップ文を返します。
    pub fn description_en(&self) -> &'static str {
        match self {
            Self::White => {
                "Equal energy across frequencies with softened highs. Good for uniform noise masking."
            }
            Self::Pink => {
                "1/f roll-off toward higher frequencies. Soft and easy on the ears for long focus sessions."
            }
            Self::Brown => {
                "Deep 1/f² low-frequency rumble like a distant waterfall. Calming for deep thinking."
            }
            Self::Grey => {
                "Perceptually balanced equal-loudness curve. Sounds flat and natural across all bands."
            }
            Self::Green => {
                "Mid-band noise centered around 500 Hz. Gentle background reminiscent of wind in trees."
            }
        }
    }

    /// 言語フラグに応じたツールチップ説明文を返します。
    pub fn description(&self, is_ja: bool) -> &'static str {
        if is_ja {
            self.description_ja()
        } else {
            self.description_en()
        }
    }

    /// 共有アトミック値へ変換します。
    pub fn as_u8(self) -> u8 {
        match self {
            Self::White => 0,
            Self::Pink => 1,
            Self::Brown => 2,
            Self::Grey => 3,
            Self::Green => 4,
        }
    }

    /// 共有アトミック値から復元します。
    pub fn from_u8(value: u8) -> Self {
        match value {
            1 => Self::Pink,
            2 => Self::Brown,
            3 => Self::Grey,
            4 => Self::Green,
            _ => Self::White,
        }
    }
}

/// 1次ローパスフィルタの平滑係数を計算します（カットオフ周波数 `cutoff_hz`）。
fn one_pole_lp_alpha(cutoff_hz: f32, sample_rate: f32) -> f32 {
    let dt = 1.0 / sample_rate.max(8_000.0);
    let rc = 1.0 / (std::f32::consts::TAU * cutoff_hz.max(20.0));
    dt / (rc + dt)
}

/// 1次ハイパスフィルタの平滑係数を計算します（カットオフ周波数 `cutoff_hz`）。
fn one_pole_hp_alpha(cutoff_hz: f32, sample_rate: f32) -> f32 {
    let dt = 1.0 / sample_rate.max(8_000.0);
    let rc = 1.0 / (std::f32::consts::TAU * cutoff_hz.max(20.0));
    rc / (rc + dt)
}

/// 事前計算済みの 1次フィルタ平滑係数セット。
#[derive(Debug, Clone, Copy)]
struct FilterCoeffs {
    white_lp: f32,
    pink_lp: f32,
    brown_lp: f32,
    grey_lp_low: f32,
    grey_lp_mid: f32,
    grey_lp_soft: f32,
    green_hp: f32,
    green_lp: f32,
}

impl FilterCoeffs {
    fn new(sample_rate: f32) -> Self {
        Self {
            white_lp: one_pole_lp_alpha(4_500.0, sample_rate),
            pink_lp: one_pole_lp_alpha(3_800.0, sample_rate),
            brown_lp: one_pole_lp_alpha(1_400.0, sample_rate),
            grey_lp_low: one_pole_lp_alpha(420.0, sample_rate),
            grey_lp_mid: one_pole_lp_alpha(2_600.0, sample_rate),
            grey_lp_soft: one_pole_lp_alpha(4_200.0, sample_rate),
            green_hp: one_pole_hp_alpha(180.0, sample_rate),
            green_lp: one_pole_lp_alpha(900.0, sample_rate),
        }
    }
}

/// 1チャンネル分のプロシージャルノイズ・フィルタ状態。
#[derive(Debug, Clone)]
struct ChannelNoiseGen {
    rng_state: u64,
    phase: f32,
    // Paul Kellet の 7段ピンクノイズ IIR フィルタ状態
    b0: f32,
    b1: f32,
    b2: f32,
    b3: f32,
    b4: f32,
    b5: f32,
    b6: f32,
    // ブラウンノイズのリーキー積分状態
    brown: f32,
    // 角取り用ローパスフィルタ状態（各種共有）
    lp_soft: f32,
    // グリーンノイズ用バンドパス状態（HP 1段 + LP 2段）
    green_hp_prev_in: f32,
    green_hp_prev_out: f32,
    green_lp1: f32,
    green_lp2: f32,
    // グレーノイズ用の中域抑制・高域丸め状態
    grey_lp_low: f32,
    grey_lp_mid: f32,
    grey_lp_soft: f32,
}

impl ChannelNoiseGen {
    fn new(seed: u64, initial_phase: f32) -> Self {
        Self {
            rng_state: seed.max(1),
            phase: initial_phase,
            b0: 0.0,
            b1: 0.0,
            b2: 0.0,
            b3: 0.0,
            b4: 0.0,
            b5: 0.0,
            b6: 0.0,
            brown: 0.0,
            lp_soft: 0.0,
            green_hp_prev_in: 0.0,
            green_hp_prev_out: 0.0,
            green_lp1: 0.0,
            green_lp2: 0.0,
            grey_lp_low: 0.0,
            grey_lp_mid: 0.0,
            grey_lp_soft: 0.0,
        }
    }

    /// `[-1.0, 1.0)` の一様乱数を `xorshift64` で生成します。
    fn next_white(&mut self) -> f32 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x;
        let unit = ((x >> 40) as f32) / ((1u32 << 24) as f32);
        unit * 2.0 - 1.0
    }

    /// Paul Kellet の 7段 IIR フィルタによるピンクノイズ（1/f 特性）。
    fn next_pink(&mut self, white: f32) -> f32 {
        self.b0 = 0.99886 * self.b0 + white * 0.0555179;
        self.b1 = 0.99332 * self.b1 + white * 0.0750759;
        self.b2 = 0.96900 * self.b2 + white * 0.153_852;
        self.b3 = 0.86650 * self.b3 + white * 0.3104856;
        self.b4 = 0.55000 * self.b4 + white * 0.5329522;
        self.b5 = -0.7616 * self.b5 - white * 0.0168980;
        let pink =
            self.b0 + self.b1 + self.b2 + self.b3 + self.b4 + self.b5 + self.b6 + white * 0.5362;
        self.b6 = white * 0.115926;
        pink * 0.11
    }

    /// リーキー積分器によるブラウンノイズ（低域中心）。
    fn next_brown(&mut self, white: f32) -> f32 {
        self.brown = (self.brown + 0.02 * white) / 1.02;
        self.brown * 3.2
    }

    /// 超低速（約30〜45秒周期）かつごく浅いゆらぎ（0.92..=1.00）。
    fn next_slow_drift(&mut self, sample_rate: f32) -> f32 {
        let dt = 1.0 / sample_rate;
        self.phase += dt;
        if self.phase > 10_000.0 {
            self.phase -= 10_000.0;
        }
        let wave = 0.5 * (self.phase * std::f32::consts::TAU * 0.023).sin()
            + 0.5 * (self.phase * std::f32::consts::TAU * 0.037).sin();
        0.96 + 0.04 * wave
    }

    fn next_sample(
        &mut self,
        kind: AmbientSoundKind,
        sample_rate: f32,
        coeffs: &FilterCoeffs,
    ) -> f32 {
        let white = self.next_white();
        let drift = self.next_slow_drift(sample_rate);

        let raw = match kind {
            AmbientSoundKind::White => {
                // 高域のシャリシャリ感を丸める穏やかなローパス（約 4.5kHz）
                self.lp_soft += coeffs.white_lp * (white - self.lp_soft);
                self.lp_soft * 0.48
            }
            AmbientSoundKind::Pink => {
                let pink = self.next_pink(white);
                // 遠くで鳴る柔らかい質感を出すローパス（約 3.8kHz）
                self.lp_soft += coeffs.pink_lp * (pink - self.lp_soft);
                self.lp_soft * 0.92
            }
            AmbientSoundKind::Brown => {
                let brown = self.next_brown(white);
                // 籠りを保ちながら角だけ整えるローパス（約 1.4kHz）
                self.lp_soft += coeffs.brown_lp * (brown - self.lp_soft);
                self.lp_soft * 0.95
            }
            AmbientSoundKind::Grey => {
                // 等ラウドネス補正風: 低域と高域を適度に残しつつ耳に刺さりやすい中域（1〜3kHz）を抑える
                self.grey_lp_low += coeffs.grey_lp_low * (white - self.grey_lp_low);
                self.grey_lp_mid += coeffs.grey_lp_mid * (white - self.grey_lp_mid);
                let low_shelf = self.grey_lp_low * 1.15;
                let high_soft = (white - self.grey_lp_mid) * 0.24;
                let mid_cut = (self.grey_lp_mid - self.grey_lp_low) * 0.22;
                let combined = low_shelf + mid_cut + high_soft;
                self.grey_lp_soft += coeffs.grey_lp_soft * (combined - self.grey_lp_soft);
                self.grey_lp_soft * 0.68
            }
            AmbientSoundKind::Green => {
                // ピンクノイズに 1次ハイパス（約180Hz）＋ 2段ローパス（約900Hz）を掛けた 500Hz 中心バンドパス
                let pink = self.next_pink(white);
                let hp = coeffs.green_hp * (self.green_hp_prev_out + pink - self.green_hp_prev_in);
                self.green_hp_prev_in = pink;
                self.green_hp_prev_out = hp;
                self.green_lp1 += coeffs.green_lp * (hp - self.green_lp1);
                self.green_lp2 += coeffs.green_lp * (self.green_lp1 - self.green_lp2);
                self.green_lp2 * 1.85
            }
        };

        (raw * drift).clamp(-1.0, 1.0)
    }
}

/// 純粋 Rust のステレオ対応プロシージャル集中音響生成器（`cpal` 非依存）。
#[derive(Debug, Clone)]
pub struct AmbientGenerator {
    sample_rate: f32,
    coeffs: FilterCoeffs,
    left: ChannelNoiseGen,
    right: ChannelNoiseGen,
}

impl Default for AmbientGenerator {
    fn default() -> Self {
        Self::new(44_100.0)
    }
}

impl AmbientGenerator {
    /// 指定サンプルレート（Hz）でステレオ生成器を初期化します。
    pub fn new(sample_rate: f32) -> Self {
        let sr = if sample_rate.is_finite() {
            sample_rate.max(8_000.0)
        } else {
            44_100.0
        };
        Self {
            sample_rate: sr,
            coeffs: FilterCoeffs::new(sr),
            left: ChannelNoiseGen::new(0x9E37_79B9_7F4A_7C15, 0.0),
            right: ChannelNoiseGen::new(0xD1B5_4A32_D192_ED03, 1.4),
        }
    }

    /// 指定プリセットの次ステレオフレーム `(left, right)`（`[-1.0, 1.0]` クランプ済み）を返します。
    ///
    /// 独立生成した左右チャンネルを軽くクロスフィード（78% / 22%）し、
    /// 不自然な分離感を防ぎつつ自然な空間の広がりを付与します。
    pub fn next_stereo_frame(&mut self, kind: AmbientSoundKind) -> (f32, f32) {
        let raw_l = self.left.next_sample(kind, self.sample_rate, &self.coeffs);
        let raw_r = self.right.next_sample(kind, self.sample_rate, &self.coeffs);
        let l = (raw_l * 0.78 + raw_r * 0.22).clamp(-1.0, 1.0);
        let r = (raw_r * 0.78 + raw_l * 0.22).clamp(-1.0, 1.0);
        (l, r)
    }

    /// モノラル互換の次サンプル（左右平均、`[-1.0, 1.0]` クランプ済み）を返します。
    pub fn next_sample(&mut self, kind: AmbientSoundKind) -> f32 {
        let (l, r) = self.next_stereo_frame(kind);
        ((l + r) * 0.5).clamp(-1.0, 1.0)
    }
}

/// Zen モード用の集中音響コントローラ（ストリームは初回再生時に遅延初期化）。
pub struct AmbientAudioController {
    kind: AmbientSoundKind,
    volume: f32,
    playing: bool,
    pub last_error: Option<String>,
    shared_kind: Arc<AtomicU8>,
    shared_volume: Arc<AtomicU32>,
    shared_playing: Arc<AtomicBool>,
    shared_failed: Arc<AtomicBool>,
    stream: Option<Stream>,
}

impl Default for AmbientAudioController {
    fn default() -> Self {
        let kind = AmbientSoundKind::default();
        let volume = 0.20_f32;
        Self {
            kind,
            volume,
            playing: false,
            last_error: None,
            shared_kind: Arc::new(AtomicU8::new(kind.as_u8())),
            shared_volume: Arc::new(AtomicU32::new(volume.to_bits())),
            shared_playing: Arc::new(AtomicBool::new(false)),
            shared_failed: Arc::new(AtomicBool::new(false)),
            stream: None,
        }
    }
}

impl AmbientAudioController {
    /// 現在再生中かどうかを返します。
    pub fn is_playing(&self) -> bool {
        self.playing && !self.shared_failed.load(Ordering::Relaxed)
    }

    /// バックグラウンドの音声ストリームで異常が発生していれば停止同期してエラー文を返します。
    pub fn poll_error(&mut self) -> Option<String> {
        if self.shared_failed.swap(false, Ordering::Relaxed) {
            self.stop();
            let msg = "音声出力ストリームが切断または停止しました".to_string();
            self.last_error = Some(msg.clone());
            Some(msg)
        } else {
            None
        }
    }

    /// 現在選択中の音源プリセットを返します。
    pub fn kind(&self) -> AmbientSoundKind {
        self.kind
    }

    /// 現在の音量（`0.0..=1.0`）を返します。
    pub fn volume(&self) -> f32 {
        self.volume
    }

    /// 音源プリセットを切り替えます（再生中も即座に反映）。
    pub fn set_kind(&mut self, kind: AmbientSoundKind) {
        self.kind = kind;
        self.shared_kind.store(kind.as_u8(), Ordering::Relaxed);
    }

    /// 音量を設定します（`0.0..=1.0` にクランプされ、再生中も即座に反映）。
    pub fn set_volume(&mut self, volume: f32) {
        let clamped = if volume.is_finite() {
            volume.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.volume = clamped;
        self.shared_volume
            .store(clamped.to_bits(), Ordering::Relaxed);
    }

    /// 再生と停止を切り替えます。戻り値は切替後の再生状態です。
    pub fn toggle(&mut self) -> Result<bool, String> {
        if self.playing {
            self.stop();
            Ok(false)
        } else {
            self.start()?;
            Ok(true)
        }
    }

    /// オーディオ出力ストリームを構築して集中音響の再生を開始します。
    pub fn start(&mut self) -> Result<(), String> {
        if self.playing && self.stream.is_some() {
            return Ok(());
        }

        let host = cpal::default_host();
        let device = host.default_output_device().ok_or_else(|| {
            let msg = "音声出力デバイスが見つかりませんでした".to_string();
            self.last_error = Some(msg.clone());
            msg
        })?;

        let supported_config = device.default_output_config().map_err(|e| {
            let msg = format!("音声出力設定の取得に失敗しました: {e}");
            self.last_error = Some(msg.clone());
            msg
        })?;

        let sample_format = supported_config.sample_format();
        let config: StreamConfig = supported_config.into();
        let shared_kind = Arc::clone(&self.shared_kind);
        let shared_volume = Arc::clone(&self.shared_volume);
        let shared_playing = Arc::clone(&self.shared_playing);
        let shared_failed = Arc::clone(&self.shared_failed);
        shared_failed.store(false, Ordering::Relaxed);
        shared_playing.store(true, Ordering::Relaxed);

        let stream_result = match sample_format {
            cpal::SampleFormat::F32 => build_output_stream::<f32>(
                &device,
                &config,
                shared_kind,
                shared_volume,
                shared_playing,
                shared_failed,
            ),
            cpal::SampleFormat::I16 => build_output_stream::<i16>(
                &device,
                &config,
                shared_kind,
                shared_volume,
                shared_playing,
                shared_failed,
            ),
            cpal::SampleFormat::U16 => build_output_stream::<u16>(
                &device,
                &config,
                shared_kind,
                shared_volume,
                shared_playing,
                shared_failed,
            ),
            other => Err(format!("未対応の音声サンプル形式です: {other:?}")),
        };

        let stream = match stream_result {
            Ok(s) => s,
            Err(msg) => {
                self.shared_playing.store(false, Ordering::Relaxed);
                self.last_error = Some(msg.clone());
                return Err(msg);
            }
        };

        if let Err(e) = stream.play() {
            self.shared_playing.store(false, Ordering::Relaxed);
            let msg = format!("音声ストリームの再生開始に失敗しました: {e}");
            self.last_error = Some(msg.clone());
            return Err(msg);
        }

        self.stream = Some(stream);
        self.playing = true;
        self.last_error = None;
        Ok(())
    }

    /// 再生を停止し、オーディオストリームを解放します。
    pub fn stop(&mut self) {
        self.shared_playing.store(false, Ordering::Relaxed);
        self.stream = None;
        self.playing = false;
    }
}

impl Drop for AmbientAudioController {
    fn drop(&mut self) {
        self.stop();
    }
}

fn build_output_stream<T>(
    device: &cpal::Device,
    config: &StreamConfig,
    shared_kind: Arc<AtomicU8>,
    shared_volume: Arc<AtomicU32>,
    shared_playing: Arc<AtomicBool>,
    shared_failed: Arc<AtomicBool>,
) -> Result<Stream, String>
where
    T: SizedSample + Sample + FromSample<f32> + Send + 'static,
{
    let channels = (config.channels as usize).max(1);
    let mut generator = AmbientGenerator::new(config.sample_rate.0 as f32);
    let shared_playing_err = Arc::clone(&shared_playing);

    device
        .build_output_stream(
            config,
            move |data: &mut [T], _| {
                if !shared_playing.load(Ordering::Relaxed) {
                    for sample in data.iter_mut() {
                        *sample = T::from_sample(0.0_f32);
                    }
                    return;
                }
                let kind = AmbientSoundKind::from_u8(shared_kind.load(Ordering::Relaxed));
                let vol = f32::from_bits(shared_volume.load(Ordering::Relaxed)).clamp(0.0, 1.0);
                for frame in data.chunks_mut(channels) {
                    let (l, r) = generator.next_stereo_frame(kind);
                    let mono = (l + r) * 0.5 * vol;
                    if frame.len() == 1 {
                        frame[0] = T::from_sample(mono);
                    } else {
                        frame[0] = T::from_sample(l * vol);
                        frame[1] = T::from_sample(r * vol);
                        let mono_sample = T::from_sample(mono);
                        for out in frame.iter_mut().skip(2) {
                            *out = mono_sample;
                        }
                    }
                }
            },
            move |_err| {
                shared_playing_err.store(false, Ordering::Relaxed);
                shared_failed.store(true, Ordering::Relaxed);
            },
            None,
        )
        .map_err(|e| format!("音声ストリームの構築に失敗しました: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_ambient_presets_produce_finite_non_silent_stereo_frames() {
        for kind in AmbientSoundKind::ALL {
            let mut generator = AmbientGenerator::new(44_100.0);
            let mut max_abs = 0.0_f32;
            let mut has_stereo_diff = false;
            for _ in 0..4_096 {
                let (l, r) = generator.next_stereo_frame(kind);
                assert!(l.is_finite() && r.is_finite(), "{kind:?} が非有限値です");
                assert!(
                    (-1.0..=1.0).contains(&l) && (-1.0..=1.0).contains(&r),
                    "{kind:?} が範囲外です: ({l}, {r})"
                );
                max_abs = max_abs.max(l.abs()).max(r.abs());
                if (l - r).abs() > 1e-6 {
                    has_stereo_diff = true;
                }
            }
            assert!(
                max_abs > 0.001,
                "{kind:?} が無音になっています (max_abs={max_abs})"
            );
            assert!(has_stereo_diff, "{kind:?} にステレオ差がありません");
        }
    }

    #[test]
    fn test_controller_volume_clamp_and_kind_switch() {
        let mut ctrl = AmbientAudioController::default();
        assert!(!ctrl.is_playing());
        assert_eq!(ctrl.kind(), AmbientSoundKind::White);
        assert!((ctrl.volume() - 0.20).abs() < f32::EPSILON);

        for kind in AmbientSoundKind::ALL {
            ctrl.set_kind(kind);
            assert_eq!(ctrl.kind(), kind);
            assert_eq!(
                AmbientSoundKind::from_u8(ctrl.shared_kind.load(Ordering::Relaxed)),
                kind
            );
        }

        ctrl.set_volume(1.8);
        assert!((ctrl.volume() - 1.0).abs() < f32::EPSILON);

        ctrl.set_volume(-0.5);
        assert!((ctrl.volume() - 0.0).abs() < f32::EPSILON);

        ctrl.set_volume(f32::NAN);
        assert!((ctrl.volume() - 0.0).abs() < f32::EPSILON);
    }

    #[test]
    fn test_all_ambient_descriptions_non_empty_and_unique() {
        let mut seen = std::collections::HashSet::new();
        for kind in AmbientSoundKind::ALL {
            let desc = kind.description_ja();
            assert!(!desc.trim().is_empty(), "{kind:?} の説明文が空です");
            assert!(
                seen.insert(desc),
                "{kind:?} の説明文が他のプリセットと重複しています"
            );
        }
    }
}
