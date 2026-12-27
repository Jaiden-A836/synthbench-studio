//! Background soundscapes of any length, generated from a seed.

use clap::ValueEnum;

use crate::score::{Filter, FilterKind, Instrument, Reverb, Score, Track, Wave};
use crate::seed_from;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Kind {
    Rain,
    Wind,
    Ocean,
    Fire,
    Drone,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Rain => "rain",
            Self::Wind => "wind",
            Self::Ocean => "ocean",
            Self::Fire => "fire",
            Self::Drone => "drone",
        }
    }
}

/// A sustained layer lasting `seconds`, faded in and out.
fn bed(seconds: f64, pitch: &str, gain: f64, pan: f64, shape: Instrument) -> Track {
    let fade = (seconds / 4.0).min(1.5);
    Track {
        instrument: Instrument {
            attack: fade,
            decay: 0.0,
            sustain: 1.0,
            release: fade,
            ..shape
        },
        notes: format!("{pitch}:{:.3}", (seconds - fade).max(0.1)),
        gain,
        pan,
        ..Track::default()
    }
}

fn noise(kind: FilterKind, cutoff: f64, q: f64, lfo_rate: f64, lfo_depth: f64) -> Instrument {
    Instrument {
        wave: Wave::Noise,
        filter: Some(Filter {
            kind,
            cutoff,
            q,
            lfo_rate,
            lfo_depth,
            sweep: 0.0,
        }),
        ..Instrument::default()
    }
}

/// Short random blips scattered over `seconds`, such as drops or crackles.
fn scatter(
    rng: &mut fastrand::Rng,
    seconds: f64,
    gap: f64,
    hz: (f64, f64),
    gain: f64,
    pan: f64,
    shape: Instrument,
) -> Track {
    let length = 0.012;
    let mut notes = Vec::new();
    let mut t = 0.0;
    loop {
        let wait = 0.005 + gap * -(1.0 - rng.f64()).ln();
        t += wait + length;
        if t >= seconds {
            break;
        }
        let f = hz.0 * (hz.1 / hz.0).powf(rng.f64());
        let velocity = 0.15 + 0.85 * rng.f64().powi(2);
        notes.push(format!("r:{wait:.3} {f:.0}hz:{length}@{velocity:.2}"));
    }
    Track {
        instrument: Instrument {
            attack: 0.001,
            decay: length,
            sustain: 0.0,
            release: 0.01,
            ..shape
        },
        notes: notes.join(" "),
        gain,
        pan,
        ..Track::default()
    }
}

pub fn generate(kind: Kind, seed: &str, seconds: f64) -> Score {
    let mut rng = fastrand::Rng::with_seed(seed_from(seed) ^ seed_from(kind.name()));
    let mut vary = {
        let mut r = rng.fork();
        move |value: f64| value * (0.8 + 0.4 * r.f64())
    };
    let mut score = Score {
        name: kind.name().to_owned(),
        bpm: 60.0,
        peak: 0.7,
        ..Score::default()
    };
    score.tracks = match kind {
        Kind::Rain => {
            let mut tracks = Vec::new();
            for pan in [-0.8, 0.8] {
                let hiss = noise(FilterKind::Band, vary(2600.0), 0.4, vary(0.13), 0.2);
                tracks.push(bed(seconds, "100hz", 0.6, pan, hiss));
                let drops = Instrument {
                    slide: 7.0,
                    ..Instrument::default()
                };
                tracks.push(scatter(
                    &mut rng,
                    seconds,
                    0.04,
                    (900.0, 4200.0),
                    0.3,
                    pan,
                    drops,
                ));
            }
            tracks
        }
        Kind::Wind => [-0.7, 0.7]
            .map(|pan| {
                let gust = noise(FilterKind::Band, vary(500.0), 2.2, vary(0.11), vary(1.1));
                bed(seconds, "100hz", 1.0, pan, gust)
            })
            .into(),
        Kind::Ocean => [-0.6, 0.6]
            .map(|pan| {
                let rate = vary(0.12);
                let wave = Instrument {
                    tremolo_rate: rate,
                    tremolo_depth: 0.85,
                    ..noise(FilterKind::Low, vary(900.0), 0.7, rate, 1.2)
                };
                bed(seconds, "100hz", 1.0, pan, wave)
            })
            .into(),
        Kind::Fire => {
            let rumble = Instrument {
                tremolo_rate: vary(3.1),
                tremolo_depth: 0.4,
                ..noise(FilterKind::Low, vary(350.0), 0.7, vary(0.7), 0.5)
            };
            let crackle = || noise(FilterKind::High, 1800.0, 0.8, 0.0, 0.0);
            vec![
                bed(seconds, "100hz", 1.0, 0.0, rumble),
                scatter(
                    &mut rng,
                    seconds,
                    0.12,
                    (100.0, 101.0),
                    1.4,
                    -0.4,
                    crackle(),
                ),
                scatter(&mut rng, seconds, 0.2, (100.0, 101.0), 1.4, 0.5, crackle()),
            ]
        }
        Kind::Drone => {
            let root = 36 + rng.i32(0..12);
            score.reverb = Some(Reverb {
                room: 0.85,
                mix: 0.35,
            });
            [(0, -0.3), (7, 0.3), (12, -0.6), (19, 0.6)]
                .map(|(interval, pan)| {
                    let pad = Instrument {
                        wave: Wave::Saw,
                        detune: vary(12.0),
                        filter: Some(Filter {
                            cutoff: vary(600.0),
                            q: 1.4,
                            lfo_rate: vary(0.09),
                            lfo_depth: 0.9,
                            ..Filter::default()
                        }),
                        ..Instrument::default()
                    };
                    let pitch = format!("{:.3}hz", crate::score::midi_hz(root + interval));
                    bed(seconds, &pitch, 0.5, pan, pad)
                })
                .into()
        }
    };
    score
}
