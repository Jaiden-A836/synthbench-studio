//! Composes a piece from a style, a mood and a seed: a song form made of
//! sections, functional chord progressions with voice leading, motif-based
//! melody, bass lines, riffs, arpeggios and drums.

use std::collections::HashMap;

use crate::instruments;
use crate::mood::{Character, Mood};
use crate::score::{Drum, Echo, Instrument, Reverb, Score, Track};
use crate::seed_from;
use crate::spec;
pub use crate::styles::Style;
use crate::styles::{Piece, FAMILIES, GROOVES, KITS};
use crate::theory::{note_name, progression, voice_lead};
pub use crate::theory::{Key, Mode};

/// What to compose. Unset parts are chosen by the seed.
#[derive(Debug, Clone)]
pub struct Options {
    pub style: Style,
    pub mood: Mood,
    pub bars: u32,
    pub key: Option<Key>,
    pub bpm: Option<f64>,
    pub lead: Option<String>,
    pub chords: Option<String>,
    pub bass: Option<String>,
    pub drums: bool,
    /// How hard the piece is played, 0 to 1; 0.5 is the style as written.
    pub intensity: f64,
    /// A second style to take the rhythm section from.
    pub blend: Option<Style>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            style: Style::default(),
            mood: Mood::default(),
            bars: 16,
            key: None,
            bpm: None,
            lead: None,
            chords: None,
            bass: None,
            drums: true,
            intensity: 0.5,
            blend: None,
        }
    }
}

/// A style spec laid over its family's.
struct Palette(String);

impl Palette {
    fn new(style: Style) -> Self {
        let family = FAMILIES
            .iter()
            .find(|(name, _)| *name == style.group())
            .map_or("", |f| f.1);
        Self(format!("{family} {}", style.spec()))
    }

    fn text(&self, key: &str) -> &str {
        spec::get(&self.0, key).unwrap_or("")
    }

    fn number(&self, key: &str, default: f64) -> f64 {
        spec::get(&self.0, key).map_or(default, |v| spec::number(v, || 0.5))
    }

    /// Both values of a pair such as a tempo range.
    fn pair(&self, key: &str) -> (f64, f64) {
        let mut parts = self.text(key).split(',').map(|v| spec::number(v, || 0.5));
        let first = parts.next().unwrap_or(0.0);
        (first, parts.next().unwrap_or(first))
    }

    fn list(&self, key: &str) -> Vec<&str> {
        self.text(key)
            .split(',')
            .filter(|v| !v.is_empty())
            .collect()
    }
}

/// One part of the song form. Sections with the same letter share their music.
#[derive(Clone, Copy)]
struct Section {
    letter: char,
    bars: u32,
    /// 0 to 1: decides which parts play and how hard.
    energy: f64,
}

/// Each letter recalls an idea. S is a solo, R trades phrases, X strips
/// down to rhythm, D builds, I and O frame the theme. Weights set duration.
type Plan = &'static [(char, f64, u32)];

const FORMS: &[Plan] = &[
    &[
        ('B', 1., 2),
        ('A', 0.65, 2),
        ('B', 0.95, 2),
        ('X', 0.72, 1),
        ('B', 1., 1),
    ],
    &[('A', 0.85, 2), ('A', 0.7, 2), ('C', 0.4, 2), ('S', 0.3, 2)],
    &[
        ('A', 0.65, 2),
        ('R', 0.75, 2),
        ('A', 0.85, 2),
        ('C', 0.6, 1),
        ('A', 0.9, 1),
    ],
    &[('S', 0.45, 1), ('A', 0.6, 2), ('D', 0.8, 1), ('B', 1., 4)],
    &[
        ('A', 0.85, 2),
        ('C', 0.65, 2),
        ('E', 0.8, 2),
        ('F', 0.95, 2),
    ],
    &[('B', 1., 3), ('S', 0.4, 1), ('B', 1., 3), ('S', 0.65, 1)],
    &[
        ('I', 0.3, 1),
        ('A', 0.7, 2),
        ('B', 1., 2),
        ('C', 0.55, 1),
        ('A', 0.7, 1),
        ('O', 0.3, 1),
    ],
    &[('X', 0.85, 1), ('A', 0.8, 3), ('X', 0.85, 1), ('R', 0.9, 3)],
    &[('R', 0.75, 2), ('B', 0.95, 2), ('R', 0.75, 2), ('B', 1., 2)],
    &[
        ('A', 0.65, 3),
        ('B', 0.95, 3),
        ('C', 0.6, 2),
        ('A', 0.75, 3),
        ('B', 1., 3),
    ],
    &[
        ('I', 0.35, 1),
        ('D', 0.75, 2),
        ('B', 1., 3),
        ('X', 0.65, 1),
        ('B', 1., 1),
    ],
    &[('B', 0.95, 2), ('C', 0.5, 2), ('A', 0.75, 2), ('B', 1., 2)],
    &[
        ('A', 0.72, 2),
        ('S', 0.5, 1),
        ('R', 0.75, 2),
        ('A', 0.8, 2),
        ('X', 0.8, 1),
    ],
];

fn form(bars: u32, plan: Plan) -> Vec<Section> {
    // Allocate whole phrases when possible, keeping every section and
    // putting any odd bars in the final phrase.
    let count = plan.len().min(bars as usize);
    if count == 0 {
        return Vec::new();
    }
    let unit = [4, 2, 1]
        .into_iter()
        .find(|n| bars / n >= count as u32)
        .unwrap_or(1);
    let parts = &plan[..count];
    let weight: u32 = parts.iter().map(|p| p.2).sum();
    let mut remaining = bars;
    let mut sections = Vec::new();
    for (index, &(letter, energy, share)) in parts.iter().enumerate() {
        let left = (count - index - 1) as u32;
        let length = if left == 0 {
            remaining
        } else {
            let units = (bars / unit * share + weight / 2) / weight;
            units.clamp(1, remaining / unit - left) * unit
        };
        // Long passages get a contrasting middle phrase.
        if length >= 16 {
            let edge = (length / 12).max(1) * 4;
            sections.push(Section {
                letter,
                bars: edge,
                energy,
            });
            sections.push(Section {
                letter: if letter == 'R' { 'C' } else { 'R' },
                bars: length - 2 * edge,
                energy: 0.7,
            });
            sections.push(Section {
                letter,
                bars: edge,
                energy,
            });
        } else {
            sections.push(Section {
                letter,
                bars: length,
                energy,
            });
        }
        remaining -= length;
    }
    sections
}

/// Rhythms for one bar of four beats, from sparse to busy. Negative is a rest.
const RHYTHMS: [&[f64]; 22] = [
    &[4.0],
    &[3.0, 1.0],
    &[2.0, 2.0],
    &[-1.0, 1.0, 2.0],
    &[2.0, 1.0, 1.0],
    &[1.5, 0.5, 2.0],
    &[-2.0, 1.0, 1.0],
    &[1.0, 1.0, 2.0],
    &[1.5, 1.5, 1.0],
    &[0.5, 1.5, 1.0, 1.0],
    &[1.0, 0.5, 0.5, 1.0, 1.0],
    &[-0.5, 0.5, 1.0, 0.5, 1.5],
    &[1.5, 0.5, 1.0, 0.5, 0.5],
    &[0.5, 0.5, 0.5, 0.5, 2.0],
    &[0.75, 0.75, 0.5, 1.0, 1.0],
    &[0.5, 1.0, 0.5, 0.5, 1.0, 0.5],
    &[0.5, 0.5, 1.0, 0.5, 0.5, 0.5, 0.5],
    &[0.75, 0.75, 0.75, 0.75, 0.5, 0.5],
    &[0.5, 0.25, 0.25, 0.5, 0.5, 1.0, 0.5, 0.5],
    &[0.5, 0.5, -0.5, 0.5, 0.5, 0.5, 0.5, 0.5],
    &[0.25, 0.25, 0.5, 0.25, 0.25, 0.5, 1.0, 0.5, 0.5],
    &[0.5, 0.25, 0.25, 0.25, 0.25, 0.5, 0.5, 0.25, 0.25, 0.5, 0.5],
];

/// Cuts or stretches a rhythm to fill exactly `beats`.
fn fit(rhythm: &[f64], beats: f64) -> Vec<f64> {
    let mut out = Vec::new();
    let mut at = 0.0;
    for &length in rhythm.iter().cycle() {
        let take = length.abs().min(beats - at);
        out.push(take.copysign(length));
        at += take;
        if at >= beats - 1e-9 {
            break;
        }
    }
    out
}

fn pick<'a, T>(rng: &mut fastrand::Rng, items: &'a [T]) -> &'a T {
    &items[rng.usize(..items.len())]
}

/// A short idea: two bar rhythms and the direction of each note.
struct Motif {
    rhythms: [&'static [f64]; 2],
    contour: Vec<i32>,
}

impl Motif {
    fn new(rng: &mut fastrand::Rng, density: f64) -> Self {
        let center = density * (RHYTHMS.len() - 1) as f64;
        let mut rhythm = || {
            let at = center + (rng.f64() - 0.5) * 9.0;
            RHYTHMS[at.round().clamp(0.0, (RHYTHMS.len() - 1) as f64) as usize]
        };
        let rhythms = [rhythm(), rhythm()];
        let mut contour = Vec::new();
        for _ in 0..24 {
            let last: i32 = contour.last().copied().unwrap_or(0);
            // A leap is followed by a step the other way.
            contour.push(if last.abs() > 2 {
                -last.signum()
            } else {
                *pick(rng, &[-3, -2, -1, -1, -1, 0, 1, 1, 1, 2, 4])
            });
        }
        Self { rhythms, contour }
    }
}

fn nearest_tone(degree: i32, chord: i32) -> i32 {
    (-1..=2)
        .flat_map(|octave| [0, 2, 4].map(|t| chord + t + 7 * octave))
        .min_by_key(|t| (t - degree).abs())
        .unwrap_or(chord)
}

/// Moves a degree onto a smaller scale such as a pentatonic one.
fn on_scale(degree: i32, allowed: &[i32]) -> i32 {
    [0, -1, 1, -2, 2]
        .into_iter()
        .map(|d| degree + d)
        .find(|d| allowed.contains(&d.rem_euclid(7)))
        .unwrap_or(degree)
}

fn scale_of(name: &str, key: Key) -> &'static [i32] {
    match name {
        "penta" | "blues" if key.mode.is_minor() => &[0, 2, 3, 4, 6],
        "penta" | "blues" => &[0, 1, 2, 4, 5],
        "hira" => &[0, 1, 2, 4, 5],
        _ => &[0, 1, 2, 3, 4, 5, 6],
    }
}

struct Tune<'a> {
    key: Key,
    chords: &'a [i32],
    motif: &'a Motif,
    octave: i32,
    final_tonic: bool,
    beats: f64,
    scale: &'static [i32],
}

/// The melody of one section as (midi or rest, beats).
fn melody(rng: &mut fastrand::Rng, tune: &Tune) -> Vec<(Option<i32>, f64)> {
    let key = tune.key;
    let mut degree = tune.chords[0] + 2;
    let mut step = 0;
    let mut notes = Vec::new();
    for (bar, &chord) in tune.chords.iter().enumerate() {
        // Every fourth bar ends the phrase; the third varies the first.
        let cadence = bar % 4 == 3 || bar + 1 == tune.chords.len();
        let rhythm: &[f64] = if cadence {
            pick(
                rng,
                &[
                    &[1.0, 3.0][..],
                    &[2.0, -2.0],
                    &[1.0, 1.0, 2.0],
                    &[0.5, 0.5, 3.0],
                ],
            )
        } else {
            tune.motif.rhythms[bar % 2]
        };
        let rhythm = fit(rhythm, tune.beats);
        if bar % 4 == 0 {
            step = 0;
        }
        let mut beat = 0.0;
        for (n, &length) in rhythm.iter().enumerate() {
            if length < 0.0 {
                notes.push((None, -length));
                beat -= length;
                continue;
            }
            let mut movement = tune.motif.contour[step % tune.motif.contour.len()];
            step += 1;
            if bar % 4 == 2 && rng.f64() < 0.3 {
                movement = -movement;
            }
            degree += movement;
            // Turn back before leaving a comfortable range.
            if degree > 9 {
                degree -= 4;
            } else if degree < -2 {
                degree += 4;
            }
            let strong = beat % 2.0 == 0.0 || length >= 1.5;
            if strong {
                degree = nearest_tone(degree, chord);
            }
            let ending = cadence && n + 1 == rhythm.len();
            if ending {
                let home = if tune.final_tonic && bar + 1 == tune.chords.len() {
                    0
                } else {
                    chord
                };
                degree = (-1..=1)
                    .map(|o| home + 7 * o)
                    .min_by_key(|t| (t - degree).abs())
                    .unwrap_or(home);
            }
            let played = on_scale(degree, tune.scale);
            let note = key.midi(played, tune.octave);
            let raised = key.mode == Mode::Minor && chord == 4 && played.rem_euclid(7) == 6;
            notes.push((Some(note + i32::from(raised)), length));
            beat += length;
        }
    }
    notes
}

/// Builds one track's note text, keeping it aligned with the bars.
#[derive(Default)]
struct Line {
    text: Vec<String>,
    rest: f64,
}

impl Line {
    fn rest(&mut self, beats: f64) {
        self.rest += beats;
    }

    fn note(&mut self, pitch: &str, beats: f64, velocity: f64) {
        if self.rest > 0.0 {
            self.text.push(format!("r:{}", self.rest));
            self.rest = 0.0;
        }
        let velocity = velocity.clamp(0.05, 1.0);
        self.text.push(format!("{pitch}:{beats}@{:.2}", velocity));
    }

    fn track(mut self, instrument: Instrument, gain: f64, pan: f64) -> Option<Track> {
        if self.text.is_empty() {
            return None;
        }
        if self.rest > 0.0 {
            self.text.push(format!("r:{}", self.rest));
        }
        Some(Track {
            instrument,
            notes: self.text.join(" "),
            gain,
            pan,
            ..Track::default()
        })
    }
}

fn chord_text(notes: &[i32]) -> String {
    notes
        .iter()
        .map(|&n| note_name(n))
        .collect::<Vec<_>>()
        .join("+")
}

/// A repeating figure of sixteenths for guitars and basses: `x` chug, `o` open
/// accent, `n` a neighbouring note, `.` rest.
fn riff(rng: &mut fastrand::Rng, steps: usize, density: f64) -> Vec<char> {
    let half: Vec<char> = (0..8)
        .map(|i| {
            if i == 0 {
                'o'
            } else if rng.f64() < 0.35 + 0.5 * density {
                if i % 2 == 0 && rng.f64() < 0.15 {
                    'o'
                } else {
                    'x'
                }
            } else {
                '.'
            }
        })
        .collect();
    let mut out: Vec<char> = half.iter().copied().cycle().take(steps).collect();
    // The second half answers the first.
    for slot in out.iter_mut().skip(steps / 2 + 2) {
        if rng.f64() < 0.3 {
            *slot = *pick(rng, &['x', '.', 'n', 'x']);
        }
    }
    out
}

/// Everything an accompaniment or bass figure needs for one bar.
struct Bar<'a> {
    beats: f64,
    level: f64,
    riff: &'a [char],
}

/// Plays `notes` in even steps across the bar, with `shape` choosing each.
fn steps(
    line: &mut Line,
    bar: &Bar,
    step: f64,
    mut shape: impl FnMut(usize) -> Option<(String, f64)>,
) {
    let count = (bar.beats / step).round() as usize;
    for i in 0..count {
        match shape(i) {
            Some((pitch, accent)) => line.note(&pitch, step, bar.level * accent),
            None => line.rest(step),
        }
    }
}

fn comp_bar(line: &mut Line, comp: &str, notes: &[i32], bar: &Bar, rng: &mut fastrand::Rng) {
    let all = chord_text(notes);
    let tone = |i: usize| note_name(notes.get(i).copied().unwrap_or(notes[0] + 12));
    let beats = bar.beats;
    let chord = |accent: f64| Some((all.clone(), accent));
    match comp {
        "stab" | "charleston" => {
            let pattern: &[f64] = if comp == "charleston" {
                &[1.5, 0.5, -2.0]
            } else {
                pick(
                    rng,
                    &[
                        &[1.5, 2.5][..],
                        &[-0.5, 1.0, -0.5, 2.0],
                        &[1.0, -0.5, 1.5, 1.0],
                        &[2.0, 2.0],
                        &[-1.5, 0.5, -1.5, 0.5],
                    ],
                )
            };
            for length in fit(pattern, beats) {
                if length < 0.0 {
                    line.rest(-length);
                } else {
                    line.note(&all, length, bar.level);
                }
            }
        }
        "broken" => steps(line, bar, 0.5, |i| {
            let accent = if i % 4 == 0 { 1.0 } else { 0.75 };
            Some((tone([0, 1, 2, 1, 3, 1, 2, 1][i % 8]), accent))
        }),
        "alberti" => steps(line, bar, 0.5, |i| Some((tone([0, 2, 1, 2][i % 4]), 0.8))),
        "arp16" => steps(line, bar, 0.25, |i| {
            Some((tone([0, 1, 2, 3, 2, 1][i % 6]), 0.7))
        }),
        "pulse" => steps(line, bar, 0.5, |i| {
            chord(if i % 2 == 0 { 1.0 } else { 0.6 })
        }),
        "tremolo" => steps(line, bar, 0.25, |i| {
            chord(if i % 4 == 0 { 0.8 } else { 0.55 })
        }),
        "skank" => steps(line, bar, 0.5, |i| (i % 2 == 1).then(|| (all.clone(), 0.9))),
        "strum" => steps(line, bar, 0.5, |i| {
            [
                Some(1.0),
                None,
                Some(0.8),
                Some(0.6),
                None,
                Some(0.7),
                Some(0.85),
                Some(0.6),
            ][i % 8]
                .map(|accent| (all.clone(), accent))
        }),
        "waltz" => steps(line, bar, 1.0, |i| {
            Some(if i == 0 {
                (tone(0), 1.0)
            } else {
                (all.clone(), 0.65)
            })
        }),
        "gate" => steps(line, bar, 0.25, |i| {
            (i % 4 != 2).then(|| (all.clone(), if i % 4 == 0 { 1.0 } else { 0.65 }))
        }),
        "gallop" => steps(line, bar, 0.25, |i| {
            (i % 4 != 1).then(|| (all.clone(), if i % 4 == 0 { 1.0 } else { 0.6 }))
        }),
        "ostinato" => {
            let figure: [usize; 8] = *pick(
                rng,
                &[
                    [0, 0, 2, 0, 1, 0, 2, 1],
                    [0, 1, 0, 2, 0, 1, 0, 2],
                    [0, 2, 1, 2, 0, 3, 1, 2],
                ],
            );
            steps(line, bar, 0.5, |i| {
                let accent = if i % 4 == 0 { 1.0 } else { 0.7 };
                Some((tone(figure[i % 8]), accent))
            });
        }
        "montuno" => steps(line, bar, 0.5, |i| {
            let note = [
                Some(0),
                None,
                Some(1),
                Some(2),
                None,
                Some(3),
                None,
                Some(2),
            ][i % 8];
            note.map(|n| {
                (
                    format!(
                        "{}+{}",
                        tone(n),
                        note_name(notes[0] + 12 + 3 * i32::from(n == 0))
                    ),
                    0.85,
                )
            })
        }),
        "riff" => {
            let root = notes[0];
            steps(line, bar, 0.25, |i| match bar.riff[i % bar.riff.len()] {
                'o' => Some((chord_text(&[root, root + 7, root + 12]), 1.0)),
                'x' => Some((chord_text(&[root, root + 7]), 0.8)),
                'n' => Some((chord_text(&[root + 1, root + 8]), 0.85)),
                _ => None,
            });
        }
        "swell" => {
            line.note(&all, beats / 2.0, bar.level * 0.55);
            line.note(&all, beats / 2.0, bar.level * 0.95);
        }
        _ => line.note(&all, beats, bar.level),
    }
}

fn bass_bar(line: &mut Line, shape: &str, root: i32, next: i32, bar: &Bar) {
    let beats = bar.beats;
    let name = note_name(root);
    let fifth = note_name(root + 7);
    let octave = note_name(root + 12);
    // A half step below the next root leads into it.
    let approach = note_name(next - 1);
    let root_note = |accent: f64| Some((name.clone(), accent));
    let mut phrase = |parts: &[(Option<&str>, f64, f64)]| {
        let mut at = 0.0;
        for &(pitch, length, accent) in parts.iter().cycle() {
            let take = length.min(beats - at);
            match pitch {
                Some(p) => line.note(p, take, bar.level * accent),
                None => line.rest(take),
            }
            at += take;
            if at >= beats - 1e-9 {
                break;
            }
        }
    };
    let (n, f, o, a) = (
        Some(name.as_str()),
        Some(fifth.as_str()),
        Some(octave.as_str()),
        Some(approach.as_str()),
    );
    let third = note_name(root + 4);
    let t = Some(third.as_str());
    match shape {
        "fifth" => phrase(&[(n, 2.0, 1.0), (f, 2.0, 0.8)]),
        "synco" => phrase(&[
            (n, 1.5, 1.0),
            (None, 0.5, 0.0),
            (n, 1.0, 0.7),
            (f, 1.0, 0.8),
        ]),
        "walk" => phrase(&[
            (n, 1.0, 1.0),
            (t, 1.0, 0.75),
            (f, 1.0, 0.85),
            (a, 1.0, 0.75),
        ]),
        "funk" => phrase(&[
            (n, 0.75, 1.0),
            (None, 0.25, 0.0),
            (o, 0.25, 0.7),
            (None, 0.5, 0.0),
            (n, 0.25, 0.8),
            (f, 0.5, 0.75),
            (a, 0.5, 0.7),
            (n, 0.5, 0.9),
            (o, 0.5, 0.75),
        ]),
        "sub808" => phrase(&[(n, 1.5, 1.0), (None, 0.25, 0.0), (n, 2.25, 0.9)]),
        "tumbao" => phrase(&[
            (None, 1.5, 0.0),
            (f, 1.0, 0.85),
            (None, 0.5, 0.0),
            (o, 1.0, 1.0),
        ]),
        "waltz" => phrase(&[(n, 1.0, 1.0), (None, 2.0, 0.0)]),
        "octaves" => steps(line, bar, 0.5, |i| {
            Some(if i % 2 == 0 {
                (name.clone(), 1.0)
            } else {
                (octave.clone(), 0.7)
            })
        }),
        "eighths" => steps(line, bar, 0.5, |i| {
            root_note(if i % 2 == 0 { 0.9 } else { 0.65 })
        }),
        "sixteenths" => steps(line, bar, 0.25, |i| {
            root_note(if i % 4 == 0 { 0.95 } else { 0.6 })
        }),
        "offbeat" => steps(line, bar, 0.5, |i| {
            (i % 2 == 1).then(|| (name.clone(), 0.95))
        }),
        "gallop" => steps(line, bar, 0.25, |i| {
            (i % 4 != 1).then(|| (name.clone(), if i % 4 == 0 { 1.0 } else { 0.6 }))
        }),
        "riff" => steps(line, bar, 0.25, |i| match bar.riff[i % bar.riff.len()] {
            'o' => root_note(1.0),
            'x' => root_note(0.8),
            'n' => Some((note_name(root + 1), 0.85)),
            _ => None,
        }),
        _ => line.note(&name, beats, bar.level),
    }
}

fn drum_bar(line: &mut Line, pattern: &str, beats: f64, hz: f64, level: f64) {
    let count = (beats * 4.0).round() as usize;
    let mut chars = pattern.chars().cycle();
    for i in 0..count {
        if chars.next() == Some('x') {
            let accent = if i % 4 == 0 { 1.0 } else { 0.72 };
            line.note(&format!("{hz}hz"), 0.25, level * accent);
        } else {
            line.rest(0.25);
        }
    }
}

fn shaded(name: &str, mood: &Character) -> Instrument {
    let mut instrument = instruments::get(name);
    instrument.bright = (instrument.bright * mood.brightness).clamp(0.0, 1.0);
    if let Some(f) = &mut instrument.filter {
        f.cutoff = (f.cutoff * mood.brightness).clamp(80.0, 16_000.0);
    }
    instrument
}

fn groove(name: &str) -> [&'static str; 4] {
    GROOVES
        .iter()
        .find(|g| g.0 == name)
        .map_or([""; 4], |g| g.1)
}

fn kit_of(name: &str) -> [Piece; 4] {
    KITS.iter().find(|k| k.0 == name).map_or(KITS[0].1, |k| k.1)
}

/// The harmony, motif and figures shared by sections with the same letter.
struct Idea {
    chords: Vec<i32>,
    motif: Motif,
    melody_seed: u64,
    bass: String,
    comp: String,
    riff: Vec<char>,
}

pub fn compose(options: &Options, seed: &str) -> Score {
    arrange(options, seed, false)
}

pub(crate) fn arrange(options: &Options, seed: &str, cyclic: bool) -> Score {
    let style = options.style;
    let mut rng = fastrand::Rng::with_seed(seed_from(seed) ^ seed_from(style.name()));
    let p = Palette::new(style);
    // The rhythm section can come from another style.
    let under = Palette::new(options.blend.unwrap_or(style));
    let mood = options.mood.character();
    let intensity = options.intensity.clamp(0.0, 1.0);
    let push = intensity - 0.5;
    let modes = if mood.modes.is_empty() {
        Mode::list(p.text("modes"))
    } else {
        mood.modes.clone()
    };
    let key = options.key.unwrap_or_else(|| Key {
        tonic: rng.i32(0..12),
        mode: *pick(&mut rng, &modes),
    });
    let (mut slow, mut fast) = p.pair("t");
    if options.blend.is_some() {
        let (a, b) = under.pair("t");
        (slow, fast) = ((slow + a) / 2.0, (fast + b) / 2.0);
    }
    let bpm = options.bpm.unwrap_or_else(|| {
        ((slow + rng.f64() * (fast - slow)) * mood.tempo * (1.0 + 0.14 * push))
            .clamp(36.0, 260.0)
            .round()
    });
    let density = (mood.density + 0.5 * push).clamp(0.05, 1.0);

    let grooves = under.list("beat");
    let beat = groove(if grooves.is_empty() {
        "none"
    } else {
        pick(&mut rng, &grooves)
    });
    let beats = if beat[0].is_empty() {
        4.0
    } else {
        beat[0].len() as f64 / 4.0
    };
    let kit = kit_of(under.text("kit"));

    let mut choose = |wanted: &Option<String>, list: Vec<&str>| {
        let random = if list.is_empty() {
            "piano"
        } else {
            pick(&mut rng, &list)
        };
        let name = wanted.as_deref().filter(|n| instruments::find(n).is_some());
        shaded(name.unwrap_or(random), &mood)
    };
    let mut lead_voice = choose(&options.lead, p.list("lead"));
    let chord_voice = choose(&options.chords, p.list("chords"));
    let bass_voice = choose(&options.bass, under.list("bass"));
    let arp_voice = choose(&None, p.list("arp"));
    let mut answers = p.list("lead");
    answers.retain(|name| shaded(name, &mood) != lead_voice);
    let counter_voice = if answers.is_empty() {
        arp_voice.clone()
    } else {
        choose(&None, answers)
    };
    // A hard-driving mood pushes the melody harder too.
    if mood.drive > 1.5 {
        lead_voice.drive = (lead_voice.drive * mood.drive.sqrt()).min(20.0);
    }

    let comps = p.list("comp");
    let lines = under.list("line");
    let power = p.number("power", 0.0) > 0.0;
    let follow = under.number("follow", 0.0) > 0.0;
    let scale = scale_of(p.text("scale"), key);
    let size = p.number("size", 3.0) as usize;
    let progressions: Vec<Vec<i32>> = p
        .text("prog")
        .split('|')
        .filter(|s| !s.is_empty())
        .map(|s| s.split('.').filter_map(|d| d.parse().ok()).collect())
        .collect();

    let mut lead = Line::default();
    let mut harmony = Line::default();
    let mut bass = Line::default();
    let mut arp = Line::default();
    let mut counter = Line::default();
    let mut drums: [Line; 4] = Default::default();
    let mut crash = Line::default();
    let mut toms = Line::default();

    let mut ideas: HashMap<char, Idea> = HashMap::new();
    let plan = *pick(&mut rng, FORMS);
    let mut sections = form(options.bars, plan);
    // The last bar leads back into the opening groove. Keep contrasts inside
    // the cycle and leave one-time intros and held endings to full songs.
    if cyclic {
        let last = sections.len().saturating_sub(1);
        for (index, section) in sections.iter_mut().enumerate() {
            if index == 0 || index == last {
                section.letter = 'A';
                section.energy = 0.8;
            }
        }
    }
    let mut voicing = key.chord(0, size, 3);
    let drifting = beat[0].is_empty();
    let use_arp = drifting || rng.f64() < 0.7;
    let use_counter = rng.f64() < 0.3 + 0.5 * intensity;
    let total = sections.len();
    let mut reply = Line::default();
    for (number, section) in sections.iter().enumerate() {
        let letter = match section.letter {
            'I' | 'O' | 'R' | 'S' => 'A',
            other => other,
        };
        let idea = ideas.entry(letter).or_insert_with(|| {
            let start = match letter {
                'A' => 0,
                'B' => *pick(&mut rng, &[3, 5, 0]),
                'D' => *pick(&mut rng, &[3, 1, 5]),
                _ => *pick(&mut rng, &[5, 3, 1]),
            };
            let start = if key.chord(start, 3, 3)[2] - key.chord(start, 3, 3)[0] == 6 {
                3
            } else {
                start
            };
            let chords = if !progressions.is_empty() && rng.f64() < 0.75 {
                pick(&mut rng, &progressions).clone()
            } else {
                progression(&mut rng, key, 4, start)
            };
            let lift = if letter == 'B' { 0.15 } else { 0.0 };
            let motif = Motif::new(&mut rng, (density + lift).min(1.0));
            let calm = density < 0.3;
            let pick_one = |rng: &mut fastrand::Rng, list: &[&str], fallback: &str| {
                if list.is_empty() || calm && rng.f64() < 0.7 {
                    fallback.to_owned()
                } else {
                    (*pick(rng, list)).to_owned()
                }
            };
            Idea {
                chords,
                motif,
                melody_seed: rng.u64(..),
                bass: pick_one(&mut rng, &lines, "long"),
                comp: pick_one(&mut rng, &comps, "sustain"),
                riff: riff(&mut rng, (beats * 4.0) as usize, density),
            }
        });
        let mut chords: Vec<i32> = (0..section.bars as usize)
            .map(|b| idea.chords[b % idea.chords.len()])
            .collect();
        let last_section = number + 1 == total;
        let resolve =
            !cyclic && last_section && (total == 1 || !matches!(section.letter, 'X' | 'R'));
        if resolve {
            // The piece comes home.
            if let Some(end) = chords.last_mut() {
                *end = 0;
            }
        }
        let energy = (section.energy + 0.5 * push).clamp(0.1, 1.0);
        let level = (0.55 + 0.45 * energy) * mood.velocity;
        let length = f64::from(section.bars) * beats;

        let quiet_edge = section.letter == 'I' && total > 1;
        let solo = section.letter == 'S';
        let rhythm = section.letter == 'X' && total > 1;
        let trading = section.letter == 'R' && options.lead.is_none();
        let turn = if section.bars == 1 {
            beats / 2.0
        } else {
            beats
        };
        // A build section holds the melody back.
        let building = section.letter == 'D';
        if quiet_edge || rhythm || building && rng.f64() < 0.5 {
            reply.rest(length);
            lead.rest(length);
        } else {
            let octave = 4 + mood.register + i32::from(letter == 'B' && style.group() != "jazz");
            let tune = Tune {
                key,
                chords: &chords,
                motif: &idea.motif,
                octave: octave.clamp(3, 6),
                final_tonic: resolve,
                beats,
                scale,
            };
            let mut line_rng = fastrand::Rng::with_seed(idea.melody_seed);
            let mut elapsed = 0.0;
            for (note, duration) in melody(&mut line_rng, &tune) {
                let answering = trading && (elapsed / turn) as usize % 2 == 1;
                let (active, silent) = if answering {
                    (&mut reply, &mut lead)
                } else {
                    (&mut lead, &mut reply)
                };
                silent.rest(duration);
                let accent = if elapsed % beats == 0.0 { 1.0 } else { 0.86 };
                match note {
                    Some(n) => active.note(&note_name(n), duration, level * accent),
                    None => active.rest(duration),
                }
                elapsed += duration;
            }
        }

        for (index, &chord) in chords.iter().enumerate() {
            let size = if size == 3 && chord == 4 && density > 0.4 && !power {
                4
            } else {
                size
            };
            voicing = voice_lead(&key.chord(chord, size, 3), &voicing, 57);
            let final_bar = resolve && index + 1 == chords.len();
            let resting = final_bar || energy < 0.5;
            let bar = Bar {
                beats,
                level: level * 0.85,
                riff: &idea.riff,
            };
            let comping = if resting { "sustain" } else { &idea.comp };
            // Distorted guitars play power chords low in their range.
            if solo || rhythm && options.drums && !drifting {
                harmony.rest(beats);
            } else if power {
                let mut low = key.midi(chord, 2);
                if low > 47 {
                    low -= 12;
                }
                let low = if low < 36 { low + 12 } else { low };
                let fifths = [low, low + 7, low + 12];
                comp_bar(&mut harmony, comping, &fifths, &bar, &mut rng);
            } else {
                comp_bar(&mut harmony, comping, &voicing, &bar, &mut rng);
            }

            let low = |c: i32| {
                let n = key.midi(c, 2);
                if n > 45 {
                    n - 12
                } else {
                    n
                }
            };
            let root = low(chord);
            let next = if cyclic && last_section && index + 1 == chords.len() {
                low(chords[0])
            } else {
                chords.get(index + 1).map_or(root, |&c| low(c))
            };
            if quiet_edge || solo {
                bass.rest(beats);
            } else {
                let shape = if resting { "long" } else { &idea.bass };
                bass_bar(&mut bass, shape, root, next, &Bar { level, ..bar });
            }

            if !solo && !rhythm && use_arp && (energy >= 0.9 || drifting && energy >= 0.5) {
                let tones = key.chord(chord, 3, 5);
                let step = if drifting { 1.0 } else { 0.5 };
                let order: &[usize] =
                    pick(&mut rng, &[&[0, 1, 2, 1][..], &[2, 1, 0, 1], &[0, 2, 1, 2]]);
                for i in 0..(beats / step).round() as usize {
                    if drifting && rng.f64() < 0.5 {
                        arp.rest(step);
                    } else {
                        let note = tones[order[i % order.len()]];
                        arp.note(&note_name(note), step, level * 0.6);
                    }
                }
            } else {
                arp.rest(beats);
            }

            // A slow line of chord tones answering the melody.
            if !solo && !rhythm && !trading && use_counter && energy >= 0.85 && !power {
                let tone = key.chord(chord, 3, 4)[rng.usize(1..3)];
                counter.note(&note_name(tone), beats, level * 0.6);
            } else {
                counter.rest(beats);
            }

            let playing =
                options.drums && !drifting && !solo && (energy >= 0.5 || building || rhythm);
            if !playing {
                drums.iter_mut().for_each(|line| line.rest(beats));
                crash.rest(beats);
                toms.rest(beats);
                continue;
            }
            let fill =
                index + 1 == chords.len() && !last_section && beats >= 4.0 && rng.f64() < 0.55;
            let mut patterns = beat.map(str::to_owned);
            if follow && idea.bass == "riff" && !resting {
                patterns[0] = idea
                    .riff
                    .iter()
                    .map(|&c| if c == '.' { '.' } else { 'x' })
                    .collect();
            }
            if building {
                // Snare hits double as the build goes on.
                let every = [4, 4, 2, 2, 2, 1, 1, 1][(index * 8 / chords.len()).min(7)];
                patterns[1] = (0..16)
                    .map(|i| if i % every == 0 { 'x' } else { '.' })
                    .collect();
            }
            // Hats drop or gain a hit here and there so bars are not copies.
            patterns[2] = patterns[2]
                .chars()
                .map(|c| match rng.f64() {
                    r if r < 0.05 * density => 'x',
                    r if r < 0.09 => '.',
                    _ => c,
                })
                .collect();
            if energy < 0.65 && density < 0.6 && patterns[2].len() == 16 {
                patterns[2] = "x...x...x...x...".to_owned();
            }
            let mut tom_pattern = String::new();
            if fill {
                let (snare, tom) = *pick(
                    &mut rng,
                    &[
                        ("....x.......x.xx", ""),
                        ("....x...x.x.xxxx", ""),
                        ("....x.......", "............xxxx"),
                        ("....x...", "........x.x.xxxx"),
                        ("....x.......x...", "..........x...xx"),
                    ],
                );
                patterns[1] = format!("{snare:.<16}");
                tom_pattern = tom.to_owned();
            }
            for ((line, pattern), piece) in drums.iter_mut().zip(&patterns).zip(kit) {
                drum_bar(line, pattern, beats, piece.1, level);
            }
            drum_bar(&mut toms, &tom_pattern, beats, 110.0, level);
            if index == 0 && energy >= 0.85 {
                crash.note("205.3hz", beats, 0.75);
            } else {
                crash.rest(beats);
            }
        }
    }

    let punch = (p.number("punch", 0.55) + 0.2 * push).clamp(0.25, 0.75);
    let punch = if style.group() == "chill" || style == Style::Lofi {
        punch * 0.65
    } else {
        punch
    };
    let [kick, snare, hat, perc] = drums;
    let drum = |piece: Piece| instruments::drum(piece.0, piece.2, piece.3);
    let tracks = [
        lead.track(lead_voice, 0.6, 0.1),
        harmony.track(chord_voice, if power { 0.45 } else { 0.34 }, -0.22),
        bass.track(bass_voice, 0.6, 0.0),
        arp.track(arp_voice, 0.22, 0.45),
        reply.track(counter_voice.clone(), 0.56, -0.28),
        counter.track(counter_voice, 0.2, -0.45),
        kick.track(drum(kit[0]), punch + 0.3, 0.0),
        snare.track(drum(kit[1]), punch * 0.7, 0.05),
        hat.track(drum(kit[2]), punch * 0.3, -0.3),
        perc.track(drum(kit[3]), punch * 0.35, 0.35),
        toms.track(instruments::drum(Drum::Tom, 0.35, 0.5), punch * 0.7, -0.15),
        crash.track(instruments::drum(Drum::Cymbal, 1.8, 0.4), 0.2, 0.3),
    ];
    let (room, wet) = p.pair("rev");
    let echo = p.number("echo", 0.0);
    Score {
        name: format!("{}-{}", style.name(), options.mood.name()),
        bpm,
        swing: under.number("swing", 0.0),
        humanize: p.number("hum", 0.6),
        loudness: Some(p.number("loud", -16.0)),
        tracks: tracks.into_iter().flatten().collect(),
        echo: (echo > 0.0).then_some(Echo {
            beats: 0.75,
            feedback: 0.35,
            mix: echo,
        }),
        reverb: Some(Reverb {
            room: (room + mood.space * 0.5).min(1.0),
            mix: (wet + mood.space * 0.4).min(0.6),
            damp: (1.0 - 0.6 * mood.brightness).clamp(0.2, 0.8),
        }),
        ..Score::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrangements_fit_short_and_odd_lengths() {
        for &plan in FORMS {
            for bars in 1..=128 {
                let sections = form(bars, plan);
                assert_eq!(sections.iter().map(|s| s.bars).sum::<u32>(), bars);
                assert!(sections.iter().all(|s| s.bars > 0));
            }
        }
    }

    #[test]
    fn default_length_has_distinct_openings_and_endings() {
        let mut shapes = std::collections::HashSet::new();
        for &plan in FORMS {
            let parts = form(16, plan);
            shapes.insert((parts[0].letter, parts.last().unwrap().letter));
        }
        assert!(shapes.len() >= 8);
    }
}
