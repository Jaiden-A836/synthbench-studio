//! Patch parameters, the built-in presets, mutation and JSON persistence.

use std::path::Path;

use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Waveform {
    Sine,
    Square,
    Sawtooth,
    Triangle,
    Noise,
}

impl Waveform {
    pub const ALL: [Self; 5] = [
        Self::Sine,
        Self::Square,
        Self::Sawtooth,
        Self::Triangle,
        Self::Noise,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Sine => "SINE",
            Self::Square => "SQUARE",
            Self::Sawtooth => "SAWTOOTH",
            Self::Triangle => "TRIANGLE",
            Self::Noise => "NOISE",
        }
    }

    pub fn next(self) -> Self {
        Self::ALL[(self as usize + 1) % Self::ALL.len()]
    }
}

/// The adjustable numeric parameters, in slider order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Param {
    Duration,
    FreqStart,
    FreqEnd,
    Attack,
    Decay,
    Sustain,
    Release,
    FmFreq,
    FmDepth,
    NoiseMix,
    LpCutoff,
    Drive,
    Volume,
}

impl Param {
    pub const ALL: [Self; 13] = [
        Self::Duration,
        Self::FreqStart,
        Self::FreqEnd,
        Self::Attack,
        Self::Decay,
        Self::Sustain,
        Self::Release,
        Self::FmFreq,
        Self::FmDepth,
        Self::NoiseMix,
        Self::LpCutoff,
        Self::Drive,
        Self::Volume,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Duration => "DURATION (s)",
            Self::FreqStart => "START PITCH (Hz)",
            Self::FreqEnd => "END PITCH (Hz)",
            Self::Attack => "ATTACK (s)",
            Self::Decay => "DECAY (s)",
            Self::Sustain => "SUSTAIN LEVEL",
            Self::Release => "RELEASE (s)",
            Self::FmFreq => "FM / LFO RATE (Hz)",
            Self::FmDepth => "FM DEPTH",
            Self::NoiseMix => "NOISE MIX",
            Self::LpCutoff => "LOW-PASS CUTOFF",
            Self::Drive => "SATURATION DRIVE",
            Self::Volume => "VOLUME",
        }
    }

    /// Slider travel.
    pub fn range(self) -> (f64, f64) {
        match self {
            Self::Duration => (0.06, 2.0),
            Self::FreqStart => (30.0, 1800.0),
            Self::FreqEnd => (20.0, 1800.0),
            Self::Attack => (0.002, 0.5),
            Self::Decay => (0.01, 0.8),
            Self::Sustain | Self::Volume => (0.0, 1.0),
            Self::Release => (0.01, 1.0),
            Self::FmFreq => (0.0, 120.0),
            Self::FmDepth => (0.0, 0.9),
            Self::NoiseMix => (0.0, 1.0),
            Self::LpCutoff => (0.08, 1.0),
            Self::Drive => (1.0, 5.5),
        }
    }

    /// Values a patch file may hold, a little wider than the sliders.
    fn limits(self) -> (f64, f64) {
        match self {
            Self::Duration => (0.04, 2.5),
            Self::FreqStart | Self::FreqEnd => (1.0, 20_000.0),
            Self::Attack | Self::Decay | Self::Release => (0.0, 3.0),
            Self::Sustain | Self::Volume | Self::FmDepth | Self::NoiseMix => (0.0, 1.0),
            Self::FmFreq => (0.0, 200.0),
            Self::LpCutoff => (0.02, 1.0),
            Self::Drive => (1.0, 6.0),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Patch {
    pub name: String,
    pub waveform: Waveform,
    pub duration: f64,
    pub freq_start: f64,
    pub freq_end: f64,
    pub attack: f64,
    pub decay: f64,
    pub sustain: f64,
    pub release: f64,
    pub fm_freq: f64,
    pub fm_depth: f64,
    pub noise_mix: f64,
    pub lp_cutoff: f64,
    pub drive: f64,
    pub volume: f64,
}

impl Patch {
    pub fn get(&self, param: Param) -> f64 {
        match param {
            Param::Duration => self.duration,
            Param::FreqStart => self.freq_start,
            Param::FreqEnd => self.freq_end,
            Param::Attack => self.attack,
            Param::Decay => self.decay,
            Param::Sustain => self.sustain,
            Param::Release => self.release,
            Param::FmFreq => self.fm_freq,
            Param::FmDepth => self.fm_depth,
            Param::NoiseMix => self.noise_mix,
            Param::LpCutoff => self.lp_cutoff,
            Param::Drive => self.drive,
            Param::Volume => self.volume,
        }
    }

    pub fn set(&mut self, param: Param, value: f64) {
        let slot = match param {
            Param::Duration => &mut self.duration,
            Param::FreqStart => &mut self.freq_start,
            Param::FreqEnd => &mut self.freq_end,
            Param::Attack => &mut self.attack,
            Param::Decay => &mut self.decay,
            Param::Sustain => &mut self.sustain,
            Param::Release => &mut self.release,
            Param::FmFreq => &mut self.fm_freq,
            Param::FmDepth => &mut self.fm_depth,
            Param::NoiseMix => &mut self.noise_mix,
            Param::LpCutoff => &mut self.lp_cutoff,
            Param::Drive => &mut self.drive,
            Param::Volume => &mut self.volume,
        };
        *slot = value;
    }

    pub fn validate(&self) -> Result<()> {
        // The name becomes part of file names and a Python function name.
        ensure!(
            (1..=32).contains(&self.name.len())
                && self
                    .name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_'),
            "patch name must be 1 to 32 letters, digits or underscores"
        );
        for param in Param::ALL {
            let (lo, hi) = param.limits();
            let value = self.get(param);
            ensure!(
                (lo..=hi).contains(&value),
                "{} must be between {lo} and {hi}, got {value}",
                param.label()
            );
        }
        Ok(())
    }

    pub fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("cannot read {}", path.display()))?;
        let patch: Self = serde_json::from_str(&text)
            .with_context(|| format!("invalid patch file {}", path.display()))?;
        patch.validate()?;
        Ok(patch)
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let context = || format!("cannot write {}", path.display());
        if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir).with_context(context)?;
        }
        let text = serde_json::to_string_pretty(self)? + "\n";
        std::fs::write(path, text).with_context(context)
    }

    /// Randomizes the oscillator, pitch and tone; the envelope is kept.
    pub fn mutate(&mut self, rng: &mut fastrand::Rng) {
        let mut between = |lo: f64, hi: f64| ((lo + rng.f64() * (hi - lo)) * 100.0).round() / 100.0;
        self.duration = between(0.12, 0.95);
        self.freq_start = between(65.0, 1400.0);
        self.freq_end = between(35.0, 1200.0);
        self.fm_freq = between(0.0, 85.0);
        self.fm_depth = between(0.0, 0.55);
        self.noise_mix = between(0.0, 0.65);
        self.lp_cutoff = between(0.25, 1.0);
        self.drive = between(1.0, 3.8);
        self.waveform = Waveform::ALL[rng.usize(..Waveform::ALL.len())];
        self.name = format!("MUTATED_{}", rng.u32(100..1000));
    }
}

pub const PRESET_NAMES: [&str; 7] = [
    "UI_CONFIRM",
    "UI_ERROR",
    "LASER_ZAP",
    "EXPLOSION",
    "JUMP_SPRING",
    "COIN_PICKUP",
    "ENGINE_REV",
];

pub fn preset(index: usize) -> Patch {
    use Waveform::{Noise, Sawtooth, Sine, Square, Triangle};
    let index = index % PRESET_NAMES.len();
    // duration, pitch start/end, A, D, S, R, FM rate/depth, noise, cutoff, drive, volume
    let (waveform, v): (Waveform, [f64; 13]) = match index {
        0 => (
            Sine,
            [
                0.18, 587.33, 880.0, 0.005, 0.06, 0.4, 0.08, 0.0, 0.0, 0.0, 0.95, 1.0, 0.65,
            ],
        ),
        1 => (
            Square,
            [
                0.28, 190.0, 125.0, 0.005, 0.08, 0.5, 0.12, 18.0, 0.25, 0.08, 0.65, 1.8, 0.70,
            ],
        ),
        2 => (
            Sawtooth,
            [
                0.32, 920.0, 120.0, 0.005, 0.10, 0.25, 0.12, 55.0, 0.18, 0.08, 0.88, 1.5, 0.75,
            ],
        ),
        3 => (
            Noise,
            [
                1.15, 110.0, 28.0, 0.01, 0.35, 0.30, 0.55, 14.0, 0.40, 0.85, 0.35, 3.2, 0.85,
            ],
        ),
        4 => (
            Triangle,
            [
                0.26, 180.0, 540.0, 0.01, 0.09, 0.45, 0.10, 0.0, 0.0, 0.02, 0.90, 1.1, 0.70,
            ],
        ),
        5 => (
            Square,
            [
                0.24, 987.77, 1318.5, 0.004, 0.05, 0.55, 0.12, 0.0, 0.0, 0.0, 0.92, 1.0, 0.65,
            ],
        ),
        _ => (
            Sawtooth,
            [
                0.85, 55.0, 145.0, 0.08, 0.20, 0.75, 0.25, 28.0, 0.35, 0.18, 0.55, 2.4, 0.75,
            ],
        ),
    };
    let mut patch = Patch {
        name: PRESET_NAMES[index].to_owned(),
        waveform,
        duration: 0.0,
        freq_start: 0.0,
        freq_end: 0.0,
        attack: 0.0,
        decay: 0.0,
        sustain: 0.0,
        release: 0.0,
        fm_freq: 0.0,
        fm_depth: 0.0,
        noise_mix: 0.0,
        lp_cutoff: 0.0,
        drive: 0.0,
        volume: 0.0,
    };
    for (param, value) in Param::ALL.into_iter().zip(v) {
        patch.set(param, value);
    }
    patch
}
