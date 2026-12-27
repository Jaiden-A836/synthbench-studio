//! Renders a score to stereo samples. The same score always gives the same audio.

use std::f64::consts::{FRAC_PI_4, TAU};

use anyhow::Result;

use crate::fx;
use crate::score::{Filter, FilterKind, Instrument, Note, Score, Wave};

pub const RATE: u32 = 44_100;
const SR: f64 = RATE as f64;

/// Stereo samples at [`RATE`], in -1 to 1.
#[derive(Debug, Clone, PartialEq)]
pub struct Audio {
    pub left: Vec<f32>,
    pub right: Vec<f32>,
}

impl Audio {
    pub fn seconds(&self) -> f64 {
        self.left.len() as f64 / SR
    }
}

/// Gain at time `t` of a note held for `gate` seconds.
fn envelope(i: &Instrument, t: f64, gate: f64) -> f64 {
    let held = |t: f64| {
        if t < i.attack {
            t / i.attack
        } else if t < i.attack + i.decay {
            1.0 - (1.0 - i.sustain) * (t - i.attack) / i.decay
        } else {
            i.sustain
        }
    };
    if t < gate {
        held(t)
    } else if i.release > 0.0 {
        held(gate) * (1.0 - (t - gate) / i.release).max(0.0)
    } else {
        0.0
    }
}

/// Smooths the jump of a square or saw wave to reduce aliasing (PolyBLEP).
fn blep(phase: f64, step: f64) -> f64 {
    if phase < step {
        let x = phase / step;
        x + x - x * x - 1.0
    } else if phase > 1.0 - step {
        let x = (phase - 1.0) / step;
        x * x + x + x + 1.0
    } else {
        0.0
    }
}

fn oscillator(i: &Instrument, phase: f64, step: f64, rng: &mut fastrand::Rng) -> f64 {
    let p = phase.rem_euclid(1.0);
    let step = step.abs().clamp(1e-9, 0.5);
    match i.wave {
        Wave::Sine => (TAU * p).sin(),
        Wave::Square => {
            let naive = if p < i.duty { 1.0 } else { -1.0 };
            naive + blep(p, step) - blep((p + 1.0 - i.duty).rem_euclid(1.0), step)
        }
        Wave::Saw => 2.0 * p - 1.0 - blep(p, step),
        Wave::Triangle => 2.0 * (2.0 * p - 1.0).abs() - 1.0,
        Wave::Noise => rng.f64() * 2.0 - 1.0,
    }
}

/// State-variable filter that stays stable while the cutoff moves.
#[derive(Default)]
struct Svf {
    ic1: f64,
    ic2: f64,
    g: f64,
}

impl Svf {
    fn run(&mut self, filter: &Filter, input: f64) -> f64 {
        let k = 1.0 / filter.q;
        let a1 = 1.0 / (1.0 + self.g * (self.g + k));
        let a2 = self.g * a1;
        let v3 = input - self.ic2;
        let v1 = a1 * self.ic1 + a2 * v3;
        let v2 = self.ic2 + a2 * self.ic1 + self.g * a2 * v3;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        match filter.kind {
            FilterKind::Low => v2,
            FilterKind::Band => v1,
            FilterKind::High => input - k * v1 - v2,
        }
    }
}

/// Adds one note to `out`, starting at sample `at`.
fn voice(i: &Instrument, hz: f64, gate: f64, level: f64, seed: u64, out: &mut [f32], at: usize) {
    let mut rng = fastrand::Rng::with_seed(seed);
    let len = ((gate + i.release) * SR) as usize;
    let detune = 2f64.powf(i.detune / 1200.0);
    let (mut phase, mut second, mut modulator) = (0.0f64, 0.0f64, 0.0f64);
    let mut svf = Svf::default();
    let end = out.len().min(at.saturating_add(len));
    for (n, sample) in out[at.min(end)..end].iter_mut().enumerate() {
        let t = n as f64 / SR;
        let progress = n as f64 / len.max(1) as f64;
        let mut semitones = i.slide * progress;
        if i.vibrato_depth > 0.0 {
            semitones += i.vibrato_depth * (TAU * i.vibrato_rate * t).sin();
        }
        let freq = (hz * 2f64.powf(semitones / 12.0)).min(SR / 2.0);
        let step = freq / SR;
        phase += step;
        let mut offset = 0.0;
        if i.fm_depth > 0.0 {
            modulator += step * i.fm_ratio;
            offset = i.fm_depth * (TAU * modulator).sin() / TAU;
        }
        let mut s = oscillator(i, phase + offset, step, &mut rng);
        if i.detune > 0.0 {
            second += step * detune;
            s = 0.5 * (s + oscillator(i, second + offset, step * detune, &mut rng));
        }
        if i.noise > 0.0 {
            s += (rng.f64() * 2.0 - 1.0 - s) * i.noise;
        }
        if let Some(f) = &i.filter {
            if n % 16 == 0 {
                let octaves = f.sweep * progress + f.lfo_depth * (TAU * f.lfo_rate * t).sin();
                let cutoff = (f.cutoff * 2f64.powf(octaves)).clamp(10.0, SR * 0.45);
                svf.g = (std::f64::consts::PI * cutoff / SR).tan();
            }
            s = svf.run(f, s);
        }
        if i.drive > 1.0 {
            s = (s * i.drive).tanh() / i.drive.tanh();
        }
        if i.crush > 0 {
            let steps = f64::from(1u32 << (i.crush - 1));
            s = (s * steps).round() / steps;
        }
        if i.tremolo_depth > 0.0 {
            s *= 1.0 - i.tremolo_depth * (0.5 - 0.5 * (TAU * i.tremolo_rate * t).cos());
        }
        // A few milliseconds of fade keeps abrupt notes from clicking.
        let fade = ((len - n) as f64 / 96.0).min(1.0);
        *sample += (s * envelope(i, t, gate) * level * fade) as f32;
    }
}

struct Placed<'a> {
    track: usize,
    note: &'a Note,
    at: f64,
}

/// Renders the whole score, with its effects, normalized to `score.peak`.
pub fn render(score: &Score) -> Result<Audio> {
    let parsed = score.parse()?;
    let spb = 60.0 / score.bpm;
    let mut placed = Vec::new();
    let mut length = 0.0f64;
    for (index, (track, notes)) in score.tracks.iter().zip(&parsed).enumerate() {
        if notes.is_empty() {
            continue;
        }
        let mut beat = track.start;
        for _ in 0..track.repeat {
            for note in notes {
                if !note.pitches.is_empty() {
                    let at = beat * spb;
                    length = length.max(at + note.beats * spb + track.instrument.release);
                    placed.push(Placed {
                        track: index,
                        note,
                        at,
                    });
                }
                beat += note.beats;
            }
        }
        length = length.max(beat * spb);
    }
    length += fx::tail_seconds(score);

    let samples = (length * SR).ceil() as usize;
    let mut left = vec![0.0f32; samples];
    let mut right = vec![0.0f32; samples];
    let mut mono = vec![0.0f32; samples];
    for (index, track) in score.tracks.iter().enumerate() {
        mono.fill(0.0);
        for (n, p) in placed.iter().enumerate().filter(|(_, p)| p.track == index) {
            let level = p.note.velocity / (p.note.pitches.len() as f64).sqrt();
            for (k, &hz) in p.note.pitches.iter().enumerate() {
                voice(
                    &track.instrument,
                    hz,
                    p.note.beats * spb,
                    level,
                    (n as u64) << 8 | k as u64,
                    &mut mono,
                    (p.at * SR) as usize,
                );
            }
        }
        // Equal-power panning.
        let angle = (track.pan + 1.0) * FRAC_PI_4;
        let (l, r) = (angle.cos() * track.gain, angle.sin() * track.gain);
        for (i, &s) in mono.iter().enumerate() {
            left[i] += s * l as f32;
            right[i] += s * r as f32;
        }
    }
    let mut audio = Audio { left, right };
    fx::master(score, &mut audio);
    Ok(audio)
}
