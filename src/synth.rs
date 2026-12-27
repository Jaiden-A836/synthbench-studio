//! Renders a patch to mono samples and computes the spectrum shown in the studio.

use std::f64::consts::TAU;

use crate::patch::{Patch, Waveform};

pub const RATE: u32 = 44_100;
pub const BANDS: usize = 64;
const NOISE_SEED: u64 = 42;
const FFT_SIZE: usize = 2048;

/// ADSR gain for every sample. The release always owns the end of the sound,
/// even when attack and decay are longer than the whole patch.
pub fn envelope(p: &Patch, n: usize) -> Vec<f64> {
    let samples = |s: f64| (s * f64::from(RATE)) as usize;
    let (attack, decay) = (samples(p.attack), samples(p.decay));
    let release = samples(p.release).min(n);
    let release_at = n - release;
    let held = |i: usize| {
        if i < attack {
            i as f64 / attack as f64
        } else if i < attack + decay {
            1.0 - (1.0 - p.sustain) * (i - attack) as f64 / decay as f64
        } else {
            p.sustain
        }
    };
    (0..n)
        .map(|i| {
            if i < release_at {
                held(i)
            } else {
                let left = (n - 1 - i) as f64 / (release.max(2) - 1) as f64;
                held(release_at) * left
            }
        })
        .collect()
}

pub fn render(p: &Patch) -> Vec<f32> {
    let sr = f64::from(RATE);
    let n = ((sr * p.duration) as usize).max(64);
    let env = envelope(p, n);
    let mut rng = fastrand::Rng::with_seed(NOISE_SEED);
    let mut white = move || rng.f64() * 2.0 - 1.0;
    let ratio = p.freq_end.max(1.0) / p.freq_start.max(1.0);
    let alpha = p.lp_cutoff.powi(2).clamp(0.02, 1.0);
    let (mut phase, mut low) = (0.0f64, 0.0f64);

    (0..n)
        .map(|i| {
            let t = i as f64 / sr;
            let mut freq = p.freq_start * ratio.powf(i as f64 / (n - 1) as f64);
            if p.fm_depth > 0.001 && p.fm_freq > 0.1 {
                freq *= 1.0 + p.fm_depth * (TAU * p.fm_freq * t).sin();
            }
            phase += freq / sr;
            let frac = phase.rem_euclid(1.0);
            let mut s = match p.waveform {
                Waveform::Sine => (TAU * phase).sin(),
                Waveform::Square => (TAU * phase).sin().signum(),
                Waveform::Sawtooth => 2.0 * frac - 1.0,
                Waveform::Triangle => 2.0 * (2.0 * frac - 1.0).abs() - 1.0,
                Waveform::Noise => white(),
            };
            if p.noise_mix > 0.001 && p.waveform != Waveform::Noise {
                s = s * (1.0 - p.noise_mix) + white() * p.noise_mix;
            }
            s *= env[i];
            if alpha < 0.99 {
                low += alpha * (s - low);
                s = low;
            }
            if p.drive > 1.01 {
                s = (s * p.drive).tanh() / p.drive.tanh();
            }
            // The filter can still be ringing at the last sample.
            let tail = ((n - 1 - i) as f64 / 64.0).min(1.0);
            (s * p.volume * tail).clamp(-1.0, 1.0) as f32
        })
        .collect()
}

fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let angle = -TAU / len as f64;
        for start in (0..n).step_by(len) {
            for k in 0..len / 2 {
                let (s, c) = (angle * k as f64).sin_cos();
                let (a, b) = (start + k, start + k + len / 2);
                let tr = re[b] * c - im[b] * s;
                let ti = re[b] * s + im[b] * c;
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
            }
        }
        len <<= 1;
    }
}

/// Magnitudes of the opening of the sound in 64 bands up to about 11 kHz, scaled to 0..1.
pub fn spectrum(signal: &[f32]) -> [f32; BANDS] {
    let len = signal.len().min(FFT_SIZE);
    let mut re = vec![0.0; FFT_SIZE];
    let mut im = vec![0.0; FFT_SIZE];
    for (i, s) in signal.iter().take(len).enumerate() {
        re[i] = f64::from(*s) * 0.5 * (1.0 - (TAU * i as f64 / len as f64).cos());
    }
    fft(&mut re, &mut im);
    let per_band = FFT_SIZE / 4 / BANDS;
    let mut bands = [0.0f32; BANDS];
    for (band, out) in bands.iter_mut().enumerate() {
        let start = band * per_band;
        let sum: f64 = (start..start + per_band).map(|i| re[i].hypot(im[i])).sum();
        *out = (sum / per_band as f64) as f32;
    }
    let top = bands.iter().fold(0.0f32, |m, b| m.max(*b));
    if top > 1e-5 {
        bands.iter_mut().for_each(|b| *b /= top);
    }
    bands
}
