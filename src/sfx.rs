//! Sound effects built from layers (transient, body, tail). The seed picks one of
//! several designs for each kind and then varies its pitch, timing and tone.

use clap::ValueEnum;

use crate::instruments::drum;
use crate::mood::{Character, Mood};
use crate::score::{
    Drum, Echo, Filter, FilterKind, Instrument, Material, Reverb, Score, Track, Wave,
};
use crate::seed_from;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, ValueEnum)]
pub enum Kind {
    #[default]
    Confirm,
    Error,
    Click,
    Hover,
    Notify,
    Alarm,
    Coin,
    Powerup,
    Levelup,
    Heal,
    Magic,
    Teleport,
    Jump,
    Land,
    Step,
    Door,
    Laser,
    Blaster,
    Sword,
    Hit,
    Explosion,
    Whoosh,
    Drop,
    Bubble,
    Engine,
    Thunder,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Confirm => "confirm",
            Self::Error => "error",
            Self::Click => "click",
            Self::Hover => "hover",
            Self::Notify => "notify",
            Self::Alarm => "alarm",
            Self::Coin => "coin",
            Self::Powerup => "powerup",
            Self::Levelup => "levelup",
            Self::Heal => "heal",
            Self::Magic => "magic",
            Self::Teleport => "teleport",
            Self::Jump => "jump",
            Self::Land => "land",
            Self::Step => "step",
            Self::Door => "door",
            Self::Laser => "laser",
            Self::Blaster => "blaster",
            Self::Sword => "sword",
            Self::Hit => "hit",
            Self::Explosion => "explosion",
            Self::Whoosh => "whoosh",
            Self::Drop => "drop",
            Self::Bubble => "bubble",
            Self::Engine => "engine",
            Self::Thunder => "thunder",
        }
    }
}

/// Random choices shaped by the mood.
struct Design {
    rng: fastrand::Rng,
    mood: Character,
    tracks: Vec<Track>,
    pitch: f64,
    time: f64,
}

impl Design {
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + self.rng.f64() * (hi - lo)
    }

    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.rng.usize(..items.len())]
    }

    fn hz(&self, hz: f64) -> f64 {
        (hz * self.pitch).clamp(20.0, 15_000.0)
    }

    fn secs(&self, seconds: f64) -> f64 {
        (seconds * self.time).max(0.004)
    }

    fn cutoff(&self, hz: f64) -> f64 {
        (hz * self.mood.brightness).clamp(40.0, 17_000.0)
    }

    fn filter(&self, kind: FilterKind, cutoff: f64, q: f64, sweep: f64) -> Option<Filter> {
        Some(Filter {
            kind,
            cutoff: self.cutoff(cutoff),
            q,
            sweep,
            ..Filter::default()
        })
    }

    /// Adds notes given as (frequency, seconds) played one after another,
    /// with attack, decay, sustain and release shaping each.
    fn layer(
        &mut self,
        start: f64,
        gain: f64,
        notes: &[(f64, f64)],
        adsr: [f64; 4],
        shape: Instrument,
    ) {
        let [attack, decay, sustain, release] = adsr;
        let drive = (shape.drive * self.mood.drive).clamp(1.0, 20.0);
        let notes = notes
            .iter()
            .map(|&(hz, seconds)| format!("{:.2}hz:{:.4}", self.hz(hz), self.secs(seconds)))
            .collect::<Vec<_>>()
            .join(" ");
        self.tracks.push(Track {
            instrument: Instrument {
                attack: self.secs(attack),
                decay: self.secs(decay),
                sustain,
                release: self.secs(release),
                drive,
                ..shape
            },
            notes,
            gain,
            start: self.secs(start.max(0.004)) * f64::from(u8::from(start > 0.0)),
            ..Track::default()
        });
    }

    /// A short burst that gives a sound its attack.
    fn transient(&mut self, start: f64, gain: f64, cutoff: f64, seconds: f64) {
        let filter = self.filter(FilterKind::High, cutoff, 0.8, 0.0);
        self.layer(
            start,
            gain,
            &[(100.0, seconds)],
            [0.001, seconds, 0.0, 0.004],
            Instrument {
                wave: Wave::Noise,
                filter,
                ..Instrument::default()
            },
        );
    }

    /// Filtered noise: the body of impacts, wind and fire.
    fn noise(
        &mut self,
        start: f64,
        gain: f64,
        wave: Wave,
        filter: (FilterKind, f64, f64, f64),
        adsr: [f64; 4],
        seconds: f64,
    ) {
        let (kind, cutoff, q, sweep) = filter;
        let filter = self.filter(kind, cutoff, q, sweep);
        self.layer(
            start,
            gain,
            &[(100.0, seconds)],
            adsr,
            Instrument {
                wave,
                filter,
                ..Instrument::default()
            },
        );
    }

    /// A low sine that falls, for weight.
    fn thump(&mut self, start: f64, gain: f64, hz: f64, seconds: f64) {
        self.layer(
            start,
            gain,
            &[(hz, seconds)],
            [0.002, seconds, 0.0, 0.03],
            Instrument {
                slide: -20.0,
                drive: 1.6,
                ..Instrument::default()
            },
        );
    }

    fn struck(&mut self, start: f64, gain: f64, material: Material, hz: f64, ring: f64) {
        let ring = self.secs(ring);
        self.layer(
            start,
            gain,
            &[(hz, 0.05)],
            [0.001, ring, 1.0, ring],
            Instrument {
                wave: Wave::Modal,
                material,
                bright: (0.6 * self.mood.brightness).clamp(0.0, 1.0),
                ..Instrument::default()
            },
        );
        // The modal decay is the ring time itself, not scaled twice.
        if let Some(track) = self.tracks.last_mut() {
            track.instrument.decay = ring;
        }
    }

    fn drum(&mut self, start: f64, gain: f64, kind: Drum, hz: f64, decay: f64) {
        let decay = self.secs(decay);
        let mut instrument = drum(kind, decay, 0.5);
        instrument.send = 1.0;
        self.tracks.push(Track {
            instrument,
            notes: format!("{:.2}hz:0.05", self.hz(hz)),
            gain,
            start,
            ..Track::default()
        });
    }
}

fn osc(wave: Wave) -> Instrument {
    Instrument {
        wave,
        ..Instrument::default()
    }
}

/// Semitones above `root`.
fn up(root: f64, semitones: i32) -> f64 {
    root * 2f64.powf(f64::from(semitones) / 12.0)
}

#[allow(clippy::too_many_lines)]
fn build(d: &mut Design, kind: Kind) -> (Option<Reverb>, Option<Echo>) {
    use FilterKind::{Band, High, Low};
    let variant = d.rng.usize(..3);
    let room = |room, mix| {
        Some(Reverb {
            room,
            mix,
            damp: 0.45,
        })
    };
    let echo = |beats, feedback, mix| {
        Some(Echo {
            beats,
            feedback,
            mix,
        })
    };
    match kind {
        Kind::Confirm => {
            let root = d.range(480.0, 700.0);
            let interval = d.pick(&[5, 7, 12, 4]);
            let notes = [(root, 0.07), (up(root, interval), 0.12)];
            match variant {
                0 => d.layer(0.0, 1.0, &notes, [0.004, 0.06, 0.5, 0.14], osc(Wave::Sine)),
                1 => {
                    d.struck(0.0, 0.8, Material::Marimba, root, 0.3);
                    d.struck(0.08, 1.0, Material::Marimba, up(root, interval), 0.45);
                }
                _ => {
                    let filter = d.filter(Low, 3500.0, 0.9, 0.0);
                    let shape = Instrument {
                        filter,
                        ..osc(Wave::Square)
                    };
                    d.layer(0.0, 0.7, &notes, [0.003, 0.05, 0.4, 0.1], shape);
                }
            }
            (room(0.2, 0.1), None)
        }
        Kind::Error => {
            let root = d.range(150.0, 230.0);
            let fall = d.pick(&[-1, -5, -6]);
            let filter = d.filter(Low, 1700.0, 0.9, 0.0);
            let wave = [Wave::Square, Wave::Saw, Wave::Triangle][variant];
            let shape = Instrument {
                filter,
                drive: d.range(1.4, 2.4),
                unison: 2,
                detune: d.range(10.0, 35.0),
                ..osc(wave)
            };
            let gap = d.range(0.08, 0.11);
            d.layer(
                0.0,
                1.0,
                &[(root, gap)],
                [0.004, 0.04, 0.7, 0.03],
                shape.clone(),
            );
            d.layer(
                gap + 0.04,
                1.0,
                &[(up(root, fall), 0.17)],
                [0.004, 0.05, 0.65, 0.08],
                shape,
            );
            (None, None)
        }
        Kind::Click => {
            match variant {
                0 => {
                    let hz = d.range(1100.0, 1900.0);
                    let shape = Instrument {
                        slide: -12.0,
                        ..osc(Wave::Triangle)
                    };
                    d.layer(0.0, 1.0, &[(hz, 0.018)], [0.001, 0.018, 0.0, 0.005], shape);
                }
                1 => {
                    let hz = d.range(700.0, 1300.0);
                    d.struck(0.0, 1.0, Material::Wood, hz, 0.06);
                }
                _ => {
                    let cutoff = d.range(2500.0, 5000.0);
                    d.transient(0.0, 1.0, cutoff, 0.012);
                    let hz = d.range(300.0, 500.0);
                    d.thump(0.0, 0.5, hz, 0.02);
                }
            }
            (None, None)
        }
        Kind::Hover => {
            let hz = d.range(900.0, 2200.0);
            let shape = Instrument {
                slide: d.pick(&[-3.0, 2.0, 5.0]),
                ..osc(Wave::Sine)
            };
            d.layer(0.0, 1.0, &[(hz, 0.03)], [0.006, 0.025, 0.0, 0.015], shape);
            (room(0.15, 0.08), None)
        }
        Kind::Notify => {
            let root = d.range(600.0, 900.0);
            let material = [Material::Vibraphone, Material::Glass, Material::Kalimba][variant];
            let steps = d.pick(&[[0, 4, 7], [0, 7, 12], [7, 4, 12], [12, 7, 11]]);
            let gap = d.range(0.09, 0.14);
            for (i, step) in steps.into_iter().enumerate() {
                d.struck(i as f64 * gap, 0.8, material, up(root, step), 0.7);
            }
            (room(0.45, 0.2), None)
        }
        Kind::Alarm => {
            let root = d.range(500.0, 900.0);
            let other = up(root, d.pick(&[-6, -4, 5, 6]));
            let filter = d.filter(Low, 3800.0, 1.0, 0.0);
            let shape = Instrument {
                filter,
                unison: 2,
                detune: 14.0,
                ..osc([Wave::Square, Wave::Saw, Wave::Square][variant])
            };
            let beat = d.range(0.13, 0.24);
            let notes: Vec<_> = (0..6)
                .map(|i| (if i % 2 == 0 { root } else { other }, beat))
                .collect();
            d.layer(0.0, 1.0, &notes, [0.008, 0.02, 0.85, 0.03], shape);
            (room(0.3, 0.12), None)
        }
        Kind::Coin => {
            let root = d.range(850.0, 1150.0);
            let second = up(root, d.pick(&[5, 7, 4]));
            match variant {
                0 => {
                    let shape = Instrument {
                        duty: d.range(0.3, 0.5),
                        ..osc(Wave::Square)
                    };
                    d.layer(
                        0.0,
                        0.8,
                        &[(root, 0.065), (second, 0.17)],
                        [0.002, 0.06, 0.55, 0.16],
                        shape,
                    );
                }
                1 => {
                    d.struck(0.0, 0.7, Material::Glass, root, 0.3);
                    d.struck(0.07, 1.0, Material::Glass, second, 0.6);
                }
                _ => {
                    d.transient(0.0, 0.25, 6000.0, 0.012);
                    d.struck(0.0, 0.9, Material::Metal, root * 1.6, 0.25);
                    d.struck(0.05, 0.8, Material::Bell, second, 0.5);
                }
            }
            (room(0.25, 0.1), None)
        }
        Kind::Powerup => {
            let root = d.range(220.0, 330.0);
            let chord = d.pick(&[[0, 4, 7], [0, 5, 9], [0, 3, 7], [0, 4, 9]]);
            let step = d.range(0.045, 0.07);
            let notes: Vec<_> = (0..3)
                .flat_map(|octave| chord.map(|c| (up(root, c + 12 * octave), step)))
                .collect();
            let shape = match variant {
                0 => Instrument {
                    duty: 0.3,
                    ..osc(Wave::Square)
                },
                1 => osc(Wave::Triangle),
                _ => Instrument {
                    unison: 3,
                    detune: 12.0,
                    filter: d.filter(Low, 2500.0, 1.5, 1.5),
                    ..osc(Wave::Saw)
                },
            };
            let shape = Instrument {
                vibrato_rate: 13.0,
                vibrato_depth: d.range(0.05, 0.3),
                ..shape
            };
            d.layer(0.0, 0.9, &notes, [0.004, 0.04, 0.65, 0.1], shape);
            (room(0.35, 0.15), echo(0.11, 0.3, 0.18))
        }
        Kind::Levelup => {
            let root = d.range(330.0, 440.0);
            let lead = [Material::Marimba, Material::Bell, Material::Kalimba][variant];
            let tune = d.pick(&[[0, 4, 7, 12], [0, 7, 9, 12], [-5, 0, 4, 7]]);
            let gap = d.range(0.1, 0.14);
            for (i, step) in tune.into_iter().enumerate() {
                d.struck(i as f64 * gap, 0.7, lead, up(root, step + 12), 0.6);
            }
            let filter = d.filter(Low, 2200.0, 0.8, 0.8);
            let brass = Instrument {
                unison: 3,
                detune: 11.0,
                filter,
                ..osc(Wave::Saw)
            };
            for step in [0, 4, 7] {
                d.layer(
                    4.0 * gap,
                    0.3,
                    &[(up(root, tune[3] + step - 12), 0.45)],
                    [0.02, 0.15, 0.75, 0.4],
                    brass.clone(),
                );
            }
            (room(0.55, 0.22), None)
        }
        Kind::Heal => {
            let root = d.range(380.0, 520.0);
            let steps = d.pick(&[[0, 4, 7, 11], [0, 2, 7, 9], [0, 5, 7, 12]]);
            for (i, step) in steps.into_iter().enumerate() {
                d.layer(
                    i as f64 * 0.09,
                    0.45,
                    &[(up(root, step), 0.35)],
                    [0.08, 0.2, 0.6, 0.5],
                    Instrument {
                        unison: 3,
                        detune: 9.0,
                        fm_ratio: f64::from(u8::from(variant == 1)) * 2.0,
                        fm_depth: f64::from(u8::from(variant == 1)) * 0.7,
                        vibrato_rate: 5.0,
                        vibrato_depth: 0.15,
                        ..osc(if variant == 2 {
                            Wave::Triangle
                        } else {
                            Wave::Sine
                        })
                    },
                );
            }
            d.noise(
                0.0,
                0.1,
                Wave::Noise,
                (High, 6000.0, 0.7, 0.8),
                [0.3, 0.2, 0.4, 0.4],
                0.5,
            );
            (room(0.7, 0.3), None)
        }
        Kind::Magic => {
            let root = d.range(600.0, 1000.0);
            let scale = d.pick(&[[0, 2, 4, 7, 9], [0, 2, 4, 6, 7], [0, 1, 5, 7, 8]]);
            let count = d.rng.usize(7..13);
            let material = [Material::Glass, Material::Bell, Material::Vibraphone][variant];
            for i in 0..count {
                let step = scale[d.rng.usize(..5)] + 12 * (i as i32 / 5);
                let at = i as f64 * d.range(0.035, 0.07);
                let gain = d.range(0.3, 0.6);
                d.struck(at, gain, material, up(root, step), 0.6);
            }
            let sweep = d.range(1.5, 3.0);
            d.noise(
                0.0,
                0.25,
                Wave::Pink,
                (Band, 900.0, 3.0, sweep),
                [0.2, 0.1, 0.8, 0.4],
                0.45,
            );
            (room(0.75, 0.3), echo(0.13, 0.35, 0.2))
        }
        Kind::Teleport => {
            let root = d.range(150.0, 280.0);
            let filter = d.filter(Low, 1800.0, 3.0, 2.0);
            let rise = d.pick(&[24.0, 36.0, -30.0]);
            let r1 = d.pick(&[0.5, 1.5, 3.01]);
            let r2 = d.range(1.0, 4.0);
            let r3 = d.range(16.0, 34.0);
            d.layer(
                0.0,
                0.8,
                &[(root, 0.55)],
                [0.15, 0.1, 0.8, 0.2],
                Instrument {
                    slide: rise,
                    fm_ratio: r1,
                    fm_depth: r2,
                    tremolo_rate: r3,
                    tremolo_depth: 0.8,
                    filter,
                    unison: 3,
                    detune: 25.0,
                    ..osc([Wave::Sine, Wave::Saw, Wave::Triangle][variant])
                },
            );
            d.noise(
                0.05,
                0.35,
                Wave::Noise,
                (Band, 700.0, 4.0, 3.5),
                [0.3, 0.1, 0.7, 0.2],
                0.5,
            );
            d.thump(0.56, 0.7, 110.0, 0.2);
            (room(0.6, 0.25), echo(0.09, 0.45, 0.2))
        }
        Kind::Jump => {
            let root = d.range(160.0, 300.0);
            let shape = Instrument {
                slide: d.range(12.0, 24.0),
                duty: 0.3,
                ..osc([Wave::Triangle, Wave::Square, Wave::Sine][variant])
            };
            let length = d.range(0.13, 0.22);
            d.layer(0.0, 1.0, &[(root, length)], [0.006, 0.08, 0.5, 0.08], shape);
            d.noise(
                0.0,
                0.18,
                Wave::Noise,
                (Band, 1400.0, 1.0, 1.5),
                [0.01, 0.07, 0.0, 0.02],
                0.09,
            );
            (None, None)
        }
        Kind::Land => {
            let low = d.range(75.0, 130.0);
            d.thump(0.0, 1.0, low, 0.16);
            let cutoff = [1800.0, 900.0, 3500.0][variant];
            d.noise(
                0.0,
                0.6,
                Wave::Pink,
                (Low, cutoff, 0.7, -2.0),
                [0.002, 0.11, 0.0, 0.05],
                0.12,
            );
            (room(0.2, 0.1), None)
        }
        Kind::Step => {
            // Gravel, wood or grass: a heel followed by a softer toe.
            let (cutoff, q) = [(2600.0, 0.9), (700.0, 2.0), (4200.0, 0.6)][variant];
            let toe = d.range(0.055, 0.09);
            for (start, gain) in [(0.0, 1.0), (toe, 0.55)] {
                let tuned = cutoff * d.range(0.8, 1.25);
                d.noise(
                    start,
                    gain,
                    Wave::Pink,
                    (Band, tuned, q, -0.5),
                    [0.002, 0.05, 0.0, 0.02],
                    0.055,
                );
            }
            if variant == 1 {
                let hz = d.range(180.0, 260.0);
                d.struck(0.0, 0.4, Material::Wood, hz, 0.09);
            } else {
                let hz = d.range(70.0, 100.0);
                d.thump(0.0, 0.35, hz, 0.05);
            }
            (room(0.15, 0.08), None)
        }
        Kind::Door => {
            // A creak (slow stick-slip pulses), then the latch.
            let hz = d.range(38.0, 75.0);
            let filter = d.filter(Band, [900.0, 1400.0, 600.0][variant], 6.0, 0.7);
            let r4 = d.range(-5.0, 7.0);
            let r5 = d.range(3.0, 6.0);
            d.layer(
                0.0,
                0.7,
                &[(hz, 0.55)],
                [0.1, 0.1, 0.8, 0.1],
                Instrument {
                    slide: r4,
                    vibrato_rate: r5,
                    vibrato_depth: 2.0,
                    filter,
                    drive: 2.0,
                    ..osc(Wave::Saw)
                },
            );
            let shut = d.range(0.65, 0.8);
            d.thump(shut, 1.0, 120.0, 0.12);
            d.struck(shut, 0.6, Material::Wood, 240.0, 0.18);
            d.transient(shut + 0.015, 0.3, 3000.0, 0.02);
            (room(0.4, 0.18), None)
        }
        Kind::Laser => {
            let start = d.range(900.0, 2200.0);
            let shape = Instrument {
                slide: d.range(-48.0, -26.0),
                vibrato_rate: d.range(30.0, 75.0),
                vibrato_depth: d.range(0.3, 2.5),
                fm_ratio: if variant == 2 { 2.01 } else { 0.0 },
                fm_depth: if variant == 2 { d.range(1.0, 3.0) } else { 0.0 },
                drive: 1.5,
                ..osc([Wave::Saw, Wave::Square, Wave::Sine][variant])
            };
            let length = d.range(0.15, 0.3);
            d.layer(
                0.0,
                0.9,
                &[(start, length)],
                [0.002, 0.08, 0.35, 0.1],
                shape,
            );
            d.transient(0.0, 0.35, 4000.0, 0.02);
            (room(0.25, 0.1), echo(d.range(0.07, 0.13), 0.28, 0.2))
        }
        Kind::Blaster => {
            d.transient(0.0, 0.9, 1800.0, 0.025);
            let low = d.range(110.0, 180.0);
            d.thump(0.0, 1.0, low, 0.18);
            let filter = d.filter(Low, 5000.0, 2.5, -3.5);
            let zap = d.range(500.0, 900.0);
            d.layer(
                0.0,
                0.6,
                &[(zap, 0.2)],
                [0.001, 0.2, 0.0, 0.06],
                Instrument {
                    slide: -30.0,
                    unison: 3,
                    detune: 30.0 + 20.0 * variant as f64,
                    filter,
                    drive: 2.5,
                    ..osc(Wave::Saw)
                },
            );
            d.noise(
                0.02,
                0.3,
                Wave::Noise,
                (Band, 2000.0, 1.0, -2.0),
                [0.005, 0.25, 0.0, 0.1],
                0.28,
            );
            (room(0.45, 0.16), None)
        }
        Kind::Sword => {
            d.noise(
                0.0,
                0.6,
                Wave::Noise,
                (Band, 1200.0, 2.5, 2.4),
                [0.07, 0.07, 0.0, 0.03],
                0.14,
            );
            let hit = d.range(0.11, 0.15);
            let ring = d.range(650.0, 1250.0);
            d.transient(hit, 0.7, 4500.0, 0.015);
            d.struck(hit, 0.9, Material::Metal, ring, [0.9, 0.5, 1.4][variant]);
            let scrape = d.range(1.45, 1.55);
            d.struck(hit + 0.004, 0.4, Material::Glass, ring * scrape, 0.5);
            (room(0.4, 0.17), None)
        }
        Kind::Hit => {
            let cutoff = d.range(2000.0, 4200.0);
            d.noise(
                0.0,
                0.8,
                Wave::Noise,
                (Low, cutoff, 0.8, -3.0),
                [0.001, 0.08, 0.0, 0.04],
                0.1,
            );
            let low = d.range(120.0, 210.0);
            d.thump(0.0, 1.0, low, 0.13);
            match variant {
                0 => d.drum(0.0, 0.4, Drum::Snare, 180.0, 0.09),
                1 => d.struck(0.0, 0.4, Material::Wood, low * 2.4, 0.1),
                _ => d.transient(0.0, 0.5, 3000.0, 0.018),
            }
            (room(0.25, 0.1), None)
        }
        Kind::Explosion => {
            d.transient(0.0, 0.8, 900.0, 0.04);
            let cutoff = d.range(1400.0, 2800.0);
            let body = d.range(0.45, 0.75);
            d.noise(
                0.0,
                1.0,
                Wave::Pink,
                (Low, cutoff, 0.9, -4.0),
                [0.006, 0.3, 0.4, 0.8],
                body,
            );
            let low = d.range(60.0, 100.0);
            d.thump(0.0, 1.0, low, body + 0.2);
            d.noise(
                0.05,
                0.7,
                Wave::Brown,
                (Low, 500.0, 0.7, -1.0),
                [0.05, 0.4, 0.5, 1.1],
                body + 0.3,
            );
            // Debris falling after the blast.
            for _ in 0..3 + 2 * variant {
                let at = d.range(0.2, 1.1);
                let cutoff = d.range(900.0, 3800.0);
                d.noise(
                    at,
                    0.22,
                    Wave::Noise,
                    (Band, cutoff, 2.0, -1.0),
                    [0.001, 0.05, 0.0, 0.02],
                    0.05,
                );
            }
            (room(0.7, 0.24), None)
        }
        Kind::Whoosh => {
            let cutoff = d.range(300.0, 800.0);
            let sweep = d.pick(&[3.0, 4.0, -3.0]);
            let q = d.range(1.8, 3.5);
            let half = d.range(0.16, 0.32);
            let wave = [Wave::Noise, Wave::Pink, Wave::Noise][variant];
            d.noise(
                0.0,
                1.0,
                wave,
                (Band, cutoff, q, sweep),
                [half, 0.05, 0.9, half],
                half,
            );
            d.noise(
                0.02,
                0.4,
                Wave::Pink,
                (Low, cutoff, 0.7, sweep * 0.5),
                [half, 0.05, 0.8, half],
                half,
            );
            (room(0.3, 0.14), None)
        }
        Kind::Drop => {
            // A water drop is a quickly rising sine, the Minnaert bubble.
            let count = 1 + variant;
            let mut at = 0.0;
            for i in 0..count {
                let hz = d.range(500.0, 1300.0);
                let r6 = d.range(10.0, 19.0);
                d.layer(
                    at,
                    1.0 / (1.0 + i as f64 * 0.4),
                    &[(hz, 0.06)],
                    [0.002, 0.06, 0.0, 0.03],
                    Instrument {
                        slide: r6,
                        ..osc(Wave::Sine)
                    },
                );
                at += d.range(0.09, 0.2);
            }
            (room(0.8, 0.3), None)
        }
        Kind::Bubble => {
            let mut at = 0.0;
            for _ in 0..6 + 3 * variant {
                let hz = d.range(180.0, 700.0);
                let gain = d.range(0.4, 1.0);
                let r7 = d.range(7.0, 16.0);
                d.layer(
                    at,
                    gain,
                    &[(hz, 0.045)],
                    [0.004, 0.045, 0.0, 0.02],
                    Instrument {
                        slide: r7,
                        ..osc(Wave::Sine)
                    },
                );
                at += d.range(0.03, 0.11);
            }
            (room(0.3, 0.14), None)
        }
        Kind::Engine => {
            let root = d.range(42.0, 75.0);
            let filter = d.filter(Low, 750.0, 1.2, 1.5);
            let rev = d.range(10.0, 20.0);
            let r8 = d.range(22.0, 36.0);
            let r9 = d.range(0.08, 0.22);
            let r10 = d.range(12.0, 30.0);
            d.layer(
                0.0,
                1.0,
                &[(root, 1.3)],
                [0.08, 0.2, 0.85, 0.35],
                Instrument {
                    slide: rev,
                    tremolo_rate: r8,
                    tremolo_depth: 0.45,
                    noise: r9,
                    unison: 3,
                    detune: r10,
                    sub: 0.4 + 0.2 * variant as f64,
                    filter,
                    drive: 2.4,
                    ..osc(Wave::Saw)
                },
            );
            (room(0.25, 0.1), None)
        }
        Kind::Thunder => {
            d.transient(0.0, 0.7, 1500.0, 0.06);
            d.noise(
                0.0,
                0.8,
                Wave::Pink,
                (Low, 3000.0, 0.7, -4.5),
                [0.004, 0.4, 0.2, 0.8],
                0.5,
            );
            let mut at = 0.1;
            for _ in 0..4 + variant {
                let cutoff = d.range(180.0, 500.0);
                let gain = d.range(0.5, 1.0);
                let length = d.range(0.3, 0.8);
                d.noise(
                    at,
                    gain,
                    Wave::Brown,
                    (Low, cutoff, 0.7, -0.8),
                    [0.06, 0.3, 0.5, 0.9],
                    length,
                );
                at += d.range(0.2, 0.55);
            }
            (room(0.9, 0.3), None)
        }
    }
}

pub fn generate(kind: Kind, mood: Mood, seed: &str) -> Score {
    let mut rng = fastrand::Rng::with_seed(seed_from(seed) ^ seed_from(kind.name()));
    let character = mood.character();
    let pitch = character.pitch * (0.9 + 0.22 * rng.f64());
    let time = character.length * (0.85 + 0.3 * rng.f64());
    let mut design = Design {
        rng,
        mood: character,
        tracks: Vec::new(),
        pitch,
        time,
    };
    let (mut reverb, echo) = build(&mut design, kind);
    if character.space > 0.0 {
        let r = reverb.get_or_insert(Reverb {
            room: 0.5,
            mix: 0.0,
            damp: 0.5,
        });
        r.room = (r.room + character.space).min(1.0);
        r.mix = (r.mix + character.space * 0.6).min(0.6);
    }
    Score {
        name: kind.name().to_owned(),
        bpm: 60.0,
        tracks: design.tracks,
        reverb,
        echo,
        ..Score::default()
    }
}
