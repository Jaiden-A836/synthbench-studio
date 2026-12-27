//! The five quality tiers: from a produced, mixed and mastered sound down to
//! old sound-chip hardware.

use std::borrow::Cow;

use serde::{Deserialize, Serialize};

use crate::dsp::SR;
use crate::fx::Biquad;
use crate::score::{Drum, Instrument, Material, Reverb, Score, Wave};
use crate::synth::Audio;

/// How polished a sound is, from the best to the most primitive.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Quality {
    /// Layered, mixed and mastered like a studio production.
    #[default]
    Epic,
    /// Equalized and mastered, without the extra layers.
    High,
    /// The plain synthesizer with light mastering.
    Medium,
    /// A small, narrow, nearly mono recording.
    Low,
    /// Square, triangle and noise voices of an 8-bit sound chip.
    Retro,
}

impl Quality {
    pub const ALL: [Self; 5] = [Self::Epic, Self::High, Self::Medium, Self::Low, Self::Retro];

    /// The word used for the tier in scores, the window and the command line.
    pub fn name(self) -> &'static str {
        match self {
            Self::Epic => "epic",
            Self::High => "high",
            Self::Medium => "medium",
            Self::Low => "low",
            Self::Retro => "retro",
        }
    }

    pub(crate) fn studio(self) -> bool {
        matches!(self, Self::Epic | Self::High)
    }
}

/// The score as this tier's "players" would perform it.
pub(crate) fn prepare(score: &Score) -> Cow<'_, Score> {
    let quality = score.quality;
    if quality == Quality::Medium {
        return Cow::Borrowed(score);
    }
    let mut s = score.clone();
    match quality {
        Quality::Epic | Quality::High => {
            // A produced mix keeps the room behind the sound, not on top of it.
            let (mix, room) = if quality == Quality::Epic {
                (0.75, 0.75)
            } else {
                (0.8, 0.85)
            };
            match &mut s.reverb {
                Some(r) if r.mix > 0.0 => {
                    r.mix *= mix;
                    r.room *= room;
                    r.damp = r.damp.max(0.5);
                }
                _ => {
                    s.reverb = Some(Reverb {
                        room: 0.2,
                        mix: 0.04,
                        damp: 0.5,
                    });
                }
            }
            for track in &mut s.tracks {
                let i = &mut track.instrument;
                if i.wave == Wave::Drum {
                    continue;
                }
                let bare = matches!(i.wave, Wave::Saw | Wave::Square) && i.unison == 1;
                if quality == Quality::Epic && bare && i.sustain > 0.3 {
                    i.unison = 3;
                    i.detune = i.detune.max(8.0);
                    i.spread = i.spread.max(0.5);
                }
            }
        }
        Quality::Low => {
            if let Some(r) = &mut s.reverb {
                r.mix *= 0.3;
            }
            for track in &mut s.tracks {
                track.instrument.unison = 1;
                track.instrument.chorus = 0.0;
            }
        }
        Quality::Retro => {
            (s.reverb, s.echo) = (None, None);
            for track in &mut s.tracks {
                track.instrument = chip(&track.instrument);
                // A chip has no stereo field.
                track.pan = 0.0;
            }
        }
        Quality::Medium => {}
    }
    Cow::Owned(s)
}

/// The closest a three-voice sound chip comes to an instrument.
fn chip(i: &Instrument) -> Instrument {
    let mut c = Instrument {
        attack: i.attack.min(0.02),
        decay: i.decay,
        sustain: i.sustain,
        release: i.release.min(0.06),
        slide: i.slide,
        vibrato_rate: i.vibrato_rate,
        vibrato_depth: i.vibrato_depth,
        vibrato_delay: i.vibrato_delay,
        tremolo_rate: i.tremolo_rate,
        tremolo_depth: i.tremolo_depth,
        ..Instrument::default()
    };
    match i.wave {
        Wave::Sine | Wave::Triangle => c.wave = Wave::Triangle,
        Wave::Square => (c.wave, c.duty) = (Wave::Square, i.duty),
        Wave::Saw => (c.wave, c.duty) = (Wave::Square, 0.25),
        Wave::Noise | Wave::Pink | Wave::Brown => c.wave = Wave::Noise,
        Wave::Pluck => {
            (c.wave, c.duty) = (Wave::Square, 0.125);
            (c.decay, c.sustain) = (i.decay.min(0.5), 0.0);
        }
        Wave::Modal => {
            (c.wave, c.duty) = (Wave::Square, 0.5);
            let held = matches!(i.material, Material::Organ | Material::Drawbar);
            c.decay = i.decay.min(0.7);
            c.sustain = if held { 0.8 } else { 0.0 };
        }
        Wave::Drum => {
            (c.attack, c.sustain, c.release) = (0.001, 0.0, 0.01);
            let (wave, decay, slide) = match i.drum {
                Drum::Kick | Drum::Tom | Drum::Timpani | Drum::Taiko | Drum::Boom => {
                    (Wave::Triangle, 0.14, -24.0)
                }
                Drum::Hat | Drum::Shaker | Drum::Cabasa | Drum::Rim | Drum::Clave => {
                    (Wave::Noise, 0.035, 0.0)
                }
                Drum::Cymbal | Drum::China | Drum::Gong | Drum::Impact => (Wave::Noise, 0.45, 0.0),
                _ => (Wave::Noise, 0.12, 0.0),
            };
            (c.wave, c.decay, c.slide) = (wave, decay, slide);
        }
    }
    c
}

/// Cookbook biquad; `gain` in dB only matters for peaks and shelves.
#[derive(Clone, Copy)]
enum Shape {
    HighPass,
    LowPass,
    Peak,
    LowShelf,
    HighShelf,
}

/// Makes the filter for one tone-shaping band.
fn biquad(shape: Shape, hz: f64, q: f64, gain: f64) -> Biquad {
    let w = std::f64::consts::TAU * hz / SR;
    let (sin, cos) = w.sin_cos();
    let alpha = sin / (2.0 * q);
    let a = 10f64.powf(gain / 40.0);
    let shelf = 2.0 * a.sqrt() * alpha;
    let (b, d) = match shape {
        Shape::HighPass => (
            [(1.0 + cos) / 2.0, -(1.0 + cos), (1.0 + cos) / 2.0],
            [1.0 + alpha, -2.0 * cos, 1.0 - alpha],
        ),
        Shape::LowPass => (
            [(1.0 - cos) / 2.0, 1.0 - cos, (1.0 - cos) / 2.0],
            [1.0 + alpha, -2.0 * cos, 1.0 - alpha],
        ),
        Shape::Peak => (
            [1.0 + alpha * a, -2.0 * cos, 1.0 - alpha * a],
            [1.0 + alpha / a, -2.0 * cos, 1.0 - alpha / a],
        ),
        Shape::LowShelf => (
            [
                a * ((a + 1.0) - (a - 1.0) * cos + shelf),
                2.0 * a * ((a - 1.0) - (a + 1.0) * cos),
                a * ((a + 1.0) - (a - 1.0) * cos - shelf),
            ],
            [
                (a + 1.0) + (a - 1.0) * cos + shelf,
                -2.0 * ((a - 1.0) + (a + 1.0) * cos),
                (a + 1.0) + (a - 1.0) * cos - shelf,
            ],
        ),
        Shape::HighShelf => (
            [
                a * ((a + 1.0) + (a - 1.0) * cos + shelf),
                -2.0 * a * ((a - 1.0) + (a + 1.0) * cos),
                a * ((a + 1.0) + (a - 1.0) * cos - shelf),
            ],
            [
                (a + 1.0) - (a - 1.0) * cos + shelf,
                2.0 * ((a - 1.0) - (a + 1.0) * cos),
                (a + 1.0) - (a - 1.0) * cos - shelf,
            ],
        ),
    };
    Biquad::new(b.map(|x| x / d[0]), [d[1] / d[0], d[2] / d[0]])
}

fn filter(channel: &mut [f32], shape: Shape, hz: f64, q: f64, gain: f64) {
    let mut f = biquad(shape, hz, q, gain);
    for s in channel {
        *s = f.run(f64::from(*s)) as f32;
    }
}

fn equalize(audio: &mut Audio, bands: &[(Shape, f64, f64)]) {
    for channel in [&mut audio.left, &mut audio.right] {
        for &(shape, hz, gain) in bands {
            filter(channel, shape, hz, 0.707, gain);
        }
    }
}

fn peak(audio: &Audio) -> f32 {
    audio
        .left
        .iter()
        .chain(&audio.right)
        .fold(0.0f32, |m, s| m.max(s.abs()))
}

fn energy(audio: &Audio) -> f64 {
    audio
        .left
        .iter()
        .chain(&audio.right)
        .map(|&s| f64::from(s) * f64::from(s))
        .sum()
}

/// Stereo-linked compressor with a threshold relative to the signal's peak.
fn compress(audio: &mut Audio, below_peak: f32, ratio: f32, attack: f64, release: f64) {
    let threshold = peak(audio) * below_peak;
    if threshold <= 0.0 {
        return;
    }
    let attack = (-1.0 / (attack * SR)).exp() as f32;
    let release = (-1.0 / (release * SR)).exp() as f32;
    let slope = 1.0 - 1.0 / ratio;
    let mut level = 0.0f32;
    for (l, r) in audio.left.iter_mut().zip(&mut audio.right) {
        let input = l.abs().max(r.abs());
        let speed = if input > level { attack } else { release };
        level = input + speed * (level - input);
        if level > threshold {
            let gain = (threshold / level).powf(slope);
            *l *= gain;
            *r *= gain;
        }
    }
}

/// Soft, slightly uneven saturation that adds harmonics without changing the peak.
fn warm(audio: &mut Audio, drive: f32) {
    let top = peak(audio);
    if top <= 1e-6 {
        return;
    }
    let bias = 0.08f32;
    let offset = (drive * bias).tanh();
    let norm = top / ((drive * (1.0 + bias)).tanh() - offset);
    for s in audio.left.iter_mut().chain(&mut audio.right) {
        *s = ((drive * (*s / top + bias)).tanh() - offset) * norm;
    }
}

/// Two drifting copies, one per side, like the part was played again.
fn double(audio: &mut Audio) {
    for (channel, base, rate) in [
        (&mut audio.left, 0.011, 0.31),
        (&mut audio.right, 0.017, 0.23),
    ] {
        let source = channel.clone();
        for (n, s) in channel.iter_mut().enumerate() {
            let drift = (std::f64::consts::TAU * rate * n as f64 / SR).sin();
            let back = SR * (base + 0.0012 * drift);
            let at = n as f64 - back;
            if at >= 0.0 {
                let i = at as usize;
                let fraction = (at - i as f64) as f32;
                let copy = source[i] + (source[i + 1] - source[i]) * fraction;
                *s = (*s + copy * 0.25) * 0.85;
            }
        }
    }
}

/// Channel strip for one track: carve its place in the mix, then even it out.
pub(crate) fn mix_track(quality: Quality, instrument: &Instrument, hz: f64, bus: &mut Audio) {
    if !quality.studio() {
        return;
    }
    let before = energy(bus);
    if before <= 0.0 {
        return;
    }
    let drum = instrument.wave == Wave::Drum;
    let noise = matches!(instrument.wave, Wave::Noise | Wave::Pink | Wave::Brown);
    let bass = !drum && !noise && hz < 130.0;
    if drum {
        equalize(
            bus,
            &[
                (Shape::LowShelf, 90.0, 2.5),
                (Shape::Peak, 420.0, -2.5),
                (Shape::HighShelf, 7_000.0, 2.5),
            ],
        );
        compress(bus, 0.35, 3.0, 0.012, 0.09);
        transients(bus, 0.5);
    } else if bass {
        equalize(
            bus,
            &[
                (Shape::LowShelf, 85.0, 2.0),
                (Shape::Peak, 320.0, -2.5),
                (Shape::Peak, 1_400.0, 1.5),
            ],
        );
        compress(bus, 0.3, 3.5, 0.015, 0.12);
    } else {
        equalize(
            bus,
            &[
                (Shape::HighPass, 110.0, 0.0),
                (Shape::Peak, 340.0, -2.0),
                (Shape::Peak, 3_200.0, 1.5),
                (Shape::HighShelf, 9_500.0, 2.0),
            ],
        );
        compress(bus, 0.4, 2.0, 0.02, 0.18);
    }
    warm(bus, if quality == Quality::Epic { 1.3 } else { 0.8 });
    if !drum && !noise && instrument.sustain <= 0.3 {
        transients(bus, 0.35);
    }
    let pitched = !drum && !bass && !noise && instrument.sustain > 0.3;
    if quality == Quality::Epic && pitched {
        double(bus);
    }
    // The strip shapes tone and dynamics; the track keeps its level.
    let after = energy(bus);
    if after > 0.0 {
        let gain = (before / after).sqrt() as f32;
        bus.left
            .iter_mut()
            .chain(&mut bus.right)
            .for_each(|s| *s *= gain);
    }
}

/// Adds the reverb without its mud and hiss, ducked while the sound itself plays.
pub(crate) fn add_reverb(audio: &mut Audio, mut wet: Audio) {
    equalize(
        &mut wet,
        &[
            (Shape::HighPass, 280.0, 0.0),
            (Shape::LowPass, 7_500.0, 0.0),
        ],
    );
    let top = peak(audio).max(1e-6);
    let release = (-1.0 / (0.16 * SR)).exp() as f32;
    let mut level = 0.0f32;
    for i in 0..audio.len() {
        level = audio.left[i]
            .abs()
            .max(audio.right[i].abs())
            .max(level * release);
        let duck = 1.0 / (1.0 + 2.5 * level / top);
        audio.left[i] += wet.left[i] * duck;
        audio.right[i] += wet.right[i] * duck;
    }
}

/// Sharpens the start of each hit and pluck so detail stands out.
fn transients(audio: &mut Audio, amount: f32) {
    let step = |seconds: f64| (-1.0 / (seconds * SR)).exp() as f32;
    let (fast_up, fast_down) = (step(0.0005), step(0.03));
    let (slow_up, slow_down) = (step(0.025), step(0.12));
    let (mut fast, mut slow) = (0.0f32, 0.0f32);
    for (l, r) in audio.left.iter_mut().zip(&mut audio.right) {
        let input = l.abs().max(r.abs());
        fast = input + if input > fast { fast_up } else { fast_down } * (fast - input);
        slow = input + if input > slow { slow_up } else { slow_down } * (slow - input);
        let gain = 1.0 + amount * ((fast - slow) / (slow + 1e-4)).clamp(0.0, 1.0);
        *l *= gain;
        *r *= gain;
    }
}

/// Adds fresh upper harmonics, for sparkle that equalizing alone cannot give.
fn excite(audio: &mut Audio, amount: f32) {
    let top = peak(audio);
    if top <= 1e-6 {
        return;
    }
    for channel in [&mut audio.left, &mut audio.right] {
        let mut upper = channel.clone();
        filter(&mut upper, Shape::HighPass, 3_200.0, 0.707, 0.0);
        for s in &mut upper {
            *s = (4.0 * *s / top).tanh() * top * 0.25;
        }
        filter(&mut upper, Shape::HighPass, 6_000.0, 0.707, 0.0);
        for (s, u) in channel.iter_mut().zip(upper) {
            *s += u * amount;
        }
    }
}

/// Compresses lows, mids and highs on their own, so a kick does not duck the air.
fn multiband(audio: &mut Audio, ratio: f32) {
    let split = |from: &Audio, shape: Shape, hz: f64| {
        let mut band = from.clone();
        for channel in [&mut band.left, &mut band.right] {
            filter(channel, shape, hz, 0.5, 0.0);
        }
        band
    };
    let low = split(audio, Shape::LowPass, 180.0);
    let high = split(audio, Shape::HighPass, 3_800.0);
    let mut mid = audio.clone();
    for (channel, (l, h)) in [
        (&mut mid.left, (&low.left, &high.left)),
        (&mut mid.right, (&low.right, &high.right)),
    ] {
        for (s, (l, h)) in channel.iter_mut().zip(l.iter().zip(h)) {
            *s -= l + h;
        }
    }
    let mut bands = [low, mid, high];
    for (band, (attack, release)) in
        bands
            .iter_mut()
            .zip([(0.03, 0.2), (0.015, 0.15), (0.005, 0.1)])
    {
        compress(band, 0.35, ratio, attack, release);
    }
    for i in 0..audio.len() {
        audio.left[i] = bands.iter().map(|b| b.left[i]).sum();
        audio.right[i] = bands.iter().map(|b| b.right[i]).sum();
    }
}

/// Scales the stereo difference above `keep` Hz; below it the sound is mono.
fn width(audio: &mut Audio, amount: f32, keep: f64) {
    let mut side: Vec<f32> = audio
        .left
        .iter()
        .zip(&audio.right)
        .map(|(l, r)| (l - r) * 0.5)
        .collect();
    filter(&mut side, Shape::HighPass, keep, 0.707, 0.0);
    for ((l, r), s) in audio.left.iter_mut().zip(&mut audio.right).zip(side) {
        let mid = (*l + *r) * 0.5;
        *l = mid + s * amount;
        *r = mid - s * amount;
    }
}

/// How far an effect without a loudness target is driven into the limiter.
pub(crate) fn punch(quality: Quality) -> f32 {
    match quality {
        Quality::Epic => 2.3,
        Quality::High => 1.8,
        _ => 1.0,
    }
}

/// The mastering stage, before the final loudness and limiting.
pub(crate) fn polish(quality: Quality, audio: &mut Audio) {
    match quality {
        Quality::Epic => {
            equalize(
                audio,
                &[
                    (Shape::HighPass, 28.0, 0.0),
                    (Shape::LowShelf, 95.0, 2.0),
                    (Shape::Peak, 300.0, -2.5),
                    (Shape::Peak, 2_800.0, 0.8),
                    (Shape::HighShelf, 10_000.0, 2.5),
                ],
            );
            multiband(audio, 1.8);
            transients(audio, 0.3);
            excite(audio, 0.5);
            warm(audio, 1.1);
            width(audio, 1.45, 120.0);
        }
        Quality::High => {
            equalize(
                audio,
                &[
                    (Shape::HighPass, 28.0, 0.0),
                    (Shape::LowShelf, 95.0, 1.0),
                    (Shape::HighShelf, 10_000.0, 1.5),
                ],
            );
            multiband(audio, 1.6);
            excite(audio, 0.25);
            width(audio, 1.1, 150.0);
        }
        Quality::Medium => {}
        Quality::Low => {
            equalize(
                audio,
                &[
                    (Shape::HighPass, 130.0, 0.0),
                    (Shape::LowPass, 5_500.0, 0.0),
                    (Shape::Peak, 1_200.0, 2.5),
                ],
            );
            width(audio, 0.2, 150.0);
        }
        Quality::Retro => width(audio, 0.0, 150.0),
    }
}

/// The limits of old converters, applied to the finished sound.
pub(crate) fn degrade(quality: Quality, audio: &mut Audio) {
    let (hold, steps) = match quality {
        Quality::Low => (2, 512.0),
        Quality::Retro => (3, 24.0),
        _ => return,
    };
    let top = peak(audio);
    if top <= 1e-6 {
        return;
    }
    for channel in [&mut audio.left, &mut audio.right] {
        for run in channel.chunks_mut(hold) {
            let value = (run[0] / top * steps).round() / steps * top;
            run.fill(value);
        }
    }
}
