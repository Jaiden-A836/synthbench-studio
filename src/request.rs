//! What to generate, shared by the command line and the window, including a
//! keyword reading of a plain-language description.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use clap::ValueEnum;

use crate::mood::Mood;
use crate::music::{self, Style};
use crate::score::Score;
use crate::{ambience, seed_from, sfx};

#[derive(Debug, Clone)]
pub enum Request {
    Sfx {
        kind: sfx::Kind,
        mood: Mood,
    },
    Music(music::Options),
    Ambience {
        kind: ambience::Kind,
        mood: Mood,
        seconds: f64,
        looped: bool,
    },
}

impl Request {
    pub fn score(&self, seed: &str) -> Score {
        match self {
            Self::Sfx { kind, mood } => sfx::generate(*kind, *mood, seed),
            Self::Music(options) => music::compose(options, seed),
            Self::Ambience {
                kind,
                mood,
                seconds,
                looped,
            } => ambience::generate(*kind, *mood, seed, *seconds, *looped),
        }
    }
}

/// A short fresh seed, different on every call.
pub fn random_seed() -> String {
    static CALLS: AtomicU64 = AtomicU64::new(0);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let call = CALLS.fetch_add(1, Ordering::Relaxed);
    let mixed = seed_from(&format!("{now}-{}-{call}", std::process::id()));
    format!("{:08x}", mixed >> 32 ^ mixed & 0xffff_ffff)
}

const MOODS: &[(&str, Mood)] = &[
    ("happy", Mood::Happy),
    ("joy", Mood::Happy),
    ("cheerful", Mood::Happy),
    ("upbeat", Mood::Happy),
    ("fun", Mood::Happy),
    ("energetic", Mood::Energetic),
    ("excit", Mood::Energetic),
    ("fast", Mood::Energetic),
    ("hype", Mood::Energetic),
    ("battle", Mood::Energetic),
    ("epic", Mood::Epic),
    ("heroic", Mood::Epic),
    ("huge", Mood::Epic),
    ("triumph", Mood::Epic),
    ("calm", Mood::Calm),
    ("relax", Mood::Calm),
    ("peace", Mood::Calm),
    ("chill", Mood::Calm),
    ("cozy", Mood::Calm),
    ("soft", Mood::Calm),
    ("gentle", Mood::Calm),
    ("dream", Mood::Dreamy),
    ("float", Mood::Dreamy),
    ("magical", Mood::Dreamy),
    ("romantic", Mood::Romantic),
    ("love", Mood::Romantic),
    ("warm", Mood::Romantic),
    ("nostalg", Mood::Nostalgic),
    ("memor", Mood::Nostalgic),
    ("retro", Mood::Nostalgic),
    ("sad", Mood::Sad),
    ("melanchol", Mood::Sad),
    ("lonely", Mood::Sad),
    ("grief", Mood::Sad),
    ("myster", Mood::Mysterious),
    ("curious", Mood::Mysterious),
    ("eerie", Mood::Mysterious),
    ("tense", Mood::Tense),
    ("suspense", Mood::Tense),
    ("anxious", Mood::Tense),
    ("danger", Mood::Tense),
    ("chase", Mood::Tense),
    ("dark", Mood::Dark),
    ("evil", Mood::Dark),
    ("scary", Mood::Dark),
    ("horror", Mood::Dark),
    ("angry", Mood::Dark),
];

/// Words that mean a kind the lists do not name.
const SFX_WORDS: &[(&str, sfx::Kind)] = &[
    ("button", sfx::Kind::Click),
    ("success", sfx::Kind::Confirm),
    ("fail", sfx::Kind::Error),
    ("wrong", sfx::Kind::Error),
    ("notification", sfx::Kind::Notify),
    ("pickup", sfx::Kind::Coin),
    ("spell", sfx::Kind::Magic),
    ("portal", sfx::Kind::Teleport),
    ("footstep", sfx::Kind::Step),
    ("shot", sfx::Kind::Blaster),
    ("gun", sfx::Kind::Blaster),
    ("slash", sfx::Kind::Sword),
    ("punch", sfx::Kind::Hit),
    ("boom", sfx::Kind::Explosion),
    ("swoosh", sfx::Kind::Whoosh),
    ("siren", sfx::Kind::Alarm),
];

const AMBIENCE_WORDS: &[(&str, ambience::Kind)] = &[
    ("beach", ambience::Kind::Ocean),
    ("sea", ambience::Kind::Ocean),
    ("waves", ambience::Kind::Ocean),
    ("river", ambience::Kind::Stream),
    ("creek", ambience::Kind::Stream),
    ("campfire", ambience::Kind::Fire),
    ("fireplace", ambience::Kind::Fire),
    ("jungle", ambience::Kind::Forest),
    ("birds", ambience::Kind::Forest),
    ("crickets", ambience::Kind::Night),
    ("dungeon", ambience::Kind::Cave),
    ("street", ambience::Kind::City),
    ("traffic", ambience::Kind::City),
    ("thunderstorm", ambience::Kind::Storm),
];

const STYLE_WORDS: &[(&str, Style)] = &[
    ("orchestra", Style::Cinematic),
    ("film", Style::Cinematic),
    ("lo-fi", Style::Lofi),
    ("study", Style::Lofi),
    ("80s", Style::Synthwave),
    ("neon", Style::Synthwave),
    ("8-bit", Style::Chiptune),
    ("8bit", Style::Chiptune),
    ("arcade", Style::Chiptune),
    ("meditat", Style::Ambient),
    ("swing", Style::Jazz),
    ("baroque", Style::Classical),
];

/// Reads a description such as "sad rainy piano at night". Words it does not
/// know are ignored; the result says what was understood.
pub fn from_description(text: &str) -> (Request, String) {
    let text = text.to_lowercase();
    let words: Vec<&str> = text
        .split(|c: char| !(c.is_alphanumeric() || c == '-'))
        .filter(|w| !w.is_empty())
        .collect();
    // A word matches a term it starts with, so "rainy" finds "rain".
    let has = |term: &str| {
        words
            .iter()
            .any(|w| *w == term || term.len() > 3 && w.starts_with(term))
    };
    let mood = MOODS
        .iter()
        .find(|(term, _)| has(term))
        .map_or(Mood::Neutral, |m| m.1);
    let style = Style::value_variants()
        .iter()
        .copied()
        .find(|s| has(s.name()))
        .or_else(|| STYLE_WORDS.iter().find(|w| has(w.0)).map(|w| w.1));
    let instruments: Vec<&str> = crate::instruments::NAMES
        .into_iter()
        .filter(|name| name.split('_').any(|part| part.len() > 3 && has(part)))
        .collect();
    let scene = AMBIENCE_WORDS
        .iter()
        .find(|w| has(w.0))
        .map(|w| w.1)
        .or_else(|| {
            ambience::Kind::value_variants()
                .iter()
                .copied()
                .find(|k| has(k.name()))
        });
    let effect = sfx::Kind::value_variants()
        .iter()
        .copied()
        .find(|k| has(k.name()))
        .or_else(|| SFX_WORDS.iter().find(|w| has(w.0)).map(|w| w.1));
    let musical = style.is_some()
        || !instruments.is_empty()
        || ["music", "song", "tune", "melody", "theme", "track", "beat"]
            .iter()
            .any(|w| has(w));
    let soundscape = [
        "ambience",
        "ambient-sound",
        "atmosphere",
        "background",
        "soundscape",
    ]
    .iter()
    .any(|w| has(w));

    if !musical {
        if let Some(kind) = effect.filter(|_| !soundscape) {
            let request = Request::Sfx { kind, mood };
            let heard = format!("{} effect, {} mood", kind.name(), mood.name());
            return (request, heard);
        }
        if let Some(kind) = scene {
            let request = Request::Ambience {
                kind,
                mood,
                seconds: 20.0,
                looped: false,
            };
            let heard = format!("{} ambience, {} mood", kind.name(), mood.name());
            return (request, heard);
        }
    }
    let style = style.unwrap_or(match mood {
        Mood::Calm | Mood::Dreamy => Style::Ambient,
        Mood::Energetic => Style::Synthwave,
        Mood::Nostalgic => Style::Lofi,
        Mood::Happy => Style::Pop,
        Mood::Romantic => Style::Classical,
        _ => Style::Cinematic,
    });
    let options = music::Options {
        style,
        mood,
        lead: instruments.first().map(|&s| s.to_owned()),
        chords: instruments.get(1).map(|&s| s.to_owned()),
        ..music::Options::default()
    };
    let mut heard = format!("{} music, {} mood", style.name(), mood.name());
    if !instruments.is_empty() {
        heard = format!("{heard}, {}", instruments.join(" + "));
    }
    (Request::Music(options), heard)
}
