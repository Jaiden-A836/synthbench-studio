//! Sound effects generated from a kind and a seed. Seed `0` is the reference
//! sound; any other text gives a repeatable variation of it.

use clap::ValueEnum;

use crate::score::{Echo, Filter, FilterKind, Instrument, Reverb, Score, Track, Wave};
use crate::seed_from;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Kind {
    Confirm,
    Error,
    Click,
    Coin,
    Powerup,
    Jump,
    Laser,
    Hit,
    Explosion,
    Whoosh,
    Engine,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Confirm => "confirm",
            Self::Error => "error",
            Self::Click => "click",
            Self::Coin => "coin",
            Self::Powerup => "powerup",
            Self::Jump => "jump",
            Self::Laser => "laser",
            Self::Hit => "hit",
            Self::Explosion => "explosion",
            Self::Whoosh => "whoosh",
            Self::Engine => "engine",
        }
    }
}

struct Vary {
    rng: Option<fastrand::Rng>,
}

impl Vary {
    /// `value` scaled by up to `spread` in either direction.
    fn by(&mut self, value: f64, spread: f64) -> f64 {
        match &mut self.rng {
            Some(rng) => value * (1.0 + spread * (rng.f64() * 2.0 - 1.0)),
            None => value,
        }
    }
}

fn low(cutoff: f64, sweep: f64) -> Option<Filter> {
    Some(Filter {
        cutoff,
        sweep,
        ..Filter::default()
    })
}

/// A track with attack, decay, sustain and release in that order.
fn track(wave: Wave, adsr: [f64; 4], notes: String, shape: Instrument) -> Track {
    let [attack, decay, sustain, release] = adsr;
    Track {
        instrument: Instrument {
            wave,
            attack,
            decay,
            sustain,
            release,
            ..shape
        },
        notes,
        ..Track::default()
    }
}

pub fn generate(kind: Kind, seed: &str) -> Score {
    let mut v = Vary {
        rng: (seed != "0")
            .then(|| fastrand::Rng::with_seed(seed_from(seed) ^ seed_from(kind.name()))),
    };
    let plain = Instrument::default;
    // Pitch varies less than timing for tonal sounds so they stay recognizable.
    let tune = v.by(1.0, 0.18);
    let time = v.by(1.0, 0.25);
    let hz = |f: f64| format!("{:.2}hz", f * tune);
    let note = |f: f64, s: f64| format!("{}:{:.3}", hz(f), s * time);
    let mut score = Score {
        name: kind.name().to_owned(),
        bpm: 60.0,
        ..Score::default()
    };
    score.tracks = match kind {
        Kind::Confirm => vec![track(
            Wave::Sine,
            [0.005, 0.05, 0.5, 0.1],
            format!("{} {}", note(587.33, 0.07), note(880.0, 0.11)),
            plain(),
        )],
        Kind::Error => vec![track(
            Wave::Square,
            [0.005, 0.05, 0.6, 0.06],
            format!("{} r:0.04 {}", note(190.0, 0.09), note(140.0, 0.16)),
            Instrument {
                filter: low(1800.0, 0.0),
                drive: v.by(1.8, 0.3),
                ..plain()
            },
        )],
        Kind::Click => vec![track(
            Wave::Triangle,
            [0.001, 0.02, 0.0, 0.005],
            note(1400.0, 0.02),
            Instrument {
                slide: -12.0,
                noise: v.by(0.15, 0.8),
                ..plain()
            },
        )],
        Kind::Coin => vec![track(
            Wave::Square,
            [0.002, 0.05, 0.55, 0.14],
            format!("{} {}", note(987.77, 0.07), note(1318.5, 0.16)),
            Instrument {
                duty: v.by(0.5, 0.4),
                ..plain()
            },
        )],
        Kind::Powerup => vec![track(
            Wave::Square,
            [0.004, 0.04, 0.6, 0.08],
            [261.63, 329.63, 392.0, 523.25, 659.25, 783.99]
                .map(|f| note(f, 0.065))
                .join(" "),
            Instrument {
                duty: v.by(0.3, 0.3),
                vibrato_rate: 14.0,
                vibrato_depth: v.by(0.2, 0.8),
                ..plain()
            },
        )],
        Kind::Jump => vec![track(
            Wave::Triangle,
            [0.008, 0.08, 0.5, 0.09],
            note(180.0, 0.18),
            Instrument {
                slide: v.by(19.0, 0.2),
                ..plain()
            },
        )],
        Kind::Laser => vec![track(
            Wave::Saw,
            [0.003, 0.09, 0.3, 0.1],
            note(1400.0, 0.22),
            Instrument {
                slide: v.by(-40.0, 0.2),
                vibrato_rate: v.by(55.0, 0.3),
                vibrato_depth: v.by(1.5, 0.5),
                noise: v.by(0.08, 0.9),
                drive: 1.5,
                ..plain()
            },
        )],
        Kind::Hit => vec![
            track(
                Wave::Noise,
                [0.001, 0.09, 0.0, 0.05],
                note(100.0, 0.12),
                Instrument {
                    filter: low(v.by(3200.0, 0.4), -3.0),
                    drive: 2.0,
                    ..plain()
                },
            ),
            track(
                Wave::Sine,
                [0.001, 0.12, 0.0, 0.05],
                note(160.0, 0.14),
                Instrument {
                    slide: -18.0,
                    ..plain()
                },
            ),
        ],
        Kind::Explosion => vec![
            track(
                Wave::Noise,
                [0.008, 0.35, 0.35, 0.7],
                note(100.0, 0.55),
                Instrument {
                    filter: low(v.by(1800.0, 0.4), -4.0),
                    drive: v.by(3.0, 0.3),
                    ..plain()
                },
            ),
            track(
                Wave::Sine,
                [0.005, 0.5, 0.2, 0.5],
                note(90.0, 0.6),
                Instrument {
                    slide: -24.0,
                    noise: 0.1,
                    ..plain()
                },
            ),
        ],
        Kind::Whoosh => vec![track(
            Wave::Noise,
            [0.25 * time, 0.05, 0.9, 0.3 * time],
            note(100.0, 0.3),
            Instrument {
                filter: Some(Filter {
                    kind: FilterKind::Band,
                    cutoff: v.by(400.0, 0.4),
                    q: v.by(2.5, 0.4),
                    sweep: v.by(3.5, 0.3),
                    ..Filter::default()
                }),
                ..plain()
            },
        )],
        Kind::Engine => vec![track(
            Wave::Saw,
            [0.08, 0.2, 0.8, 0.3],
            note(55.0, 1.0),
            Instrument {
                slide: v.by(17.0, 0.25),
                tremolo_rate: v.by(28.0, 0.3),
                tremolo_depth: 0.45,
                noise: v.by(0.18, 0.5),
                detune: 18.0,
                filter: low(v.by(700.0, 0.3), 1.5),
                drive: 2.4,
                ..plain()
            },
        )],
    };
    match kind {
        Kind::Explosion => {
            score.reverb = Some(Reverb {
                room: 0.6,
                mix: 0.18,
            });
        }
        Kind::Laser => {
            score.echo = Some(Echo {
                beats: 0.09,
                feedback: 0.25,
                mix: 0.2,
            });
        }
        _ => {}
    }
    score
}
