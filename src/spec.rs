//! The compact text format the built-in libraries are written in: words and
//! `key=value` pairs, where a value may be a list (`1,2`) and a number may be a
//! range (`200~400`) that the seed picks from.

use crate::score::{Drum, Filter, FilterKind, Instrument, Material, Vowel, Wave};

/// Picks a number from `lo~hi`, or reads a plain one. `roll` is 0 to 1.
pub fn number(text: &str, roll: impl FnOnce() -> f64) -> f64 {
    let parse = |t: &str| t.parse::<f64>().unwrap_or(0.0);
    match text.split_once('~') {
        Some((lo, hi)) => parse(lo) + roll() * (parse(hi) - parse(lo)),
        None => parse(text),
    }
}

/// The value of `key`, if the spec has it.
pub fn get<'a>(spec: &'a str, key: &str) -> Option<&'a str> {
    spec.split_whitespace()
        .filter_map(|t| t.split_once('='))
        .filter(|(k, _)| *k == key)
        .map(|(_, v)| v)
        .next_back()
}

/// Applies a bare word naming a waveform, resonator or drum.
fn source(i: &mut Instrument, word: &str) -> bool {
    let wave = match word {
        "sine" => Wave::Sine,
        "square" => Wave::Square,
        "saw" => Wave::Saw,
        "tri" => Wave::Triangle,
        "noise" => Wave::Noise,
        "pink" => Wave::Pink,
        "brown" => Wave::Brown,
        "pluck" => Wave::Pluck,
        _ => {
            if let Some(&material) = Material::ALL.iter().find(|m| m.name() == word) {
                i.wave = Wave::Modal;
                i.material = material;
                return true;
            }
            if let Some(&kind) = Drum::ALL.iter().find(|d| d.name() == word) {
                i.wave = Wave::Drum;
                i.drum = kind;
                return true;
            }
            return false;
        }
    };
    i.wave = wave;
    true
}

fn filter(i: &mut Instrument) -> &mut Filter {
    i.filter.get_or_insert_with(Filter::default)
}

/// Applies one token of a spec to an instrument. Unknown tokens return false so
/// callers can handle their own keys.
pub fn apply(i: &mut Instrument, token: &str, roll: &mut dyn FnMut() -> f64) -> bool {
    let Some((key, value)) = token.split_once('=') else {
        return source(i, token);
    };
    let v: Vec<f64> = value.split(',').map(|t| number(t, &mut *roll)).collect();
    let at = |n: usize, default: f64| v.get(n).copied().unwrap_or(default);
    let one = at(0, 0.0);
    match key {
        "e" => {
            (i.attack, i.decay) = (one, at(1, i.decay));
            (i.sustain, i.release) = (at(2, i.sustain), at(3, i.release));
        }
        // Struck and plucked sounds: ring time and release.
        "k" => {
            (i.attack, i.decay, i.sustain) = (0.001, one, 1.0);
            i.release = at(1, i.release);
        }
        "u" => {
            i.unison = (one as u32).clamp(1, 7);
            (i.detune, i.spread) = (at(1, 10.0), at(2, i.spread));
        }
        "lp" | "hp" | "bp" => {
            let f = filter(i);
            f.kind = match key {
                "lp" => FilterKind::Low,
                "hp" => FilterKind::High,
                _ => FilterKind::Band,
            };
            (f.cutoff, f.q) = (one, at(1, 0.7));
            (f.env, f.env_decay) = (at(2, 0.0), at(3, 0.2));
        }
        "lfo" => {
            let f = filter(i);
            (f.lfo_rate, f.lfo_depth) = (one, at(1, 0.5));
        }
        "sweep" => filter(i).sweep = one,
        "vib" => {
            (i.vibrato_rate, i.vibrato_depth) = (one, at(1, 0.15));
            i.vibrato_delay = at(2, 0.0);
        }
        "trem" => (i.tremolo_rate, i.tremolo_depth) = (one, at(1, 0.3)),
        "fm" => {
            (i.fm_ratio, i.fm_depth) = (one, at(1, 1.0));
            i.fm_decay = at(2, 0.0);
        }
        "oct" => (i.interval, i.layer) = (one, at(1, 0.5)),
        "sub" => i.sub = one,
        "breath" => i.breath = one,
        "bright" => i.bright = one,
        "nz" => i.noise = one,
        "dr" => i.drive = one,
        "crush" => i.crush = one as u32,
        "cho" => i.chorus = one,
        "send" => i.send = one,
        "duty" => i.duty = one,
        "sl" => i.slide = one,
        "ring" => i.ring = one,
        "fold" => i.fold = one,
        "amp" => i.amp = one,
        "vowel" => {
            i.vowel = match value {
                "a" => Vowel::A,
                "e" => Vowel::E,
                "i" => Vowel::I,
                "o" => Vowel::O,
                "u" => Vowel::U,
                _ => Vowel::None,
            }
        }
        _ => return false,
    }
    true
}
