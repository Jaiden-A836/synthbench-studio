//! Feelings and what they mean musically and sonically. Tempo and energy follow
//! arousal; mode and brightness follow valence.

use clap::ValueEnum;

use crate::theory::Mode;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, ValueEnum)]
pub enum Mood {
    #[default]
    Neutral,
    Happy,
    Energetic,
    Epic,
    Calm,
    Dreamy,
    Romantic,
    Nostalgic,
    Sad,
    Mysterious,
    Tense,
    Dark,
}

/// Multipliers are relative to the neutral version of a style.
#[derive(Debug, Clone, Copy)]
pub struct Character {
    pub tempo: f64,
    /// Filter cutoffs.
    pub brightness: f64,
    /// Note and drum density, 0 to 1.
    pub density: f64,
    pub velocity: f64,
    /// Added reverb.
    pub space: f64,
    /// Pitch of sound effects.
    pub pitch: f64,
    /// Length of sound effects.
    pub length: f64,
    pub drive: f64,
    /// Octaves the melody moves.
    pub register: i32,
    /// Empty means the style picks.
    pub modes: &'static [Mode],
}

impl Mood {
    pub fn name(self) -> &'static str {
        match self {
            Self::Neutral => "neutral",
            Self::Happy => "happy",
            Self::Energetic => "energetic",
            Self::Epic => "epic",
            Self::Calm => "calm",
            Self::Dreamy => "dreamy",
            Self::Romantic => "romantic",
            Self::Nostalgic => "nostalgic",
            Self::Sad => "sad",
            Self::Mysterious => "mysterious",
            Self::Tense => "tense",
            Self::Dark => "dark",
        }
    }

    pub fn character(self) -> Character {
        use Mode::{Dorian, HarmonicMinor, Lydian, Major, Minor, Mixolydian, Phrygian};
        let base = Character {
            tempo: 1.0,
            brightness: 1.0,
            density: 0.6,
            velocity: 1.0,
            space: 0.0,
            pitch: 1.0,
            length: 1.0,
            drive: 1.0,
            register: 0,
            modes: &[],
        };
        match self {
            Self::Neutral => base,
            Self::Happy => Character {
                tempo: 1.1,
                brightness: 1.3,
                density: 0.7,
                pitch: 1.15,
                length: 0.9,
                modes: &[Major, Lydian, Mixolydian],
                ..base
            },
            Self::Energetic => Character {
                tempo: 1.25,
                brightness: 1.4,
                density: 0.95,
                velocity: 1.05,
                pitch: 1.1,
                length: 0.75,
                drive: 1.3,
                modes: &[Mixolydian, Major, Dorian],
                ..base
            },
            Self::Epic => Character {
                tempo: 1.0,
                density: 0.85,
                velocity: 1.1,
                space: 0.2,
                pitch: 0.75,
                length: 1.5,
                drive: 1.3,
                modes: &[Minor, Dorian, Mixolydian],
                ..base
            },
            Self::Calm => Character {
                tempo: 0.8,
                brightness: 0.7,
                density: 0.3,
                velocity: 0.75,
                space: 0.12,
                pitch: 0.95,
                length: 1.2,
                drive: 0.8,
                modes: &[Major, Lydian],
                ..base
            },
            Self::Dreamy => Character {
                tempo: 0.82,
                brightness: 0.85,
                density: 0.4,
                velocity: 0.8,
                space: 0.3,
                length: 1.4,
                register: 1,
                modes: &[Lydian, Major],
                ..base
            },
            Self::Romantic => Character {
                tempo: 0.85,
                brightness: 0.85,
                density: 0.45,
                velocity: 0.85,
                space: 0.15,
                length: 1.2,
                modes: &[Major, Minor],
                ..base
            },
            Self::Nostalgic => Character {
                tempo: 0.9,
                brightness: 0.65,
                density: 0.5,
                velocity: 0.85,
                space: 0.12,
                modes: &[Dorian, Mixolydian, Major],
                ..base
            },
            Self::Sad => Character {
                tempo: 0.72,
                brightness: 0.6,
                density: 0.3,
                velocity: 0.75,
                space: 0.18,
                pitch: 0.8,
                length: 1.35,
                modes: &[Minor, Dorian],
                ..base
            },
            Self::Mysterious => Character {
                tempo: 0.82,
                brightness: 0.7,
                density: 0.35,
                velocity: 0.8,
                space: 0.25,
                pitch: 0.9,
                length: 1.3,
                modes: &[Dorian, Phrygian, HarmonicMinor],
                ..base
            },
            Self::Tense => Character {
                tempo: 1.12,
                brightness: 0.9,
                density: 0.8,
                pitch: 0.92,
                drive: 1.2,
                register: -1,
                modes: &[Phrygian, HarmonicMinor],
                ..base
            },
            Self::Dark => Character {
                tempo: 0.85,
                brightness: 0.45,
                density: 0.5,
                space: 0.2,
                pitch: 0.65,
                length: 1.35,
                drive: 1.5,
                register: -1,
                modes: &[Phrygian, Minor, HarmonicMinor],
                ..base
            },
        }
    }
}
