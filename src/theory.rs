//! Scales, keys, chords, progressions and voice leading.

use anyhow::{bail, Result};

pub const NOTE_NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Major,
    Minor,
    Dorian,
    Phrygian,
    Lydian,
    Mixolydian,
    HarmonicMinor,
    Locrian,
    MelodicMinor,
    PhrygianDominant,
    LydianDominant,
    HungarianMinor,
    DoubleHarmonic,
    UkrainianDorian,
}

impl Mode {
    pub const ALL: [Self; 14] = [
        Self::Major,
        Self::Minor,
        Self::Dorian,
        Self::Phrygian,
        Self::Lydian,
        Self::Mixolydian,
        Self::HarmonicMinor,
        Self::Locrian,
        Self::MelodicMinor,
        Self::PhrygianDominant,
        Self::LydianDominant,
        Self::HungarianMinor,
        Self::DoubleHarmonic,
        Self::UkrainianDorian,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Major => "major",
            Self::Minor => "minor",
            Self::Dorian => "dorian",
            Self::Phrygian => "phrygian",
            Self::Lydian => "lydian",
            Self::Mixolydian => "mixolydian",
            Self::HarmonicMinor => "harmonic minor",
            Self::Locrian => "locrian",
            Self::MelodicMinor => "melodic minor",
            Self::PhrygianDominant => "phrygian dominant",
            Self::LydianDominant => "lydian dominant",
            Self::HungarianMinor => "hungarian minor",
            Self::DoubleHarmonic => "double harmonic",
            Self::UkrainianDorian => "ukrainian dorian",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Major => "maj",
            Self::Minor => "min",
            Self::Dorian => "dor",
            Self::Phrygian => "phr",
            Self::Lydian => "lyd",
            Self::Mixolydian => "mix",
            Self::HarmonicMinor => "harm",
            Self::Locrian => "loc",
            Self::MelodicMinor => "mel",
            Self::PhrygianDominant => "phrdom",
            Self::LydianDominant => "lyddom",
            Self::HungarianMinor => "hung",
            Self::DoubleHarmonic => "dbl",
            Self::UkrainianDorian => "ukr",
        }
    }

    /// Reads a comma-separated list of short codes such as `min,dor`.
    pub fn list(text: &str) -> Vec<Self> {
        text.split(',')
            .filter_map(|code| Self::ALL.into_iter().find(|m| m.code() == code))
            .collect()
    }

    pub fn steps(self) -> [i32; 7] {
        match self {
            Self::Major => [0, 2, 4, 5, 7, 9, 11],
            Self::Minor => [0, 2, 3, 5, 7, 8, 10],
            Self::Dorian => [0, 2, 3, 5, 7, 9, 10],
            Self::Phrygian => [0, 1, 3, 5, 7, 8, 10],
            Self::Lydian => [0, 2, 4, 6, 7, 9, 11],
            Self::Mixolydian => [0, 2, 4, 5, 7, 9, 10],
            Self::HarmonicMinor => [0, 2, 3, 5, 7, 8, 11],
            Self::Locrian => [0, 1, 3, 5, 6, 8, 10],
            Self::MelodicMinor => [0, 2, 3, 5, 7, 9, 11],
            Self::PhrygianDominant => [0, 1, 4, 5, 7, 8, 10],
            Self::LydianDominant => [0, 2, 4, 6, 7, 9, 10],
            Self::HungarianMinor => [0, 2, 3, 6, 7, 8, 11],
            Self::DoubleHarmonic => [0, 1, 4, 5, 7, 8, 11],
            Self::UkrainianDorian => [0, 2, 3, 6, 7, 9, 10],
        }
    }

    pub fn is_minor(self) -> bool {
        self.steps()[2] == 3
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Key {
    /// Semitones above C.
    pub tonic: i32,
    pub mode: Mode,
}

impl std::str::FromStr for Key {
    type Err = anyhow::Error;

    /// Accepts `C`, `F#`, `Bb`, `Am`, `C#m`.
    fn from_str(text: &str) -> Result<Self> {
        let (root, mode) = match text.strip_suffix('m') {
            Some(root) => (root, Mode::Minor),
            None => (text, Mode::Major),
        };
        let flats = [
            "C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B",
        ];
        let found = (0..12).find(|&i| {
            NOTE_NAMES[i].eq_ignore_ascii_case(root) || flats[i].eq_ignore_ascii_case(root)
        });
        match found {
            Some(tonic) => Ok(Self {
                tonic: tonic as i32,
                mode,
            }),
            None => bail!("unknown key {text:?}; use for example C, F#, Bb or Am"),
        }
    }
}

impl Key {
    /// MIDI note of a scale degree; degrees past 6 continue into higher octaves.
    pub fn midi(self, degree: i32, octave: i32) -> i32 {
        (octave + 1 + degree.div_euclid(7)) * 12
            + self.tonic
            + self.mode.steps()[degree.rem_euclid(7) as usize]
    }

    pub fn name(self) -> String {
        format!("{} {}", NOTE_NAMES[self.tonic as usize], self.mode.name())
    }

    /// The notes of the chord on a degree, `size` of them stacked in thirds.
    pub fn chord(self, degree: i32, size: usize, octave: i32) -> Vec<i32> {
        // Minor keys borrow the raised seventh for a proper dominant.
        let raise = self.mode == Mode::Minor && degree.rem_euclid(7) == 4;
        (0..size)
            .map(|i| {
                let note = self.midi(degree + 2 * i as i32, octave);
                if raise && i == 1 {
                    note + 1
                } else {
                    note
                }
            })
            .collect()
    }

    fn diminished(self, degree: i32) -> bool {
        self.midi(degree + 4, 4) - self.midi(degree, 4) == 6
    }
}

pub fn note_name(midi: i32) -> String {
    format!(
        "{}{}",
        NOTE_NAMES[midi.rem_euclid(12) as usize],
        midi.div_euclid(12) - 1
    )
}

/// Likely next chords for each degree, most usual first.
const NEXT: [&[i32]; 7] = [
    &[3, 4, 5, 1, 2, 6],
    &[4, 3, 6, 0],
    &[5, 3, 1],
    &[4, 0, 1, 5, 6],
    &[0, 5, 3, 0],
    &[3, 1, 4, 2],
    &[0, 2, 5, 3],
];

/// A random walk over functional harmony that ends ready to return home.
pub fn progression(rng: &mut fastrand::Rng, key: Key, length: usize, start: i32) -> Vec<i32> {
    let mut chords = vec![start];
    while chords.len() < length {
        let current = chords[chords.len() - 1];
        let options = NEXT[current as usize];
        // Squaring the random number favors the usual moves.
        let pick = (rng.f64().powf(1.6) * options.len() as f64) as usize;
        let mut next = options[pick.min(options.len() - 1)];
        if key.diminished(next) {
            next = (next + 2) % 7;
        }
        if next != current {
            chords.push(next);
        }
    }
    if length >= 4 {
        // Cadence: dominant when the scale has a good one, else flat seven or four.
        let cadences: &[i32] = match key.mode {
            Mode::Dorian | Mode::Mixolydian | Mode::UkrainianDorian => &[3, 6],
            Mode::Phrygian | Mode::PhrygianDominant | Mode::DoubleHarmonic | Mode::Locrian => {
                &[1, 6]
            }
            _ => &[4, 4, 3],
        };
        let mut last = cadences[rng.usize(..cadences.len())];
        if key.diminished(last) {
            last = 3;
        }
        chords[length - 1] = last;
    }
    chords
}

/// The inversion of `chord` that moves the voices least from `previous`.
pub fn voice_lead(chord: &[i32], previous: &[i32], center: i32) -> Vec<i32> {
    let mut best: Option<(i32, Vec<i32>)> = None;
    for inversion in 0..chord.len() {
        for shift in [-24, -12, 0, 12] {
            let mut notes: Vec<i32> = chord
                .iter()
                .enumerate()
                .map(|(i, &n)| n + shift + if i < inversion { 12 } else { 0 })
                .collect();
            notes.sort_unstable();
            let middle = notes.iter().sum::<i32>() / notes.len() as i32;
            let motion: i32 = notes
                .iter()
                .map(|n| previous.iter().map(|p| (n - p).abs()).min().unwrap_or(0))
                .sum();
            let cost = motion * 2 + (middle - center).abs();
            if best.as_ref().is_none_or(|(c, _)| cost < *c) {
                best = Some((cost, notes));
            }
        }
    }
    best.map_or_else(|| chord.to_vec(), |(_, notes)| notes)
}
