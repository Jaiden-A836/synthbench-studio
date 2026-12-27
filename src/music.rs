//! Composes a short piece from a style and a seed: chords, bass, melody and drums.

use anyhow::{bail, Result};
use clap::ValueEnum;

use crate::score::{Echo, Filter, FilterKind, Instrument, Reverb, Score, Track, Wave};
use crate::seed_from;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Style {
    Chiptune,
    Lofi,
    Synthwave,
    Ambient,
}

impl Style {
    pub fn name(self) -> &'static str {
        match self {
            Self::Chiptune => "chiptune",
            Self::Lofi => "lofi",
            Self::Synthwave => "synthwave",
            Self::Ambient => "ambient",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Key {
    /// Semitones above C.
    pub tonic: i32,
    pub minor: bool,
}

impl std::str::FromStr for Key {
    type Err = anyhow::Error;

    /// Accepts `C`, `F#`, `Bb`, `Am`, `C#m`.
    fn from_str(text: &str) -> Result<Self> {
        let (root, minor) = match text.strip_suffix('m') {
            Some(root) => (root, true),
            None => (text, false),
        };
        let names = [
            "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
        ];
        let flats = [
            "C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B",
        ];
        let found = (0..12)
            .find(|&i| names[i].eq_ignore_ascii_case(root) || flats[i].eq_ignore_ascii_case(root));
        match found {
            Some(tonic) => Ok(Self {
                tonic: tonic as i32,
                minor,
            }),
            None => bail!("unknown key {text:?}; use for example C, F#, Bb or Am"),
        }
    }
}

impl Key {
    /// MIDI note of a scale degree; degrees past 6 continue into higher octaves.
    fn midi(self, degree: i32, octave: i32) -> i32 {
        let steps = if self.minor {
            [0, 2, 3, 5, 7, 8, 10]
        } else {
            [0, 2, 4, 5, 7, 9, 11]
        };
        (octave + 1 + degree.div_euclid(7)) * 12 + self.tonic + steps[degree.rem_euclid(7) as usize]
    }
}

const NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

fn pitch(midi: i32) -> String {
    format!(
        "{}{}",
        NAMES[midi.rem_euclid(12) as usize],
        midi.div_euclid(12) - 1
    )
}

/// Four-chord loops as scale degrees.
const MAJOR: [[i32; 4]; 4] = [[0, 4, 5, 3], [0, 5, 3, 4], [1, 4, 0, 5], [0, 3, 4, 3]];
const MINOR: [[i32; 4]; 4] = [[0, 5, 2, 6], [0, 3, 6, 2], [0, 6, 5, 6], [0, 3, 4, 0]];

/// Melody rhythms for one bar of four beats.
const RHYTHMS: [&[f64]; 5] = [
    &[1.0, 0.5, 0.5, 1.0, 1.0],
    &[0.5, 0.5, 0.5, 0.5, 2.0],
    &[1.5, 0.5, 1.0, 1.0],
    &[0.75, 0.75, 0.5, 2.0],
    &[2.0, 1.0, 0.5, 0.5],
];

struct Setup {
    bpm: f64,
    minor: bool,
    lead: Instrument,
    chords: Instrument,
    bass: Instrument,
    drums: bool,
    /// Beats each chord note group is held before repeating.
    pulse: f64,
    reverb: Reverb,
}

fn voice(wave: Wave, adsr: [f64; 4], cutoff: f64) -> Instrument {
    let [attack, decay, sustain, release] = adsr;
    Instrument {
        wave,
        attack,
        decay,
        sustain,
        release,
        filter: Some(Filter {
            cutoff,
            ..Filter::default()
        }),
        ..Instrument::default()
    }
}

fn setup(style: Style) -> Setup {
    use Wave::{Saw, Sine, Square, Triangle};
    let room = |room, mix| Reverb { room, mix };
    match style {
        Style::Chiptune => Setup {
            bpm: 138.0,
            minor: false,
            lead: Instrument {
                duty: 0.25,
                ..voice(Square, [0.004, 0.08, 0.6, 0.05], 9000.0)
            },
            chords: voice(Square, [0.004, 0.1, 0.3, 0.03], 3500.0),
            bass: voice(Triangle, [0.004, 0.1, 0.8, 0.04], 2000.0),
            drums: true,
            pulse: 0.5,
            reverb: room(0.2, 0.06),
        },
        Style::Lofi => Setup {
            bpm: 78.0,
            minor: true,
            lead: Instrument {
                vibrato_rate: 5.0,
                vibrato_depth: 0.12,
                ..voice(Triangle, [0.015, 0.3, 0.45, 0.25], 2600.0)
            },
            chords: Instrument {
                detune: 9.0,
                tremolo_rate: 4.5,
                tremolo_depth: 0.25,
                ..voice(Triangle, [0.02, 0.5, 0.5, 0.3], 1400.0)
            },
            bass: voice(Sine, [0.01, 0.2, 0.7, 0.1], 900.0),
            drums: true,
            pulse: 2.0,
            reverb: room(0.4, 0.16),
        },
        Style::Synthwave => Setup {
            bpm: 104.0,
            minor: true,
            lead: Instrument {
                detune: 14.0,
                vibrato_rate: 5.5,
                vibrato_depth: 0.15,
                ..voice(Saw, [0.02, 0.2, 0.6, 0.2], 3800.0)
            },
            chords: Instrument {
                detune: 18.0,
                ..voice(Saw, [0.08, 0.4, 0.6, 0.3], 1800.0)
            },
            bass: Instrument {
                drive: 1.8,
                ..voice(Saw, [0.004, 0.12, 0.5, 0.05], 700.0)
            },
            drums: true,
            pulse: 4.0,
            reverb: room(0.55, 0.18),
        },
        Style::Ambient => Setup {
            bpm: 62.0,
            minor: false,
            lead: Instrument {
                fm_ratio: 3.0,
                fm_depth: 1.2,
                ..voice(Sine, [0.02, 1.2, 0.2, 1.5], 6000.0)
            },
            chords: Instrument {
                detune: 11.0,
                filter: Some(Filter {
                    kind: FilterKind::Low,
                    cutoff: 900.0,
                    lfo_rate: 0.08,
                    lfo_depth: 0.7,
                    ..Filter::default()
                }),
                ..voice(Saw, [1.2, 0.5, 0.8, 1.8], 900.0)
            },
            bass: voice(Sine, [0.4, 0.5, 0.8, 1.0], 600.0),
            drums: false,
            pulse: 4.0,
            reverb: room(0.9, 0.4),
        },
    }
}

fn track(instrument: Instrument, notes: Vec<String>, gain: f64, pan: f64) -> Track {
    Track {
        instrument,
        notes: notes.join(" "),
        gain,
        pan,
        ..Track::default()
    }
}

/// Chord tones on strong beats, small steps between them.
fn melody(rng: &mut fastrand::Rng, key: Key, chords: &[i32], sparse: bool) -> Vec<String> {
    // Two rhythms per piece make the phrases recognizable.
    let motif = [rng.usize(..RHYTHMS.len()), rng.usize(..RHYTHMS.len())];
    let mut degree = chords[0];
    let mut notes = Vec::new();
    for (bar, &chord) in chords.iter().enumerate() {
        let mut beat = 0.0;
        for &length in RHYTHMS[motif[bar % 2]] {
            if beat % 2.0 == 0.0 {
                let tones = [chord, chord + 2, chord + 4, chord + 7];
                degree = *tones
                    .iter()
                    .min_by_key(|&&t| ((t - degree).abs(), rng.u8(..)))
                    .unwrap_or(&chord);
            } else {
                degree += [-2, -1, -1, 1, 1, 2][rng.usize(..6)];
            }
            degree = degree.clamp(-2, 11);
            let resting = sparse && rng.f64() < 0.4;
            notes.push(if resting {
                format!("r:{length}")
            } else {
                format!("{}:{length}", pitch(key.midi(degree, 5)))
            });
            beat += length;
        }
    }
    // The last note resolves to the tonic.
    if let Some(last) = notes.last_mut() {
        let length = last.split(':').nth(1).unwrap_or("1").to_owned();
        *last = format!("{}:{length}", pitch(key.midi(0, 5)));
    }
    notes
}

fn drums(bars: u32) -> Vec<Track> {
    let hit = |wave, decay, cutoff, kind, slide| Instrument {
        wave,
        attack: 0.001,
        decay,
        sustain: 0.0,
        release: 0.02,
        slide,
        filter: Some(Filter {
            kind,
            cutoff,
            ..Filter::default()
        }),
        ..Instrument::default()
    };
    let bar = |instrument, pattern: &str, gain, pan| Track {
        instrument,
        notes: pattern.to_owned(),
        gain,
        pan,
        repeat: bars,
        ..Track::default()
    };
    vec![
        bar(
            hit(Wave::Sine, 0.16, 4000.0, FilterKind::Low, -30.0),
            "150hz:0.25 r:1.75 150hz:0.25 r:0.5 150hz:0.25@0.6 r:1",
            1.0,
            0.0,
        ),
        bar(
            hit(Wave::Noise, 0.12, 2200.0, FilterKind::Band, 0.0),
            "r:1 100hz:1 r:1 100hz:1",
            0.7,
            0.1,
        ),
        bar(
            hit(Wave::Noise, 0.035, 8000.0, FilterKind::High, 0.0),
            "100hz:0.5 100hz:0.5@0.5 100hz:0.5 100hz:0.5@0.5 100hz:0.5 100hz:0.5@0.5 100hz:0.5 100hz:0.5@0.5",
            0.22,
            -0.25,
        ),
    ]
}

pub fn compose(style: Style, seed: &str, bars: u32, key: Option<Key>, bpm: Option<f64>) -> Score {
    let mut rng = fastrand::Rng::with_seed(seed_from(seed) ^ seed_from(style.name()));
    let s = setup(style);
    let key = key.unwrap_or_else(|| Key {
        tonic: rng.i32(0..12),
        minor: s.minor,
    });
    let loops = if key.minor { MINOR } else { MAJOR };
    let progression = loops[rng.usize(..loops.len())];
    let chords: Vec<i32> = (0..bars as usize).map(|b| progression[b % 4]).collect();

    let mut pads = Vec::new();
    let mut bass = Vec::new();
    for &chord in &chords {
        let triad = [0, 2, 4]
            .map(|step| pitch(key.midi(chord + step, 4)))
            .join("+");
        for _ in 0..(4.0 / s.pulse) as u32 {
            pads.push(format!("{triad}:{}", s.pulse));
        }
        let root = pitch(key.midi(chord, 2));
        match style {
            Style::Ambient => bass.push(format!("{root}:4")),
            Style::Lofi => bass.push(format!("{root}:2.5 r:0.5 {root}:1@0.7")),
            _ => {
                let octave = pitch(key.midi(chord, 3));
                bass.extend((0..4).map(|_| format!("{root}:0.5 {octave}:0.5@0.7")));
            }
        }
    }

    let lead = melody(&mut rng, key, &chords, style == Style::Ambient);
    let mut tracks = vec![
        track(s.lead, lead, 0.55, 0.15),
        track(s.chords, pads, 0.35, -0.2),
        track(s.bass, bass, 0.6, 0.0),
    ];
    if s.drums {
        tracks.extend(drums(bars));
    }
    Score {
        name: style.name().to_owned(),
        bpm: bpm.unwrap_or(s.bpm),
        tracks,
        echo: Some(Echo {
            beats: 0.75,
            feedback: 0.3,
            mix: 0.12,
        }),
        reverb: Some(s.reverb),
        ..Score::default()
    }
}
