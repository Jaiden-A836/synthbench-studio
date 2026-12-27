//! Composes a piece from a style, a mood and a seed: a song form made of
//! sections, functional chord progressions with voice leading, motif-based
//! melody, bass, arpeggios and drums.

use std::collections::HashMap;

use clap::ValueEnum;

use crate::instruments;
use crate::mood::{Character, Mood};
use crate::score::{Drum, Echo, Instrument, Reverb, Score, Track};
use crate::seed_from;
use crate::theory::{note_name, progression, voice_lead};
pub use crate::theory::{Key, Mode};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, ValueEnum)]
pub enum Style {
    #[default]
    Cinematic,
    Lofi,
    Synthwave,
    Chiptune,
    Ambient,
    Jazz,
    Pop,
    Classical,
}

impl Style {
    pub fn name(self) -> &'static str {
        match self {
            Self::Cinematic => "cinematic",
            Self::Lofi => "lofi",
            Self::Synthwave => "synthwave",
            Self::Chiptune => "chiptune",
            Self::Ambient => "ambient",
            Self::Jazz => "jazz",
            Self::Pop => "pop",
            Self::Classical => "classical",
        }
    }
}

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
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Comp {
    /// Held chords.
    Sustain,
    /// One strum or stab per half bar, with syncopation.
    Stab,
    /// Broken chord in eighths.
    Broken,
    /// Eighth-note pulse.
    Pulse,
}

struct Palette {
    bpm: (f64, f64),
    modes: &'static [Mode],
    leads: &'static [&'static str],
    chords: &'static [&'static str],
    basses: &'static [&'static str],
    arps: &'static [&'static str],
    comps: &'static [Comp],
    /// Notes per chord.
    size: usize,
    swing: f64,
    reverb: (f64, f64),
    echo: f64,
    loudness: f64,
    /// Kick, snare and hat patterns over 16 steps.
    beats: &'static [[&'static str; 3]],
    snare: Drum,
}

fn palette(style: Style) -> Palette {
    use Mode::{Dorian, Lydian, Major, Minor, Mixolydian};
    let base = Palette {
        bpm: (90.0, 110.0),
        modes: &[Major, Minor],
        leads: &["piano"],
        chords: &["strings"],
        basses: &["upright_bass"],
        arps: &["harp"],
        comps: &[Comp::Sustain],
        size: 3,
        swing: 0.0,
        reverb: (0.5, 0.2),
        echo: 0.08,
        loudness: -16.0,
        beats: &[],
        snare: Drum::Snare,
    };
    match style {
        Style::Cinematic => Palette {
            bpm: (72.0, 104.0),
            modes: &[Minor, Dorian, Major, Lydian],
            leads: &["brass", "strings", "flute", "piano", "choir_pad"],
            chords: &["strings", "choir_pad", "warm_pad"],
            basses: &["sub_bass", "synth_bass"],
            arps: &["harp", "pizzicato", "piano"],
            comps: &[Comp::Sustain, Comp::Pulse],
            reverb: (0.8, 0.3),
            beats: &[
                ["x.......x.......", "............x...", "................"],
                ["x.....x.x.....x.", "........x.......", "................"],
                ["x..x..x.x..x..x.", "....x.......x...", "................"],
            ],
            ..base
        },
        Style::Lofi => Palette {
            bpm: (68.0, 88.0),
            modes: &[Dorian, Minor, Major],
            leads: &["epiano", "vibraphone", "guitar", "flute", "kalimba"],
            chords: &["epiano", "piano", "guitar"],
            basses: &["upright_bass", "sub_bass"],
            arps: &["kalimba", "vibraphone"],
            comps: &[Comp::Sustain, Comp::Stab, Comp::Broken],
            size: 4,
            swing: 0.24,
            reverb: (0.4, 0.18),
            beats: &[
                ["x......x..x.....", "....x.......x...", "x.x.x.x.x.x.x.x."],
                ["x.........x..x..", "....x.......x...", "x.x.x.xxx.x.x.x."],
                ["x..x......x.....", "....x.......x..x", "..x...x...x...x."],
            ],
            ..base
        },
        Style::Synthwave => Palette {
            bpm: (92.0, 118.0),
            modes: &[Minor, Dorian, Mixolydian],
            leads: &["lead", "supersaw", "pluck_synth"],
            chords: &["warm_pad", "supersaw"],
            basses: &["synth_bass"],
            arps: &["pluck_synth", "glockenspiel"],
            comps: &[Comp::Sustain, Comp::Pulse],
            reverb: (0.6, 0.22),
            echo: 0.18,
            loudness: -15.0,
            beats: &[
                ["x...x...x...x...", "....x.......x...", "..x...x...x...x."],
                ["x.......x.x.....", "....x.......x...", "x.x.x.x.x.x.x.x."],
            ],
            snare: Drum::Clap,
            ..base
        },
        Style::Chiptune => Palette {
            bpm: (120.0, 160.0),
            modes: &[Major, Mixolydian, Minor],
            leads: &["chip_lead"],
            chords: &["chip_lead"],
            basses: &["chip_bass"],
            arps: &["chip_lead"],
            comps: &[Comp::Broken, Comp::Stab],
            reverb: (0.15, 0.06),
            echo: 0.1,
            loudness: -15.0,
            beats: &[
                ["x.......x.......", "....x.......x...", "x.x.x.x.x.x.x.x."],
                ["x.....x.x.....x.", "....x.......x...", "xxxxxxxxxxxxxxxx"],
                ["x..x..x.x..x..x.", "....x.......x..x", "..x...x...x...x."],
            ],
            ..base
        },
        Style::Ambient => Palette {
            bpm: (54.0, 72.0),
            modes: &[Lydian, Major, Dorian, Minor],
            leads: &["bell", "glass_pad", "music_box", "flute", "vibraphone"],
            chords: &["warm_pad", "glass_pad", "choir_pad"],
            basses: &["sub_bass"],
            arps: &["harp", "kalimba", "music_box"],
            comps: &[Comp::Sustain],
            size: 4,
            reverb: (0.92, 0.42),
            echo: 0.2,
            loudness: -18.0,
            ..base
        },
        Style::Jazz => Palette {
            bpm: (88.0, 140.0),
            modes: &[Dorian, Major, Mixolydian, Minor],
            leads: &["vibraphone", "piano", "clarinet", "flute"],
            chords: &["piano", "epiano", "guitar"],
            basses: &["upright_bass"],
            arps: &["piano"],
            comps: &[Comp::Stab],
            size: 4,
            swing: 0.33,
            reverb: (0.35, 0.16),
            loudness: -17.0,
            beats: &[
                ["x.......x.......", "..........x.....", "x...x.x.x...x.x."],
                ["................", "......x.......x.", "x...x.x.x...x.x."],
            ],
            snare: Drum::Rim,
            ..base
        },
        Style::Pop => Palette {
            bpm: (96.0, 128.0),
            modes: &[Major, Minor, Mixolydian],
            leads: &["piano", "supersaw", "steel_guitar", "marimba", "lead"],
            chords: &["steel_guitar", "piano", "warm_pad"],
            basses: &["synth_bass", "upright_bass"],
            arps: &["marimba", "pluck_synth"],
            comps: &[Comp::Stab, Comp::Pulse, Comp::Broken],
            loudness: -15.0,
            beats: &[
                ["x.......x.x.....", "....x.......x...", "x.x.x.x.x.x.x.x."],
                ["x...x...x...x...", "....x.......x...", "..x...x...x...x."],
                ["x.....x.x..x....", "....x.......x...", "x.xxx.x.x.xxx.x."],
            ],
            snare: Drum::Clap,
            ..base
        },
        Style::Classical => Palette {
            bpm: (72.0, 120.0),
            modes: &[Major, Minor],
            leads: &["piano", "flute", "clarinet", "strings"],
            chords: &["piano", "strings", "harp"],
            basses: &["upright_bass", "strings"],
            arps: &["piano", "harp"],
            comps: &[Comp::Broken, Comp::Sustain],
            reverb: (0.7, 0.25),
            echo: 0.0,
            loudness: -18.0,
            ..base
        },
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

fn form(bars: u32) -> Vec<Section> {
    let part = |letter, bars, energy| Section {
        letter,
        bars,
        energy,
    };
    if bars <= 4 {
        return vec![part('A', bars, 0.8)];
    }
    if bars <= 12 {
        let first = bars / 2;
        return vec![part('A', first, 0.65), part('B', bars - first, 0.95)];
    }
    let edge = if bars >= 24 { 4 } else { 2 };
    let mut sections = vec![part('I', edge, 0.3)];
    let plan = [
        ('A', 0.6),
        ('B', 0.95),
        ('A', 0.7),
        ('B', 1.0),
        ('C', 0.45),
        ('B', 1.0),
    ];
    let mut left = bars - 2 * edge;
    for (letter, energy) in plan.into_iter().cycle() {
        if left == 0 {
            break;
        }
        let length = if left < 12 { left } else { 8 };
        sections.push(part(letter, length, energy));
        left -= length;
    }
    sections.push(part('O', edge, 0.3));
    sections
}

/// Rhythms for one bar of four beats, from sparse to busy. Negative is a rest.
const RHYTHMS: [&[f64]; 14] = [
    &[3.0, 1.0],
    &[2.0, 2.0],
    &[-1.0, 1.0, 2.0],
    &[2.0, 1.0, 1.0],
    &[1.5, 0.5, 2.0],
    &[1.0, 1.0, 2.0],
    &[1.5, 1.5, 1.0],
    &[1.0, 0.5, 0.5, 1.0, 1.0],
    &[-0.5, 0.5, 1.0, 0.5, 1.5],
    &[1.5, 0.5, 1.0, 0.5, 0.5],
    &[0.5, 0.5, 0.5, 0.5, 2.0],
    &[0.75, 0.75, 0.5, 1.0, 1.0],
    &[0.5, 0.5, 1.0, 0.5, 0.5, 0.5, 0.5],
    &[0.5, 0.25, 0.25, 0.5, 0.5, 1.0, 0.5, 0.5],
];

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
            let at = center + (rng.f64() - 0.5) * 6.0;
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

/// The melody of one section as (midi or rest, beats).
fn melody(
    rng: &mut fastrand::Rng,
    key: Key,
    chords: &[i32],
    motif: &Motif,
    octave: i32,
    final_tonic: bool,
) -> Vec<(Option<i32>, f64)> {
    let mut degree = chords[0] + 2;
    let mut step = 0;
    let mut notes = Vec::new();
    for (bar, &chord) in chords.iter().enumerate() {
        // Every fourth bar ends the phrase; the third varies the first.
        let cadence = bar % 4 == 3 || bar + 1 == chords.len();
        let rhythm: &[f64] = if cadence {
            pick(rng, &[&[1.0, 3.0][..], &[2.0, -2.0], &[1.0, 1.0, 2.0]])
        } else {
            motif.rhythms[bar % 2]
        };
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
            let mut movement = motif.contour[step % motif.contour.len()];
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
                let home = if final_tonic && bar + 1 == chords.len() {
                    0
                } else {
                    chord
                };
                degree = (-1..=1)
                    .map(|o| home + 7 * o)
                    .min_by_key(|t| (t - degree).abs())
                    .unwrap_or(home);
            }
            let note = key.chord(degree, 1, octave)[0];
            let note = if key.mode == Mode::Minor && chord == 4 && degree.rem_euclid(7) == 6 {
                note + 1
            } else {
                note
            };
            notes.push((Some(note), length));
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

fn comp_bar(line: &mut Line, comp: Comp, notes: &[i32], rng: &mut fastrand::Rng, level: f64) {
    let all = chord_text(notes);
    match comp {
        Comp::Sustain => line.note(&all, 4.0, level),
        Comp::Stab => {
            let pattern: &[f64] = pick(
                rng,
                &[
                    &[1.5, 2.5][..],
                    &[-0.5, 1.0, -0.5, 2.0],
                    &[1.0, -0.5, 1.5, 1.0],
                    &[2.0, 2.0],
                ],
            );
            for &length in pattern {
                if length < 0.0 {
                    line.rest(-length);
                } else {
                    line.note(&all, length, level);
                }
            }
        }
        Comp::Broken => {
            let order = [0, 1, 2, 1, 3, 1, 2, 1];
            for (i, step) in order.into_iter().enumerate() {
                let note = notes.get(step).copied().unwrap_or_else(|| notes[0] + 12);
                let accent = if i % 4 == 0 { 1.0 } else { 0.75 };
                line.note(&note_name(note), 0.5, level * accent);
            }
        }
        Comp::Pulse => {
            for i in 0..8 {
                let accent = if i % 2 == 0 { 1.0 } else { 0.6 };
                line.note(&all, 0.5, level * accent);
            }
        }
    }
}

fn bass_bar(line: &mut Line, shape: usize, root: i32, next: i32, level: f64) {
    let name = note_name(root);
    let fifth = note_name(root + 7);
    let octave = note_name(root + 12);
    // A half step below the next root leads into it.
    let approach = note_name(next - 1);
    match shape {
        0 => line.note(&name, 4.0, level),
        1 => {
            line.note(&name, 2.0, level);
            line.note(&fifth, 2.0, level * 0.8);
        }
        2 => {
            line.note(&name, 1.5, level);
            line.rest(0.5);
            line.note(&name, 1.0, level * 0.7);
            line.note(&fifth, 1.0, level * 0.8);
        }
        3 => {
            for i in 0..8 {
                let pitch = if i % 2 == 0 { &name } else { &octave };
                line.note(pitch, 0.5, level * if i % 2 == 0 { 1.0 } else { 0.7 });
            }
        }
        4 => {
            line.note(&name, 1.0, level);
            line.note(&note_name(root + 4), 1.0, level * 0.75);
            line.note(&fifth, 1.0, level * 0.85);
            line.note(&approach, 1.0, level * 0.75);
        }
        _ => {
            for i in 0..8 {
                line.note(&name, 0.5, level * if i % 2 == 0 { 0.9 } else { 0.65 });
            }
        }
    }
}

fn drum_bar(line: &mut Line, pattern: &str, hz: f64, level: f64) {
    for (i, step) in pattern.chars().enumerate() {
        if step == 'x' {
            let accent = if i % 4 == 0 { 1.0 } else { 0.72 };
            line.note(&format!("{hz}hz"), 0.25, level * accent);
        } else {
            line.rest(0.25);
        }
    }
}

struct Chosen {
    lead: Instrument,
    chords: Instrument,
    bass: Instrument,
    arp: Instrument,
}

fn shaded(name: &str, mood: Character) -> Instrument {
    let mut instrument = instruments::get(name);
    instrument.bright = (instrument.bright * mood.brightness).clamp(0.0, 1.0);
    if let Some(f) = &mut instrument.filter {
        f.cutoff = (f.cutoff * mood.brightness).clamp(80.0, 16_000.0);
    }
    instrument
}

pub fn compose(options: &Options, seed: &str) -> Score {
    let style = options.style;
    let mut rng = fastrand::Rng::with_seed(seed_from(seed) ^ seed_from(style.name()));
    let p = palette(style);
    let mood = options.mood.character();
    let modes = if mood.modes.is_empty() {
        p.modes
    } else {
        mood.modes
    };
    let key = options.key.unwrap_or_else(|| Key {
        tonic: rng.i32(0..12),
        mode: *pick(&mut rng, modes),
    });
    let bpm = options
        .bpm
        .unwrap_or_else(|| ((p.bpm.0 + rng.f64() * (p.bpm.1 - p.bpm.0)) * mood.tempo).round());
    let density = mood.density;

    let mut choose = |wanted: &Option<String>, list: &[&str]| {
        let random = *pick(&mut rng, list);
        let name = wanted.as_deref().filter(|n| instruments::find(n).is_some());
        shaded(name.unwrap_or(random), mood)
    };
    let chosen = Chosen {
        lead: choose(&options.lead, p.leads),
        chords: choose(&options.chords, p.chords),
        bass: choose(&options.bass, p.basses),
        arp: choose(&None, p.arps),
    };
    let comp = *pick(&mut rng, p.comps);
    // Dense moods pick the busier bass lines.
    let basses: &[usize] = match style {
        Style::Ambient => &[0],
        Style::Jazz => &[4],
        Style::Synthwave | Style::Chiptune => &[3, 5, 2],
        Style::Cinematic | Style::Classical => &[0, 1],
        _ if density > 0.65 => &[2, 3, 5],
        _ => &[0, 1, 2],
    };
    let beat = if p.beats.is_empty() || !options.drums {
        None
    } else {
        Some(*pick(&mut rng, p.beats))
    };

    let mut lead = Line::default();
    let mut harmony = Line::default();
    let mut bass = Line::default();
    let mut arp = Line::default();
    let mut kit: [Line; 4] = Default::default();

    // Each letter gets its own harmony, motif, melody and bass line.
    let mut ideas: HashMap<char, (Vec<i32>, Motif, u64, usize)> = HashMap::new();
    let sections = form(options.bars);
    let mut voicing = key.chord(0, p.size, 3);
    let use_arp = style == Style::Ambient || rng.f64() < 0.7;
    let total = sections.len();
    for (number, section) in sections.iter().enumerate() {
        let letter = match section.letter {
            'I' | 'O' => 'A',
            other => other,
        };
        let idea = ideas.entry(letter).or_insert_with(|| {
            let start = match letter {
                'A' => 0,
                'B' => *pick(&mut rng, &[3, 5, 0]),
                _ => *pick(&mut rng, &[5, 3, 1]),
            };
            let start = if key.chord(start, 3, 3)[2] - key.chord(start, 3, 3)[0] == 6 {
                3
            } else {
                start
            };
            let chords = progression(&mut rng, key, 4, start);
            let lift = if letter == 'B' { 0.15 } else { 0.0 };
            let motif = Motif::new(&mut rng, (density + lift).min(1.0));
            (chords, motif, rng.u64(..), *pick(&mut rng, basses))
        });
        let (loop_chords, motif, melody_seed, bass_shape) = idea;
        let mut chords: Vec<i32> = (0..section.bars as usize)
            .map(|b| loop_chords[b % loop_chords.len()])
            .collect();
        let last_section = number + 1 == total;
        if last_section {
            // The piece comes home.
            if let Some(end) = chords.last_mut() {
                *end = 0;
            }
        }
        let energy = section.energy;
        let level = (0.55 + 0.45 * energy) * mood.velocity;
        let beats = f64::from(section.bars) * 4.0;

        let quiet_edge = section.letter == 'I' && total > 2;
        if quiet_edge {
            lead.rest(beats);
        } else {
            let octave = 4 + mood.register + i32::from(letter == 'B' && style != Style::Jazz);
            let mut line_rng = fastrand::Rng::with_seed(*melody_seed);
            for (note, length) in melody(&mut line_rng, key, &chords, motif, octave, last_section) {
                match note {
                    Some(n) => lead.note(&note_name(n), length, level * 0.95),
                    None => lead.rest(length),
                }
            }
        }

        for (bar, &chord) in chords.iter().enumerate() {
            let size = if p.size == 3 && chord == 4 && density > 0.4 {
                4
            } else {
                p.size
            };
            voicing = voice_lead(&key.chord(chord, size, 3), &voicing, 57);
            let final_bar = last_section && bar + 1 == chords.len();
            let comping = if final_bar || energy < 0.5 {
                Comp::Sustain
            } else {
                comp
            };
            comp_bar(&mut harmony, comping, &voicing, &mut rng, level * 0.85);

            let mut root = key.midi(chord, 2);
            if root > 45 {
                root -= 12;
            }
            let next = chords.get(bar + 1).map_or(root, |&c| {
                let n = key.midi(c, 2);
                if n > 45 {
                    n - 12
                } else {
                    n
                }
            });
            if quiet_edge {
                bass.rest(4.0);
            } else {
                let shape = if final_bar || energy < 0.5 {
                    0
                } else {
                    *bass_shape
                };
                bass_bar(&mut bass, shape, root, next, level);
            }

            if use_arp && energy >= 0.9 || style == Style::Ambient && energy >= 0.5 {
                let tones = key.chord(chord, 3, 5);
                let step = if style == Style::Ambient { 1.0 } else { 0.5 };
                let order: &[usize] =
                    pick(&mut rng, &[&[0, 1, 2, 1][..], &[2, 1, 0, 1], &[0, 2, 1, 2]]);
                for i in 0..(4.0 / step) as usize {
                    if style == Style::Ambient && rng.f64() < 0.5 {
                        arp.rest(step);
                    } else {
                        let note = tones[order[i % order.len()]];
                        arp.note(&note_name(note), step, level * 0.6);
                    }
                }
            } else {
                arp.rest(4.0);
            }

            match beat {
                Some(pattern) if energy >= 0.5 => {
                    let fill = bar + 1 == chords.len() && !last_section;
                    let snare = if fill { "....x.......x.xx" } else { pattern[1] };
                    let hats = if energy < 0.65 && density < 0.6 {
                        "x...x...x...x..."
                    } else {
                        pattern[2]
                    };
                    drum_bar(&mut kit[0], pattern[0], 52.0, level);
                    drum_bar(&mut kit[1], snare, 190.0, level);
                    drum_bar(&mut kit[2], hats, 205.3, level * 0.8);
                    if bar == 0 && energy >= 0.9 {
                        kit[3].note("205.3hz", 4.0, 0.7);
                    } else {
                        kit[3].rest(4.0);
                    }
                }
                _ => kit.iter_mut().for_each(|line| line.rest(4.0)),
            }
        }
    }

    let [kick, snare, hat, cymbal] = kit;
    let punch = if style == Style::Lofi { 0.35 } else { 0.55 };
    let tracks = [
        lead.track(chosen.lead, 0.62, 0.1),
        harmony.track(chosen.chords, 0.34, -0.22),
        bass.track(chosen.bass, 0.6, 0.0),
        arp.track(chosen.arp, 0.22, 0.45),
        kick.track(instruments::drum(Drum::Kick, 0.42, 0.4), punch + 0.3, 0.0),
        snare.track(instruments::drum(p.snare, 0.2, punch), punch * 0.7, 0.05),
        hat.track(instruments::drum(Drum::Hat, 0.06, 0.4), punch * 0.3, -0.3),
        cymbal.track(instruments::drum(Drum::Cymbal, 1.8, 0.4), 0.2, 0.3),
    ];
    let (room, wet) = p.reverb;
    Score {
        name: format!("{}-{}", style.name(), options.mood.name()),
        bpm,
        swing: p.swing,
        humanize: if style == Style::Chiptune { 0.0 } else { 0.6 },
        loudness: Some(p.loudness),
        tracks: tracks.into_iter().flatten().collect(),
        echo: (p.echo > 0.0).then_some(Echo {
            beats: 0.75,
            feedback: 0.35,
            mix: p.echo,
        }),
        reverb: Some(Reverb {
            room: (room + mood.space * 0.5).min(1.0),
            mix: (wet + mood.space * 0.4).min(0.6),
            damp: (1.0 - 0.6 * mood.brightness).clamp(0.2, 0.8),
        }),
        ..Score::default()
    }
}
