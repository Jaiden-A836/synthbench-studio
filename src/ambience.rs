//! Background soundscapes of any length. Continuous beds are filtered noise or
//! drones; discrete events (drops, crackles, chirps) are scattered at random.

use clap::ValueEnum;

use crate::mood::Mood;
use crate::score::{Filter, FilterKind, Instrument, Material, Reverb, Score, Track, Wave};
use crate::seed_from;
use crate::theory::{note_name, Key};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, ValueEnum)]
pub enum Kind {
    #[default]
    Rain,
    Storm,
    Wind,
    Ocean,
    Stream,
    Fire,
    Forest,
    Night,
    Cave,
    City,
    Space,
    Drone,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Rain => "rain",
            Self::Storm => "storm",
            Self::Wind => "wind",
            Self::Ocean => "ocean",
            Self::Stream => "stream",
            Self::Fire => "fire",
            Self::Forest => "forest",
            Self::Night => "night",
            Self::Cave => "cave",
            Self::City => "city",
            Self::Space => "space",
            Self::Drone => "drone",
        }
    }
}

struct Scene {
    rng: fastrand::Rng,
    seconds: f64,
    brightness: f64,
    tracks: Vec<Track>,
}

impl Scene {
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + self.rng.f64() * (hi - lo)
    }

    /// A sustained layer for the whole scene, faded in and out.
    fn bed(&mut self, pitch: &str, gain: f64, pan: f64, shape: Instrument) {
        let fade = (self.seconds / 4.0).min(1.5);
        self.tracks.push(Track {
            instrument: Instrument {
                attack: fade,
                decay: 0.0,
                sustain: 1.0,
                release: fade,
                ..shape
            },
            notes: format!("{pitch}:{:.3}", (self.seconds - fade).max(0.1)),
            gain,
            pan,
            ..Track::default()
        });
    }

    fn noise(
        &mut self,
        wave: Wave,
        kind: FilterKind,
        cutoff: f64,
        q: f64,
        lfo: (f64, f64),
    ) -> Instrument {
        let cutoff = (cutoff * self.range(0.8, 1.2) * self.brightness).clamp(30.0, 16_000.0);
        let rate = lfo.0 * self.range(0.6, 1.5);
        Instrument {
            wave,
            filter: Some(Filter {
                kind,
                cutoff,
                q,
                lfo_rate: rate,
                lfo_depth: lfo.1,
                ..Filter::default()
            }),
            ..Instrument::default()
        }
    }

    /// Events separated by random gaps averaging `gap` seconds. Each is a list
    /// of (frequency, seconds) syllables.
    fn events(
        &mut self,
        gap: f64,
        gain: f64,
        pan: f64,
        shape: Instrument,
        mut event: impl FnMut(&mut fastrand::Rng) -> Vec<(f64, f64)>,
    ) {
        let mut notes = Vec::new();
        let mut t = 0.0;
        loop {
            let wait = 0.01 + gap * -(1.0 - self.rng.f64()).ln();
            let syllables = event(&mut self.rng);
            let length: f64 = syllables.iter().map(|s| s.1).sum();
            t += wait + length;
            if t >= self.seconds {
                break;
            }
            notes.push(format!("r:{wait:.3}"));
            let velocity = 0.2 + 0.8 * self.rng.f64().powi(2);
            for (hz, seconds) in syllables {
                notes.push(format!("{hz:.0}hz:{seconds:.3}@{velocity:.2}"));
            }
        }
        if notes.is_empty() {
            return;
        }
        self.tracks.push(Track {
            instrument: shape,
            notes: notes.join(" "),
            gain,
            pan,
            ..Track::default()
        });
    }

    /// A pair of decorrelated beds, one on each side.
    fn wide(
        &mut self,
        gain: f64,
        wave: Wave,
        kind: FilterKind,
        cutoff: f64,
        q: f64,
        lfo: (f64, f64),
    ) {
        for pan in [-0.75, 0.75] {
            let shape = self.noise(wave, kind, cutoff, q, lfo);
            self.bed("100hz", gain, pan, shape);
        }
    }
}

/// A short percussive blip.
fn blip(wave: Wave, decay: f64) -> Instrument {
    Instrument {
        wave,
        attack: 0.001,
        decay,
        sustain: 0.0,
        release: 0.01,
        ..Instrument::default()
    }
}

fn hiss_blip(cutoff: f64, decay: f64) -> Instrument {
    Instrument {
        filter: Some(Filter {
            kind: FilterKind::High,
            cutoff,
            ..Filter::default()
        }),
        ..blip(Wave::Noise, decay)
    }
}

fn rain(s: &mut Scene, heavy: f64) {
    use FilterKind::{Band, Low};
    s.wide(0.55 * heavy, Wave::Pink, Band, 2400.0, 0.35, (0.13, 0.2));
    s.wide(0.5, Wave::Brown, Low, 500.0, 0.7, (0.07, 0.3));
    for pan in [-0.8, -0.2, 0.3, 0.85] {
        let gap = s.range(0.03, 0.07) / heavy;
        let drops = Instrument {
            slide: 7.0,
            ..blip(Wave::Sine, 0.012)
        };
        s.events(gap, 0.16, pan, drops, |r| {
            vec![(900.0 + 3600.0 * r.f64(), 0.012)]
        });
    }
}

/// Far-off rolls of thunder.
fn thunder(s: &mut Scene) {
    let rumble = Instrument {
        attack: 0.15,
        decay: 2.5,
        sustain: 0.0,
        release: 0.8,
        tremolo_rate: 3.7,
        tremolo_depth: 0.6,
        send: 1.5,
        filter: Some(Filter {
            cutoff: 260.0,
            sweep: -1.0,
            ..Filter::default()
        }),
        ..Instrument {
            wave: Wave::Brown,
            ..Instrument::default()
        }
    };
    let gap = (s.seconds / 4.0).clamp(2.0, 14.0);
    s.events(gap, 1.6, 0.2, rumble, |r| {
        vec![(100.0, 1.5 + 2.0 * r.f64())]
    });
}

fn birds(s: &mut Scene) {
    // Each bird has its own register, phrase shape and place in the stereo field.
    for _ in 0..4 {
        let base = s.range(1900.0, 4800.0);
        let syllable = s.range(0.045, 0.14);
        let count = s.rng.usize(2..7);
        let bird = Instrument {
            attack: 0.01,
            decay: syllable,
            sustain: 0.2,
            release: 0.02,
            slide: s.range(-8.0, 9.0),
            vibrato_rate: s.range(18.0, 45.0),
            vibrato_depth: s.range(0.2, 2.0),
            send: 1.4,
            ..Instrument::default()
        };
        let gap = s.range(1.8, 5.0);
        let pan = s.range(-0.85, 0.85);
        let gain = s.range(0.08, 0.2);
        let steps: Vec<f64> = (0..count).map(|_| s.range(0.82, 1.25)).collect();
        s.events(gap, gain, pan, bird, |r| {
            let drift = 0.97 + 0.06 * r.f64();
            steps
                .iter()
                .map(|step| (base * step * drift, syllable))
                .collect()
        });
    }
}

fn crickets(s: &mut Scene) {
    for pan in [-0.7, 0.1, 0.65] {
        let base = s.range(3900.0, 5200.0);
        let cricket = Instrument {
            attack: 0.004,
            decay: 0.0,
            sustain: 1.0,
            release: 0.008,
            tremolo_rate: s.range(38.0, 60.0),
            tremolo_depth: 1.0,
            ..Instrument::default()
        };
        let gap = s.range(0.25, 0.8);
        let gain = s.range(0.04, 0.1);
        s.events(gap, gain, pan, cricket, |_| vec![(base, 0.16)]);
    }
}

#[allow(clippy::too_many_lines)]
fn build(s: &mut Scene, kind: Kind, mood: Mood, seed_key: Key) -> Option<Reverb> {
    use FilterKind::{Band, High, Low};
    let room = |room, mix| {
        Some(Reverb {
            room,
            mix,
            damp: 0.5,
        })
    };
    match kind {
        Kind::Rain => {
            rain(s, 1.0);
            room(0.35, 0.12)
        }
        Kind::Storm => {
            rain(s, 1.6);
            s.wide(0.35, Wave::Pink, Band, 420.0, 2.0, (0.12, 1.2));
            thunder(s);
            room(0.8, 0.2)
        }
        Kind::Wind => {
            s.wide(1.0, Wave::Pink, Band, 480.0, 2.4, (0.11, 1.2));
            s.wide(0.35, Wave::Noise, Band, 1500.0, 7.0, (0.07, 0.8));
            s.wide(0.4, Wave::Brown, Low, 250.0, 0.7, (0.05, 0.5));
            room(0.5, 0.15)
        }
        Kind::Ocean => {
            for pan in [-0.6, 0.6] {
                let rate = s.range(0.085, 0.14);
                let swell = Instrument {
                    tremolo_rate: rate,
                    tremolo_depth: 0.85,
                    ..s.noise(Wave::Pink, Low, 1100.0, 0.6, (rate, 1.3))
                };
                s.bed("100hz", 1.0, pan, swell);
                let foam = Instrument {
                    tremolo_rate: rate,
                    tremolo_depth: 0.97,
                    ..s.noise(Wave::Noise, High, 3500.0, 0.7, (rate, 0.6))
                };
                s.bed("100hz", 0.12, -pan, foam);
            }
            s.wide(0.45, Wave::Brown, Low, 220.0, 0.7, (0.08, 0.4));
            room(0.5, 0.14)
        }
        Kind::Stream => {
            s.wide(0.35, Wave::Pink, Band, 1300.0, 0.6, (0.3, 0.3));
            for pan in [-0.7, -0.25, 0.3, 0.75] {
                let bubbles = Instrument {
                    slide: s.range(6.0, 14.0),
                    ..blip(Wave::Sine, 0.035)
                };
                s.events(0.045, 0.13, pan, bubbles, |r| {
                    vec![(350.0 * 4f64.powf(r.f64()), 0.03)]
                });
            }
            room(0.3, 0.1)
        }
        Kind::Fire => {
            let rumble = Instrument {
                tremolo_rate: s.range(2.4, 4.0),
                tremolo_depth: 0.4,
                ..s.noise(Wave::Brown, Low, 420.0, 0.7, (0.7, 0.5))
            };
            s.bed("100hz", 1.0, 0.0, rumble);
            s.wide(0.07, Wave::Pink, Band, 1800.0, 0.6, (1.3, 0.6));
            for (pan, gap) in [(-0.45, 0.11), (0.5, 0.19), (0.1, 0.5)] {
                let crackle = hiss_blip(s.range(1200.0, 3000.0), 0.008);
                s.events(gap, 0.7, pan, crackle, |_| vec![(100.0, 0.008)]);
            }
            s.events(2.5, 0.8, -0.1, hiss_blip(600.0, 0.05), |_| {
                vec![(100.0, 0.05)]
            });
            room(0.25, 0.1)
        }
        Kind::Forest => {
            s.wide(0.18, Wave::Pink, Band, 900.0, 0.8, (0.09, 0.8));
            s.wide(0.05, Wave::Noise, High, 5500.0, 0.7, (0.14, 0.4));
            birds(s);
            room(0.65, 0.22)
        }
        Kind::Night => {
            s.wide(0.25, Wave::Brown, Low, 380.0, 0.7, (0.05, 0.4));
            crickets(s);
            // An owl now and then.
            let owl = Instrument {
                attack: 0.08,
                decay: 0.2,
                sustain: 0.6,
                release: 0.2,
                breath: 0.15,
                send: 1.6,
                vibrato_rate: 6.0,
                vibrato_depth: 0.2,
                ..Instrument::default()
            };
            let gap = (s.seconds / 3.0).clamp(3.0, 12.0);
            s.events(gap, 0.25, -0.4, owl, |r| {
                let hz = 340.0 + 60.0 * r.f64();
                vec![(hz, 0.28), (hz * 0.94, 0.55)]
            });
            room(0.8, 0.24)
        }
        Kind::Cave => {
            s.wide(0.3, Wave::Brown, Low, 260.0, 1.4, (0.04, 0.6));
            for pan in [-0.8, -0.15, 0.55] {
                let drop = Instrument {
                    slide: s.range(9.0, 16.0),
                    send: 1.8,
                    ..blip(Wave::Sine, 0.07)
                };
                let gap = s.range(0.9, 2.8);
                s.events(gap, 0.45, pan, drop, |r| {
                    vec![(600.0 + 900.0 * r.f64(), 0.06)]
                });
            }
            room(1.0, 0.45)
        }
        Kind::City => {
            s.wide(0.7, Wave::Brown, Low, 420.0, 0.7, (0.09, 0.5));
            s.wide(0.12, Wave::Pink, Band, 1100.0, 0.5, (0.17, 0.7));
            // Cars passing: noise that swells and darkens as it leaves.
            for pan in [-0.6, 0.6] {
                let car = Instrument {
                    wave: Wave::Pink,
                    attack: 1.4,
                    decay: 0.0,
                    sustain: 1.0,
                    release: 2.0,
                    filter: Some(Filter {
                        cutoff: 1400.0,
                        sweep: -2.0,
                        ..Filter::default()
                    }),
                    ..Instrument::default()
                };
                let gap = s.range(2.5, 7.0);
                s.events(gap, 0.6, pan, car, |r| vec![(100.0, 1.4 + r.f64())]);
            }
            let horn = Instrument {
                wave: Wave::Square,
                attack: 0.02,
                decay: 0.1,
                sustain: 0.8,
                release: 0.08,
                unison: 2,
                detune: 300.0,
                send: 1.5,
                filter: Some(Filter {
                    cutoff: 1100.0,
                    ..Filter::default()
                }),
                ..Instrument::default()
            };
            let gap = (s.seconds / 2.0).clamp(4.0, 18.0);
            s.events(gap, 0.05, 0.7, horn, |r| {
                vec![(330.0 + 120.0 * r.f64(), 0.3)]
            });
            room(0.6, 0.18)
        }
        Kind::Space => {
            let root = seed_key.midi(0, 1);
            for (interval, pan) in [(0, -0.2), (7, 0.2), (19, 0.0)] {
                let pad = Instrument {
                    wave: Wave::Saw,
                    unison: 5,
                    detune: s.range(8.0, 20.0),
                    spread: 0.3,
                    ..s.noise(Wave::Saw, Low, 420.0, 2.0, (0.05, 1.1))
                };
                s.bed(&note_name(root + interval), 0.35, pan, pad);
            }
            s.wide(0.15, Wave::Pink, Band, 700.0, 4.0, (0.06, 2.0));
            let twinkle = Instrument {
                wave: Wave::Modal,
                material: Material::Glass,
                decay: 3.0,
                release: 3.0,
                send: 1.6,
                ..Instrument::default()
            };
            let tones: Vec<f64> = [0, 2, 4, 6, 8]
                .map(|d| crate::score::midi_hz(seed_key.midi(d, 5)))
                .into();
            s.events(2.2, 0.16, 0.3, twinkle, |r| {
                vec![(tones[r.usize(..tones.len())], 0.3)]
            });
            room(1.0, 0.45)
        }
        Kind::Drone => {
            let root = seed_key.midi(0, 2);
            let third = seed_key.midi(2, 3);
            let fifth = seed_key.midi(4, 2);
            for (note, pan, gain) in [
                (root, -0.3, 0.55),
                (fifth, 0.3, 0.4),
                (root + 12, -0.65, 0.32),
                (third, 0.65, 0.24),
            ] {
                let cutoff = s.range(450.0, 900.0) * s.brightness;
                let rate = s.range(0.04, 0.14);
                let pad = Instrument {
                    wave: Wave::Saw,
                    unison: 3,
                    detune: s.range(6.0, 16.0),
                    spread: 0.8,
                    chorus: 0.3,
                    filter: Some(Filter {
                        cutoff,
                        q: 1.3,
                        lfo_rate: rate,
                        lfo_depth: 0.9,
                        ..Filter::default()
                    }),
                    ..Instrument::default()
                };
                s.bed(&note_name(note), gain, pan, pad);
            }
            if mood == Mood::Tense || mood == Mood::Dark {
                let pulse = Instrument {
                    attack: 0.01,
                    decay: 0.35,
                    sustain: 0.0,
                    release: 0.05,
                    drive: 1.5,
                    ..Instrument::default()
                };
                let hz = crate::score::midi_hz(root - 12);
                s.events(0.85, 0.7, 0.0, pulse, |_| vec![(hz, 0.35)]);
            }
            room(0.88, 0.35)
        }
    }
}

pub fn generate(kind: Kind, mood: Mood, seed: &str, seconds: f64, looped: bool) -> Score {
    let mut rng = fastrand::Rng::with_seed(seed_from(seed) ^ seed_from(kind.name()));
    let character = mood.character();
    let modes = if character.modes.is_empty() {
        &[crate::theory::Mode::Major, crate::theory::Mode::Minor][..]
    } else {
        character.modes
    };
    let key = Key {
        tonic: rng.i32(0..12),
        mode: modes[rng.usize(..modes.len())],
    };
    // A looped scene spends this much on the crossfade.
    let fade = if looped {
        (seconds / 4.0).min(3.0)
    } else {
        0.0
    };
    let mut scene = Scene {
        rng,
        seconds: seconds + fade,
        brightness: character.brightness,
        tracks: Vec::new(),
    };
    let mut reverb = build(&mut scene, kind, mood, key);
    if let Some(r) = &mut reverb {
        r.mix = (r.mix + character.space * 0.4).min(0.6);
    }
    Score {
        name: kind.name().to_owned(),
        bpm: 60.0,
        peak: 0.8,
        loudness: Some(-23.0),
        loop_fade: fade,
        tracks: scene.tracks,
        reverb,
        ..Score::default()
    }
}
