//! Renders a score to stereo samples. The same score always gives the same audio.

use std::f64::consts::{FRAC_PI_4, TAU};

use anyhow::Result;

use crate::dsp::{saw, square, triangle, Noise, Partial, Svf, SR};
use crate::fx;
use crate::quality::{self, Quality};
use crate::score::{Body, Drum, FilterKind, Instrument, Material, Note, Score, Vowel, Wave};

pub const RATE: u32 = 44_100;

/// Stereo samples at [`RATE`], in -1 to 1.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Audio {
    pub left: Vec<f32>,
    pub right: Vec<f32>,
}

impl Audio {
    pub fn silence(samples: usize) -> Self {
        Self {
            left: vec![0.0; samples],
            right: vec![0.0; samples],
        }
    }

    pub fn len(&self) -> usize {
        self.left.len()
    }

    pub fn is_empty(&self) -> bool {
        self.left.is_empty()
    }

    pub fn seconds(&self) -> f64 {
        self.len() as f64 / SR
    }
}

/// Envelope of a note held for `gate` seconds; the release falls away quickly first.
fn envelope(i: &Instrument, t: f64, gate: f64) -> f64 {
    let held = |t: f64| {
        if t < i.attack {
            t / i.attack
        } else if t < i.attack + i.decay {
            let left = 1.0 - (t - i.attack) / i.decay;
            i.sustain + (1.0 - i.sustain) * left * left
        } else {
            i.sustain
        }
    };
    if t < gate {
        held(t)
    } else if i.release > 0.0 {
        let left = (1.0 - (t - gate) / i.release).max(0.0);
        held(gate) * left * left
    } else {
        0.0
    }
}

struct Event {
    hz: f64,
    gate: f64,
    level: f64,
    seed: u64,
}

/// Partial ratios, amplitudes and relative ring times.
fn partials(material: Material) -> &'static [(f64, f64, f64)] {
    match material {
        Material::Piano => &[],
        Material::Marimba => &[(1.0, 1.0, 1.0), (3.93, 0.3, 0.22), (9.2, 0.1, 0.08)],
        Material::Vibraphone => &[(1.0, 1.0, 1.0), (3.99, 0.22, 0.45), (10.1, 0.07, 0.18)],
        Material::Bell => &[
            (0.5, 0.45, 1.3),
            (1.0, 1.0, 1.0),
            (1.19, 0.55, 0.8),
            (1.5, 0.3, 0.6),
            (2.0, 0.65, 0.5),
            (2.67, 0.32, 0.35),
            (3.01, 0.28, 0.3),
            (4.1, 0.18, 0.2),
            (5.43, 0.1, 0.14),
        ],
        Material::Glass => &[
            (1.0, 1.0, 1.0),
            (2.32, 0.5, 0.6),
            (4.25, 0.3, 0.4),
            (6.63, 0.16, 0.25),
            (9.38, 0.08, 0.15),
        ],
        Material::Kalimba => &[(1.0, 1.0, 1.0), (5.95, 0.22, 0.12), (14.2, 0.06, 0.05)],
        Material::Wood => &[(1.0, 1.0, 1.0), (2.57, 0.55, 0.5), (4.7, 0.28, 0.3)],
        Material::Metal => &[
            (1.0, 1.0, 1.0),
            (1.59, 0.75, 0.9),
            (2.14, 0.55, 0.8),
            (2.3, 0.45, 0.7),
            (2.65, 0.4, 0.6),
            (2.92, 0.28, 0.5),
            (3.6, 0.22, 0.4),
            (4.15, 0.18, 0.35),
        ],
        Material::Organ => &[
            (0.5, 0.45, 1.0),
            (1.0, 1.0, 1.0),
            (1.5, 0.3, 1.0),
            (2.0, 0.55, 1.0),
            (3.0, 0.3, 1.0),
            (4.0, 0.25, 1.0),
            (6.0, 0.1, 1.0),
            (8.0, 0.14, 1.0),
        ],
        Material::Drawbar => &[
            (0.5, 0.7, 1.0),
            (1.0, 1.0, 1.0),
            (1.5, 0.6, 1.0),
            (2.0, 0.35, 1.0),
            (4.0, 0.2, 1.0),
            (5.0, 0.15, 1.0),
            (6.0, 0.2, 1.0),
            (8.0, 0.3, 1.0),
        ],
        Material::Bar => &[
            (1.0, 1.0, 1.0),
            (2.76, 0.5, 0.45),
            (5.4, 0.25, 0.2),
            (8.93, 0.1, 0.1),
        ],
        Material::Bowl => &[
            (1.0, 1.0, 1.0),
            (1.004, 0.8, 1.0),
            (2.71, 0.5, 0.7),
            (5.12, 0.22, 0.4),
        ],
        Material::Tube => &[
            (1.0, 1.0, 1.0),
            (3.0, 0.45, 0.6),
            (5.0, 0.2, 0.35),
            (7.0, 0.1, 0.2),
        ],
        Material::Chime => &[
            (1.0, 1.0, 1.0),
            (2.76, 0.6, 0.8),
            (5.4, 0.35, 0.5),
            (8.9, 0.18, 0.3),
        ],
        Material::Steelpan => &[
            (1.0, 1.0, 1.0),
            (2.0, 0.6, 0.7),
            (3.0, 0.22, 0.4),
            (4.2, 0.1, 0.25),
        ],
    }
}

fn resonator(i: &Instrument, hz: f64, quality: Quality, level: f64) -> Vec<Partial> {
    let tilt = 0.4 + 1.2 * i.bright;
    if i.material == Material::Piano {
        // Stiff strings are slightly sharp above the fundamental, and two
        // strings tuned apart give the slow beating of a real unison.
        let ring = i.decay.max(0.05) * (220.0 / hz).sqrt().clamp(0.4, 2.0);
        let mut out = Vec::new();
        let concert = quality == Quality::Epic && i.body == Body::Piano;
        let tilt = if concert {
            tilt + 0.45 * (level.clamp(0., 1.) - 0.75)
        } else {
            tilt
        };
        for n in 1..=if concert { 30 } else { 18 } {
            let n = f64::from(n);
            let freq = n * hz * (1.0 + 0.00035 * n * n).sqrt();
            if freq > SR * 0.45 {
                break;
            }
            let amp = 0.45 / n.powf(2.3 - tilt) * (PIANO_STRIKE * n).sin().abs().max(0.1);
            let t60 = ring / (1.0 + 0.28 * (n - 1.0));
            out.push(Partial::new(freq, amp, t60));
            if concert && n <= 10.0 && hz >= 160.0 {
                out.push(Partial::new(freq * 0.9991, amp * 0.35, t60 * 1.15));
            }
            if n <= 8.0 {
                out.push(Partial::new(freq * 1.0017, amp * 0.6, t60 * 1.4));
            }
        }
        return out;
    }
    let sustained = matches!(i.material, Material::Organ | Material::Drawbar);
    partials(i.material)
        .iter()
        .enumerate()
        .filter(|(_, (ratio, _, _))| hz * ratio < SR * 0.45)
        .map(|(n, &(ratio, amp, ring))| {
            let amp = if n == 0 { amp } else { amp * tilt };
            let t60 = if sustained {
                f64::INFINITY
            } else {
                i.decay.max(0.02) * ring
            };
            Partial::new(hz * ratio, amp * 0.45, t60)
        })
        .collect()
}

/// Strike position of the piano hammer, as a fraction of the string in radians.
const PIANO_STRIKE: f64 = 0.39;

/// Karplus-Strong string with an all-pass for exact tuning.
struct StringLoop {
    line: Vec<f64>,
    at: usize,
    previous: f64,
    all_in: f64,
    all_out: f64,
    coefficient: f64,
    gain: f64,
    stretch: f64,
}

impl StringLoop {
    fn new(i: &Instrument, hz: f64, noise: &mut Noise, quality: Quality) -> Self {
        let delay = SR / hz.clamp(20.0, SR / 8.0) - 0.5;
        let length = (delay - 0.1).floor().max(2.0);
        let fraction = delay - length;
        let mut low = 0.0;
        let soft = 0.15 + 0.85 * i.bright;
        let burst: Vec<f64> = (0..length as usize)
            .map(|_| {
                low += soft * (noise.white() - low);
                low
            })
            .collect();
        // Plucking away from the middle removes some harmonics.
        let position = if quality == Quality::Epic && i.body != Body::None {
            0.2 + 0.07 * noise.white()
        } else {
            0.18
        };
        let pick = (length * position) as usize + 1;
        let line = (0..burst.len())
            .map(|n| burst[n] - 0.8 * burst[(n + pick) % burst.len()])
            .collect();
        Self {
            line,
            at: 0,
            previous: 0.0,
            all_in: 0.0,
            all_out: 0.0,
            coefficient: (1.0 - fraction) / (1.0 + fraction),
            gain: 0.001f64.powf(1.0 / (hz * i.decay.max(0.05))),
            stretch: 0.5,
        }
    }

    fn next_sample(&mut self) -> f64 {
        let y = self.line[self.at];
        let damped = self.gain * ((1.0 - self.stretch) * y + self.stretch * self.previous);
        self.previous = y;
        let tuned = self.coefficient * (damped - self.all_out) + self.all_in;
        self.all_in = damped;
        self.all_out = tuned;
        self.line[self.at] = tuned;
        self.at = (self.at + 1) % self.line.len();
        y
    }
}

/// One drum hit; returns samples until it has died away.
fn drum(i: &Instrument, e: &Event) -> impl FnMut(f64) -> f64 {
    const METAL: [f64; 6] = [205.3, 304.4, 369.6, 522.7, 540.0, 800.0];
    let kind = i.drum;
    let decay = i.decay.max(0.005);
    let hz = e.hz;
    let bright = i.bright;
    let mut noise = Noise::new(e.seed);
    let (mut phase, mut second) = (0.0f64, 0.0f64);
    let mut metal = [0.0f64; 6];
    let mut high = Svf::new(
        match kind {
            Drum::Hat | Drum::OpenHat => 6500.0 + 3000.0 * bright,
            Drum::Cymbal => 3500.0 + 2000.0 * bright,
            Drum::Ride => 4500.0 + 1500.0 * bright,
            Drum::China => 2500.0 + 1500.0 * bright,
            Drum::Splash => 5000.0 + 2000.0 * bright,
            Drum::Triangle => 3500.0,
            Drum::Anvil => 900.0,
            _ => 1500.0,
        },
        0.7,
    );
    let mut band = Svf::new(
        match kind {
            Drum::Clap => 1100.0 + 900.0 * bright,
            Drum::Shaker => 5000.0 + 2000.0 * bright,
            Drum::Snap => 2200.0 + 800.0 * bright,
            Drum::Cabasa => 7000.0 + 2000.0 * bright,
            Drum::Tambourine => 8000.0,
            _ => 3000.0 + 3000.0 * bright,
        },
        1.2,
    );
    let mut low = Svf::new(900.0 + 2500.0 * bright, 0.7);
    move |t: f64| {
        // Falls 60 dB in `seconds`.
        let fall = |seconds: f64| (-6.9 * t / seconds).exp();
        // A pitched skin whose pitch drops by `drop` over `time` seconds.
        let mut skin = |drop: f64, time: f64| {
            phase += hz * (1.0 + drop * (-t / time).exp()) / SR;
            (TAU * phase).sin()
        };
        match kind {
            Drum::Kick => {
                let click = noise.white() * fall(0.006) * bright;
                (1.6 * skin(3.5, 0.028) * fall(decay)).tanh() + 0.3 * click
            }
            Drum::Boom => {
                let body = skin(1.2, 0.06) * fall(decay);
                (1.3 * body).tanh() + 0.05 * noise.white() * fall(0.01)
            }
            Drum::Tom => skin(0.7, 0.05) * fall(decay) + 0.15 * noise.white() * fall(0.03),
            Drum::Conga => skin(0.25, 0.015) * fall(decay) + 0.25 * noise.white() * fall(0.008),
            Drum::Bongo => skin(0.35, 0.01) * fall(decay) + 0.35 * noise.white() * fall(0.006),
            Drum::Timpani => {
                let head = skin(0.08, 0.2);
                second += hz * 1.5 / SR;
                let above = (TAU * second).sin() * fall(decay * 0.6);
                (head * fall(decay) + 0.4 * above + 0.2 * noise.white() * fall(0.02)) * 0.8
            }
            Drum::Taiko => {
                let body = skin(0.9, 0.035) * fall(decay);
                let slap = low.run(FilterKind::Low, noise.white()) * fall(0.09);
                (1.8 * body).tanh() + 0.8 * slap
            }
            Drum::Impact => {
                let body = skin(2.5, 0.09) * fall(decay);
                let crash = low.run(FilterKind::Low, noise.white()) * fall(decay * 0.5);
                (2.2 * (body + crash)).tanh()
            }
            Drum::Snare => {
                let shell = skin(0.5, 0.01);
                second += hz * 1.78 / SR;
                let shell = (shell + 0.6 * (TAU * second).sin()) * fall(decay * 0.5);
                let wires = high.run(FilterKind::High, noise.white()) * fall(decay);
                0.55 * shell + 0.65 * wires
            }
            Drum::Hat
            | Drum::OpenHat
            | Drum::Cymbal
            | Drum::Ride
            | Drum::China
            | Drum::Splash
            | Drum::Triangle
            | Drum::Anvil => {
                let mut sum = 0.0;
                for (p, f) in metal.iter_mut().zip(METAL) {
                    let step = f * hz / 205.3 / SR;
                    *p += step;
                    sum += square(*p, step.min(0.4), 0.5);
                }
                let (hiss, ping) = match kind {
                    Drum::Cymbal | Drum::Splash => (1.6, 0.0),
                    Drum::China => (2.2, 0.0),
                    Drum::Ride => (0.3, 0.35),
                    Drum::Triangle | Drum::Anvil => (0.05, 0.7),
                    _ => (0.5, 0.0),
                };
                second += hz * 14.7 / SR;
                let wash = high.run(FilterKind::High, sum / 4.0 + hiss * noise.white()) * 0.7;
                (wash + ping * (TAU * second).sin()) * fall(decay)
            }
            Drum::Gong => {
                // Partials far from whole multiples bloom after the strike.
                phase += hz / SR;
                second += hz * 1.47 / SR;
                let shimmer = (TAU * second * 1.93 + 2.0 * (TAU * phase).sin()).sin();
                let bloom = 1.0 - (-t / 0.25).exp();
                ((TAU * phase).sin() + 0.6 * (TAU * second).sin() + 0.5 * bloom * shimmer)
                    * fall(decay)
                    * 0.6
            }
            Drum::Clap => {
                // Several hands land a few milliseconds apart.
                let burst = if t < 0.03 {
                    (-(t % 0.01) / 0.003).exp()
                } else {
                    (-6.9 * (t - 0.03) / decay).exp()
                };
                1.6 * band.run(FilterKind::Band, noise.white()) * burst
            }
            Drum::Snap => 2.0 * band.run(FilterKind::Band, noise.white()) * fall(decay),
            Drum::Rim => {
                phase += 1750.0 / SR;
                second += hz / SR;
                ((TAU * phase).sin() * 0.6 + triangle(second) * 0.5) * fall(decay)
            }
            Drum::Cowbell | Drum::Agogo => {
                let ratio = if kind == Drum::Cowbell { 1.48 } else { 2.02 };
                phase += hz / SR;
                second += hz * ratio / SR;
                let tone = square(phase, (hz / SR).min(0.4), 0.5)
                    + square(second, (hz * ratio / SR).min(0.4), 0.5);
                band.run(FilterKind::Band, tone) * fall(decay) * 0.8
            }
            Drum::Clave | Drum::Woodblock => {
                let ratio = if kind == Drum::Clave { 1.0 } else { 2.57 };
                phase += hz / SR;
                second += hz * ratio / SR;
                ((TAU * phase).sin() + 0.4 * (TAU * second).sin()) * fall(decay) * 0.8
            }
            Drum::Shaker | Drum::Cabasa | Drum::Tambourine => {
                let swell = (t / 0.025).min(1.0);
                let jingle = if kind == Drum::Tambourine {
                    phase += 5400.0 / SR;
                    0.25 * (TAU * phase).sin() * (0.5 + 0.5 * (TAU * 31.0 * t).sin())
                } else {
                    0.0
                };
                (1.4 * band.run(FilterKind::Band, noise.white()) * swell + jingle) * fall(decay)
            }
        }
    }
}

/// Resonances stay at the same frequencies across the player's range.
/// The lower mode carries the body, the upper one colours the attack.
struct Acoustic {
    modes: [[Svf; 2]; 2],
    contact: Svf,
    transient: f64,
    decay: f64,
    pressure: f64,
    colour: f64,
    detail: f64,
}

impl Acoustic {
    fn new(body: Body, quality: Quality, event: &Event) -> Option<Self> {
        if !quality.studio() {
            return None;
        }
        let (low, high, attack, seconds, pressure) = match body {
            Body::None => return None,
            Body::Bow => (470., 2750., 0.22, 0.085, 0.04),
            Body::Reed => (850., 2100., 0.16, 0.055, 0.055),
            Body::Air => (1150., 3450., 0.32, 0.075, 0.07),
            Body::Brass => (620., 1550., 0.15, 0.045, 0.035),
            Body::Guitar => (105., 215., 0.14, 0.012, 0.),
            Body::Bass => (82., 245., 0.1, 0.024, 0.),
            Body::Piano => (190., 540., 0.075, 0.018, 0.),
            Body::Wood => (410., 980., 0.09, 0.01, 0.),
        };
        let mut rng = Noise::new(event.seed ^ 0x5a1f);
        let detail = if quality == Quality::Epic { 1.0 } else { 0.55 };
        let touch = (0.5 + event.level).clamp(0.6, 1.5);
        let modes = [Svf::new(low, 3.0), Svf::new(high, 2.1)];
        Some(Self {
            modes: [modes; 2],
            contact: Svf::new((high * 2.0).clamp(1100., 6500.), 1.1),
            transient: attack * touch * (1.0 + 0.2 * rng.white()),
            decay: (-3.0 / (seconds * SR)).exp(),
            pressure,
            colour: touch * (1.0 + 0.08 * rng.white()),
            detail,
        })
    }

    fn play(&mut self, left: &mut f64, right: &mut f64, stereo: bool, noise: &mut Noise) {
        let friction = self.contact.run(FilterKind::Band, noise.white());
        let excitation = (self.transient + self.pressure) * friction;
        self.transient *= self.decay;
        for (sample, modes) in [left, right].into_iter().zip(&mut self.modes) {
            let input = *sample + excitation;
            let chest = modes[0].run(FilterKind::Band, input);
            let edge = modes[1].run(FilterKind::Band, input);
            *sample += self.detail
                * (excitation + 0.65 * chest + self.colour * 0.5 * edge - 0.38 * *sample);
            if !stereo {
                break;
            }
        }
    }
}

/// Relative strengths at steady pressure. A bow contact point suppresses
/// selected overtones, a cylindrical reed favours odd modes, and a flute
/// overblows into the octave. Higher partials enter as pressure builds.
struct Spectrum {
    weights: &'static [f64],
    strength: f64,
}

impl Spectrum {
    fn new(i: &Instrument, quality: Quality, level: f64) -> Option<Self> {
        if quality != Quality::Epic {
            return None;
        }
        let weights: &[f64] = match (i.body, i.wave) {
            (Body::Bow, Wave::Saw) => &[
                0.54, 0.32, 0.19, 0.12, 0.095, 0.055, 0.01, 0.04, 0.055, 0.058, 0.048, 0.032,
            ],
            (Body::Reed, Wave::Square) if i.duty == 0.5 => {
                &[0.74, 0.03, 0.36, 0.02, 0.17, 0.025, 0.085, 0.015, 0.04]
            }
            (Body::Reed, Wave::Saw | Wave::Square) => {
                &[0.6, 0.42, 0.32, 0.19, 0.09, 0.12, 0.08, 0.035, 0.04]
            }
            (Body::Brass, Wave::Saw | Wave::Triangle) => {
                &[0.55, 0.42, 0.34, 0.28, 0.22, 0.14, 0.105, 0.08, 0.05, 0.035]
            }
            (Body::Air, Wave::Sine | Wave::Triangle) => &[0.83, 0.21, 0.065, 0.03, 0.012],
            _ => return None,
        };
        Some(Self {
            weights,
            strength: (0.35 + level).clamp(0.45, 1.25),
        })
    }

    fn sample(&self, phase: f64, step: f64, pressure: f64) -> f64 {
        // sin(nx) = 2 cos(x) sin((n-1)x) - sin((n-2)x).
        let (mut current, cosine) = (TAU * phase).sin_cos();
        let mut previous = 0.0;
        let mut sum = current * self.weights[0];
        for (index, weight) in self.weights.iter().enumerate().skip(1) {
            let distance = 0.46 - step * (index + 1) as f64;
            if distance <= 0.0 {
                break;
            }
            (previous, current) = (current, 2.0 * cosine * current - previous);
            sum += current * weight * (distance * 20.0).min(1.0) * self.strength * pressure;
        }
        sum
    }
}

/// Adds one note to `out`, starting at sample `at`.
fn voice(i: &Instrument, e: &Event, quality: Quality, out: &mut Audio, at: usize) {
    let gate = if i.wave == Wave::Drum { 0.0 } else { e.gate };
    let len = ((gate + i.tail()) * SR) as usize;
    let end = out.len().min(at.saturating_add(len));
    let start = at.min(end);
    let mut noise = Noise::new(e.seed);
    let spectrum = Spectrum::new(i, quality, e.level);
    let mut acoustic = Acoustic::new(i.body, quality, e);
    let mut contact_noise = Noise::new(e.seed ^ 0xc40b);
    let copies = match i.wave {
        Wave::Sine | Wave::Square | Wave::Saw | Wave::Triangle => i.unison.max(1) as usize,
        _ => 1,
    };
    // Unison voices are spread evenly in pitch and across the stereo field.
    let mut unison: Vec<(f64, f64, f64, f64)> = (0..copies)
        .map(|k| {
            let place = if copies == 1 {
                0.0
            } else {
                2.0 * k as f64 / (copies - 1) as f64 - 1.0
            };
            let ratio = 2f64.powf(place * i.detune * (copies - 1) as f64 / 2400.0);
            let side = if k % 2 == 0 { place } else { -place };
            let angle = (side * i.spread + 1.0) * FRAC_PI_4;
            let phase = if copies == 1 {
                0.0
            } else {
                noise.white().abs()
            };
            (phase, ratio, angle.cos(), angle.sin())
        })
        .collect();
    let normalize = 1.0 / (copies as f64).sqrt();
    let mut modes = (i.wave == Wave::Modal).then(|| resonator(i, e.hz, quality, e.level));
    let mut string = (i.wave == Wave::Pluck).then(|| StringLoop::new(i, e.hz, &mut noise, quality));
    let mut hit = (i.wave == Wave::Drum).then(|| drum(i, e));
    let mut filters = [Svf::default(); 2];
    let mut air = Svf::new((e.hz * 2.0).min(9000.0), 3.0);
    let (mut modulator, mut sub) = (0.0f64, 0.0f64);
    let stereo = copies > 1 && i.spread > 0.0;
    for n in 0..end - start {
        let t = n as f64 / SR;
        let progress = n as f64 / len.max(1) as f64;
        let mut semitones = i.slide * progress;
        if i.vibrato_depth > 0.0 {
            let onset = if i.vibrato_delay > 0.0 {
                (t / i.vibrato_delay).min(1.0)
            } else {
                1.0
            };
            semitones += onset * i.vibrato_depth * (TAU * i.vibrato_rate * t).sin();
        }
        let freq = if semitones == 0.0 {
            e.hz
        } else {
            (e.hz * 2f64.powf(semitones / 12.0)).min(SR * 0.45)
        };
        let step = freq / SR;
        let mut offset = 0.0;
        if i.fm_depth > 0.0 {
            modulator += step * i.fm_ratio;
            let depth = if i.fm_decay > 0.0 {
                i.fm_depth * (0.15 + 0.85 * (-3.0 * t / i.fm_decay).exp())
            } else {
                i.fm_depth
            };
            offset = depth * (TAU * modulator).sin() / TAU;
        }
        let (mut left, mut right) = (0.0, 0.0);
        if let Some(hit) = &mut hit {
            left = hit(t);
            right = left;
        } else {
            let pressure = 0.35 + 0.65 * (t / i.attack.max(0.025)).min(1.0);
            for (phase, ratio, pan_l, pan_r) in &mut unison {
                let step = (step * *ratio).min(0.45);
                *phase += step;
                let p = *phase + offset;
                let s = if let Some(source) = &spectrum {
                    source.sample(p, step, pressure)
                } else {
                    match i.wave {
                        Wave::Sine => (TAU * p).sin(),
                        Wave::Square => square(p, step, i.duty),
                        Wave::Saw => saw(p, step),
                        Wave::Triangle => triangle(p),
                        Wave::Noise => noise.white(),
                        Wave::Pink => noise.pink(),
                        Wave::Brown => noise.brown(),
                        Wave::Pluck => string.as_mut().map_or(0.0, StringLoop::next_sample),
                        Wave::Modal => modes
                            .as_mut()
                            .map_or(0.0, |m| m.iter_mut().map(Partial::next_sample).sum()),
                        Wave::Drum => 0.0,
                    }
                };
                if stereo {
                    left += s * *pan_l * normalize * std::f64::consts::SQRT_2;
                    right += s * *pan_r * normalize * std::f64::consts::SQRT_2;
                } else {
                    left += s * normalize;
                }
            }
            if !stereo {
                right = left;
            }
        }
        if let Some(body) = &mut acoustic {
            body.play(&mut left, &mut right, stereo, &mut contact_noise);
        }
        let mut extra = 0.0;
        if i.sub > 0.0 {
            sub += step * 0.5;
            extra += i.sub * (TAU * sub).sin();
        }
        if i.breath > 0.0 {
            extra += 2.0 * i.breath * air.run(FilterKind::Band, noise.white());
        }
        let hiss = if i.noise > 0.0 { noise.white() } else { 0.0 };
        let tremolo = if i.tremolo_depth > 0.0 {
            1.0 - i.tremolo_depth * (0.5 - 0.5 * (TAU * i.tremolo_rate * t).cos())
        } else {
            1.0
        };
        let env = match i.wave {
            Wave::Drum => 1.0,
            // These decay on their own; the envelope only shapes the ends.
            Wave::Pluck | Wave::Modal
                if !matches!(i.material, Material::Organ | Material::Drawbar) =>
            {
                let attack = if i.attack > 0.0 {
                    (t / i.attack).min(1.0)
                } else {
                    1.0
                };
                let damper = if t > gate && i.release > 0.0 {
                    (1.0 - (t - gate) / i.release).max(0.0).powi(2)
                } else {
                    1.0
                };
                attack * damper
            }
            _ => envelope(i, t, gate),
        };
        // A few milliseconds of fade keeps abrupt notes from clicking.
        let fade = ((len - n) as f64 / 96.0).min(1.0);
        let amp = env * e.level * fade * tremolo;
        let carrier = if i.ring > 0.0 {
            (TAU * freq * i.ring * t).sin()
        } else {
            1.0
        };
        if let Some(f) = &i.filter {
            if n % 16 == 0 {
                let octaves = f.sweep * progress
                    + f.lfo_depth * (TAU * f.lfo_rate * t).sin()
                    + f.env * (-3.0 * t / f.env_decay).exp();
                let cutoff = f.cutoff * 2f64.powf(octaves);
                filters.iter_mut().for_each(|svf| svf.tune(cutoff, f.q));
            }
        }
        for (channel, (s, svf)) in [left, right].into_iter().zip(&mut filters).enumerate() {
            // Mono sources are computed once.
            if channel == 1 && !stereo {
                break;
            }
            let mut s = s + extra;
            if i.noise > 0.0 {
                s += (hiss - s) * i.noise;
            }
            if let Some(f) = &i.filter {
                s = svf.run(f.kind, s);
            }
            s *= carrier;
            if i.fold > 0.0 {
                s = (s * (1.0 + 4.0 * i.fold) * std::f64::consts::FRAC_PI_2).sin();
            }
            if i.drive > 1.0 {
                s = (s * i.drive).tanh() / i.drive.tanh();
            }
            if i.crush > 0 {
                let steps = f64::from(1u32 << (i.crush - 1));
                s = (s * steps).round() / steps;
            }
            let value = (s * amp) as f32;
            if channel == 0 {
                out.left[start + n] += value;
                if !stereo {
                    out.right[start + n] += value;
                }
            } else {
                out.right[start + n] += value;
            }
        }
    }
}

struct Placed<'a> {
    note: &'a Note,
    at: f64,
    velocity: f64,
    seed: u64,
}

/// Places every note in time, applying swing and humanizing.
fn schedule<'a>(score: &Score, parsed: &'a [Vec<Note>]) -> Vec<Vec<Placed<'a>>> {
    let spb = 60.0 / score.bpm;
    score
        .tracks
        .iter()
        .zip(parsed)
        .enumerate()
        .map(|(index, (track, notes))| {
            let mut rng = fastrand::Rng::with_seed(0x5eed ^ index as u64);
            let mut placed = Vec::new();
            if notes.is_empty() {
                return placed;
            }
            let mut beat = track.start;
            for _ in 0..track.repeat {
                for note in notes {
                    if !note.pitches.is_empty() {
                        let off_beat = (beat.fract() - 0.5).abs() < 0.01;
                        let swing = if off_beat { score.swing * 0.5 } else { 0.0 };
                        let drift = score.humanize * 0.012 * (rng.f64() - 0.3);
                        let touch = 1.0 - score.humanize * 0.22 * rng.f64();
                        placed.push(Placed {
                            note,
                            at: ((beat + swing) * spb + drift).max(0.0),
                            velocity: note.velocity * touch,
                            seed: ((index as u64) << 40 | (placed.len() as u64) << 8)
                                ^ (u64::from(score.noise_seed.unwrap_or_default()) << 16),
                        });
                    }
                    beat += note.beats;
                }
            }
            placed
        })
        .collect()
}

/// Renders the whole score, with its effects and loudness.
pub fn render(score: &Score) -> Result<Audio> {
    render_take(score, None)
}

pub(crate) fn render_take(score: &Score, cycle: Option<&crate::loops::Cycle>) -> Result<Audio> {
    let prepared = quality::prepare(score);
    let score = prepared.as_ref();
    let mut parsed = score.parse()?;
    if let Some(cycle) = cycle {
        cycle.vary(&mut parsed);
    }
    let spb = 60.0 / score.bpm;
    let placed = schedule(score, &parsed);
    let mut length = 0.0f64;
    for (track, (notes, placed)) in score.tracks.iter().zip(parsed.iter().zip(&placed)) {
        let beats: f64 = notes.iter().map(|n| n.beats).sum();
        length = length.max((track.start + beats * f64::from(track.repeat)) * spb);
        for p in placed {
            let gate = if track.instrument.wave == Wave::Drum {
                0.0
            } else {
                p.note.beats * spb
            };
            length = length.max(p.at + gate + track.instrument.tail());
        }
    }
    length += fx::tail_seconds(score);

    let samples = (length * SR).ceil() as usize;
    let mut dry = Audio::silence(samples);
    let mut send = Audio::silence(if score.reverb.is_some() { samples } else { 0 });
    let mut bus = Audio::silence(samples);
    for (part, (track, notes)) in score.tracks.iter().zip(&placed).enumerate() {
        if notes.is_empty() {
            continue;
        }
        bus.left.fill(0.0);
        bus.right.fill(0.0);
        for p in notes {
            let level = p.velocity / (p.note.pitches.len() as f64).sqrt();
            for (k, &hz) in p.note.pitches.iter().enumerate() {
                // A sound chip has one voice to spare, so chords are arpeggiated.
                let i = &track.instrument;
                let chord = p.note.pitches.len();
                if score.quality == Quality::Retro && chord > 1 && i.wave != Wave::Drum {
                    let step = 0.03;
                    let steps = (p.note.beats * spb / step).ceil() as usize;
                    for n in (k..steps).step_by(chord) {
                        let event = Event {
                            hz,
                            gate: step,
                            level: p.velocity * 0.8,
                            seed: p.seed | n as u64,
                        };
                        let short = Instrument {
                            release: 0.004,
                            ..i.clone()
                        };
                        voice(
                            &short,
                            &event,
                            score.quality,
                            &mut bus,
                            ((p.at + n as f64 * step) * SR) as usize,
                        );
                    }
                    continue;
                }
                // Spread the pick or hammer attacks inside the written gate.
                let gate = p.note.beats * spb;
                let roll = if chord > 1 && score.quality.studio() {
                    let width: f64 = match i.body {
                        Body::Guitar => 0.027,
                        Body::Wood if i.wave == Wave::Pluck => 0.035,
                        Body::Piano => 0.009,
                        _ => 0.0,
                    };
                    width.min(gate * 0.25) * k as f64 / (chord - 1) as f64 * score.humanize
                } else {
                    0.0
                };
                let onset = ((p.at + roll) * SR) as usize;
                let event = Event {
                    hz,
                    gate: gate - roll,
                    level,
                    seed: p.seed | k as u64,
                };
                voice(i, &event, score.quality, &mut bus, onset);
                if i.layer > 0.0 {
                    let above = Event {
                        hz: (hz * 2f64.powf(i.interval / 12.0)).clamp(10.0, SR * 0.45),
                        level: level * i.layer,
                        seed: event.seed ^ 0x9e37,
                        ..event
                    };
                    voice(i, &above, score.quality, &mut bus, onset);
                }
            }
        }
        if track.instrument.vowel != Vowel::None {
            fx::formant(&mut bus, track.instrument.vowel);
        }
        if track.instrument.amp > 0.0 {
            fx::amp(&mut bus, track.instrument.amp);
        }
        if track.instrument.chorus > 0.0 {
            fx::chorus(&mut bus, track.instrument.chorus);
        }
        let pitches: Vec<f64> = notes.iter().flat_map(|p| p.note.pitches.clone()).collect();
        let middle = pitches.iter().sum::<f64>() / pitches.len().max(1) as f64;
        quality::mix_track(score.quality, &track.instrument, middle, &mut bus);
        if let Some(cycle) = cycle {
            cycle.shape(&mut bus, part);
        }
        // Balance control with equal power; center leaves both sides alone.
        let angle = (track.pan + 1.0) * FRAC_PI_4;
        let scale = track.gain * std::f64::consts::FRAC_1_SQRT_2;
        let sides = [
            (
                angle.cos() * scale,
                &bus.left,
                &mut dry.left,
                &mut send.left,
            ),
            (
                angle.sin() * scale,
                &bus.right,
                &mut dry.right,
                &mut send.right,
            ),
        ];
        for (gain, from, to, wet) in sides {
            let gain = gain as f32;
            for (out, &s) in to.iter_mut().zip(from) {
                *out += s * gain;
            }
            let amount = gain * track.instrument.send as f32;
            for (out, &s) in wet.iter_mut().zip(from) {
                *out += s * amount;
            }
        }
    }
    fx::master(score, &mut dry, &send, cycle);
    Ok(dry)
}
