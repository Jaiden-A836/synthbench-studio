//! What to generate, shared by the command line and the window, including a
//! keyword reading of a plain-language description.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use clap::ValueEnum;

use crate::mood::Mood;
use crate::music::{self, Style};
use crate::score::Score;
use crate::{ambience, instruments, seed_from, sfx};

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
        /// Other scenes layered on top.
        with: Vec<ambience::Kind>,
    },
}

impl Request {
    pub fn score(&self, seed: &str) -> Score {
        self.arrange(seed, false)
    }

    pub(crate) fn arrange(&self, seed: &str, cyclic: bool) -> Score {
        match self {
            Self::Sfx { kind, mood } => sfx::generate(*kind, *mood, seed),
            Self::Music(options) => music::arrange(options, seed, cyclic),
            Self::Ambience {
                kind,
                mood,
                seconds,
                looped,
                with,
            } => {
                let kinds: Vec<_> = std::iter::once(*kind).chain(with.iter().copied()).collect();
                ambience::mix(&kinds, *mood, seed, *seconds, cyclic || *looped)
            }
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

/// The words of a description.
struct Words(Vec<String>);

impl Words {
    fn new(text: &str) -> Self {
        Self(
            text.to_lowercase()
                .split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '&'))
                .filter(|w| !w.is_empty())
                .map(str::to_owned)
                .collect(),
        )
    }

    /// A word matches a term it starts with, so "rainy" finds "rain".
    fn has(&self, term: &str) -> bool {
        self.0
            .iter()
            .any(|w| w == term || term.len() > 3 && w.starts_with(term))
    }

    /// Whether a name such as `war-drums` or `steel_guitar` is in the text,
    /// either as written or as its separate words.
    fn names(&self, name: &str) -> bool {
        self.has(name) || name.split(['-', '_']).all(|part| self.has(part))
    }

    /// How well an entry fits: a longer name beats a shorter one, and a name
    /// beats one of the other words for it.
    fn score(&self, name: &str, words: &str) -> usize {
        if self.names(name) {
            10 + name.len()
        } else {
            words
                .split_whitespace()
                .filter(|w| self.names(w))
                .map(str::len)
                .max()
                .unwrap_or(0)
        }
    }

    /// Entries that fit, best first.
    fn best<T: Copy>(
        &self,
        all: &[T],
        entry: impl Fn(T) -> (&'static str, &'static str),
    ) -> Vec<(usize, T)> {
        let mut found: Vec<(usize, T)> = all
            .iter()
            .map(|&item| {
                let (name, words) = entry(item);
                (self.score(name, words), item)
            })
            .filter(|(score, _)| *score > 0)
            .collect();
        found.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
        found
    }
}

/// Instruments the text names, with any modifier words put in front.
fn instruments_in(words: &Words) -> Vec<String> {
    let mut found: Vec<&str> = instruments::families()
        .filter(|family| *family != "fx")
        .flat_map(instruments::family)
        .filter(|name| words.names(name))
        .collect();
    // "steel guitar" should not also count as "guitar".
    let all = found.clone();
    found.retain(|name| {
        !all.iter()
            .any(|other| other != name && other.split('_').any(|part| part == *name))
    });
    if words.has("sax") && !found.iter().any(|n| n.ends_with("sax")) {
        found.push("alto_sax");
    }
    let modifier = instruments::MODIFIERS
        .iter()
        .map(|m| m.0)
        // These are read as feelings instead.
        .filter(|m| !matches!(*m, "dark" | "soft" | "bright" | "power"))
        .find(|m| words.has(m));
    found
        .into_iter()
        .map(|name| modifier.map_or_else(|| name.to_owned(), |m| format!("{m}.{name}")))
        .collect()
}

/// Reads a description such as "sad rainy piano at night". Words it does not
/// know are ignored; the result says what was understood.
pub fn from_description(text: &str) -> (Request, String) {
    let words = Words::new(text);
    let mood = words
        .best(Mood::value_variants(), |m| (m.name(), m.words()))
        .first()
        .map_or(Mood::Neutral, |m| m.1);
    let styles = words.best(Style::value_variants(), |s| (s.name(), s.words()));
    let scenes = words.best(ambience::Kind::value_variants(), |k| (k.name(), k.words()));
    let effects = words.best(sfx::Kind::value_variants(), |k| (k.name(), k.words()));
    let instruments = instruments_in(&words);
    let effect_score = effects.first().map_or(0, |e| e.0);
    let soundscape = [
        "ambience",
        "ambient-sound",
        "atmosphere",
        "background",
        "soundscape",
    ]
    .iter()
    .any(|w| words.has(w));
    let music_word = ["music", "song", "tune", "melody", "theme", "track", "beat"]
        .iter()
        .any(|w| words.has(w));
    // Asking for ambience outranks a style word such as "house".
    let musical = music_word
        || !(soundscape && !scenes.is_empty())
            && (!instruments.is_empty() || styles.first().is_some_and(|s| s.0 >= effect_score));

    if !musical {
        if let Some(&(_, kind)) = effects.first().filter(|_| !soundscape) {
            let request = Request::Sfx { kind, mood };
            let heard = format!("{} effect, {} mood", kind.name(), mood.name());
            return (request, heard);
        }
        if let Some(&(_, kind)) = scenes.first() {
            // Further places or weather are layered on top.
            let with: Vec<ambience::Kind> = scenes.iter().skip(1).take(2).map(|s| s.1).collect();
            let mut heard = format!("{} ambience, {} mood", kind.name(), mood.name());
            for extra in &with {
                heard = format!("{heard}, with {}", extra.name());
            }
            let request = Request::Ambience {
                kind,
                mood,
                seconds: 20.0,
                looped: false,
                with,
            };
            return (request, heard);
        }
    }
    let style = styles.first().map_or_else(
        || match mood.group() {
            "gentle" => Style::Ambient,
            "intense" => Style::Metal,
            "wistful" => Style::Lofi,
            "bright" => Style::Pop,
            _ => Style::Cinematic,
        },
        |s| s.1,
    );
    let blend = styles.get(1).map(|s| s.1);
    let intense = ["heavy", "hard", "intense", "extreme", "brutal", "massive"]
        .iter()
        .any(|w| words.has(w));
    let gentle = ["gentle", "light", "quiet", "subtle", "mellow"]
        .iter()
        .any(|w| words.has(w));
    let options = music::Options {
        style,
        mood,
        blend,
        intensity: match (intense, gentle) {
            (true, false) => 0.9,
            (false, true) => 0.2,
            _ => 0.5,
        },
        lead: instruments.first().cloned(),
        chords: instruments.get(1).cloned(),
        bass: instruments.iter().find(|n| n.ends_with("bass")).cloned(),
        ..music::Options::default()
    };
    let mut heard = format!("{} music, {} mood", style.name(), mood.name());
    if !instruments.is_empty() {
        heard = format!("{heard}, {}", instruments.join(" + "));
    }
    if let Some(blend) = blend {
        heard = format!("{heard}, {} rhythm", blend.name());
    }
    (Request::Music(options), heard)
}
