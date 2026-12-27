//! The instrument library. Scores can name these, e.g. `"instrument": "piano"`.

use crate::score::{Drum, Filter, FilterKind, Instrument, Material, Wave};

/// Names accepted by [`find`], for melodic instruments.
pub const NAMES: [&str; 26] = [
    "piano",
    "epiano",
    "organ",
    "music_box",
    "guitar",
    "steel_guitar",
    "harp",
    "pizzicato",
    "marimba",
    "vibraphone",
    "kalimba",
    "bell",
    "glockenspiel",
    "strings",
    "warm_pad",
    "choir_pad",
    "glass_pad",
    "brass",
    "flute",
    "clarinet",
    "supersaw",
    "lead",
    "chip_lead",
    "pluck_synth",
    "synth_bass",
    "sub_bass",
];

/// Extra names, mostly basses used by the composer.
const MORE: [&str; 2] = ["upright_bass", "chip_bass"];

fn base(wave: Wave, adsr: [f64; 4]) -> Instrument {
    let [attack, decay, sustain, release] = adsr;
    Instrument {
        wave,
        attack,
        decay,
        sustain,
        release,
        ..Instrument::default()
    }
}

fn lowpass(cutoff: f64, q: f64, env: f64, env_decay: f64) -> Option<Filter> {
    Some(Filter {
        kind: FilterKind::Low,
        cutoff,
        q,
        env,
        env_decay,
        ..Filter::default()
    })
}

fn struck(material: Material, ring: f64, release: f64, bright: f64) -> Instrument {
    Instrument {
        material,
        bright,
        ..base(Wave::Modal, [0.002, ring, 1.0, release])
    }
}

fn plucked(ring: f64, bright: f64, release: f64) -> Instrument {
    Instrument {
        bright,
        ..base(Wave::Pluck, [0.001, ring, 1.0, release])
    }
}

/// A drum from the synthesized kit.
pub fn drum(kind: Drum, decay: f64, bright: f64) -> Instrument {
    Instrument {
        drum: kind,
        bright,
        send: match kind {
            Drum::Kick => 0.05,
            Drum::Hat | Drum::Shaker => 0.25,
            _ => 0.6,
        },
        ..base(Wave::Drum, [0.001, decay, 0.0, 0.02])
    }
}

pub fn find(name: &str) -> Option<Instrument> {
    let found = match name {
        "piano" => struck(Material::Piano, 3.2, 0.35, 0.55),
        "epiano" => Instrument {
            fm_ratio: 1.0,
            fm_depth: 1.6,
            fm_decay: 1.2,
            chorus: 0.45,
            tremolo_rate: 4.2,
            tremolo_depth: 0.18,
            ..base(Wave::Sine, [0.004, 2.2, 0.15, 0.3])
        },
        "organ" => Instrument {
            chorus: 0.6,
            ..struck(Material::Organ, 1.0, 0.08, 0.5)
        },
        "music_box" => Instrument {
            send: 1.3,
            ..struck(Material::Kalimba, 2.4, 1.0, 0.8)
        },
        "guitar" => plucked(2.2, 0.35, 0.25),
        "steel_guitar" => Instrument {
            chorus: 0.25,
            ..plucked(3.0, 0.8, 0.3)
        },
        "harp" => Instrument {
            send: 1.3,
            ..plucked(3.0, 0.5, 1.2)
        },
        "pizzicato" => Instrument {
            unison: 1,
            ..plucked(0.45, 0.3, 0.15)
        },
        "marimba" => struck(Material::Marimba, 1.1, 0.5, 0.5),
        "vibraphone" => Instrument {
            tremolo_rate: 5.2,
            tremolo_depth: 0.3,
            ..struck(Material::Vibraphone, 3.5, 0.6, 0.45)
        },
        "kalimba" => struck(Material::Kalimba, 1.6, 0.6, 0.5),
        "bell" => Instrument {
            send: 1.4,
            ..struck(Material::Bell, 4.0, 2.0, 0.55)
        },
        "glockenspiel" => Instrument {
            send: 1.3,
            ..struck(Material::Glass, 1.8, 0.9, 0.65)
        },
        "strings" => Instrument {
            unison: 5,
            detune: 9.0,
            spread: 0.8,
            vibrato_rate: 5.4,
            vibrato_depth: 0.1,
            vibrato_delay: 0.5,
            chorus: 0.3,
            send: 1.3,
            filter: lowpass(3200.0, 0.7, -0.8, 0.5),
            ..base(Wave::Saw, [0.28, 0.4, 0.85, 0.45])
        },
        "warm_pad" => Instrument {
            unison: 5,
            detune: 13.0,
            spread: 0.95,
            sub: 0.2,
            chorus: 0.4,
            send: 1.3,
            filter: Some(Filter {
                cutoff: 1100.0,
                lfo_rate: 0.11,
                lfo_depth: 0.45,
                ..Filter::default()
            }),
            ..base(Wave::Saw, [0.9, 0.6, 0.8, 1.6])
        },
        "choir_pad" => Instrument {
            unison: 5,
            detune: 11.0,
            spread: 0.9,
            vibrato_rate: 4.8,
            vibrato_depth: 0.14,
            breath: 0.12,
            chorus: 0.5,
            send: 1.5,
            filter: Some(Filter {
                kind: FilterKind::Band,
                cutoff: 850.0,
                q: 1.1,
                ..Filter::default()
            }),
            ..base(Wave::Saw, [0.6, 0.5, 0.9, 1.2])
        },
        "glass_pad" => Instrument {
            fm_ratio: 2.0,
            fm_depth: 0.8,
            unison: 3,
            detune: 8.0,
            chorus: 0.5,
            send: 1.5,
            ..base(Wave::Sine, [0.8, 1.0, 0.7, 2.0])
        },
        "brass" => Instrument {
            unison: 3,
            detune: 8.0,
            spread: 0.5,
            vibrato_rate: 5.2,
            vibrato_depth: 0.12,
            vibrato_delay: 0.35,
            filter: lowpass(1500.0, 0.8, 1.4, 0.35),
            drive: 1.3,
            ..base(Wave::Saw, [0.06, 0.2, 0.8, 0.18])
        },
        "flute" => Instrument {
            breath: 0.22,
            vibrato_rate: 5.0,
            vibrato_depth: 0.18,
            vibrato_delay: 0.4,
            send: 1.2,
            filter: lowpass(4200.0, 0.7, 0.0, 0.2),
            ..base(Wave::Triangle, [0.07, 0.15, 0.85, 0.16])
        },
        "clarinet" => Instrument {
            breath: 0.06,
            vibrato_rate: 4.8,
            vibrato_depth: 0.08,
            vibrato_delay: 0.5,
            filter: lowpass(2200.0, 0.8, 0.4, 0.2),
            ..base(Wave::Square, [0.05, 0.1, 0.85, 0.12])
        },
        "supersaw" => Instrument {
            unison: 7,
            detune: 14.0,
            spread: 0.9,
            chorus: 0.2,
            filter: lowpass(5200.0, 0.8, 0.8, 0.4),
            ..base(Wave::Saw, [0.01, 0.3, 0.7, 0.25])
        },
        "lead" => Instrument {
            unison: 3,
            detune: 10.0,
            spread: 0.4,
            vibrato_rate: 5.5,
            vibrato_depth: 0.18,
            vibrato_delay: 0.3,
            filter: lowpass(2800.0, 1.2, 1.2, 0.3),
            ..base(Wave::Saw, [0.008, 0.2, 0.65, 0.18])
        },
        "chip_lead" => Instrument {
            duty: 0.25,
            vibrato_rate: 6.0,
            vibrato_depth: 0.15,
            vibrato_delay: 0.2,
            send: 0.4,
            ..base(Wave::Square, [0.002, 0.08, 0.6, 0.05])
        },
        "pluck_synth" => Instrument {
            unison: 3,
            detune: 9.0,
            filter: lowpass(700.0, 2.0, 3.2, 0.22),
            ..base(Wave::Saw, [0.002, 0.35, 0.0, 0.12])
        },
        "synth_bass" => Instrument {
            sub: 0.45,
            drive: 1.5,
            send: 0.1,
            filter: lowpass(420.0, 1.4, 2.4, 0.18),
            ..base(Wave::Saw, [0.003, 0.2, 0.6, 0.07])
        },
        "sub_bass" => Instrument {
            send: 0.05,
            drive: 1.2,
            ..base(Wave::Sine, [0.02, 0.2, 0.85, 0.15])
        },
        "upright_bass" => Instrument {
            sub: 0.35,
            send: 0.25,
            filter: lowpass(900.0, 0.7, 0.0, 0.2),
            ..plucked(1.6, 0.25, 0.12)
        },
        "chip_bass" => Instrument {
            send: 0.1,
            ..base(Wave::Triangle, [0.002, 0.1, 0.8, 0.04])
        },
        _ => return None,
    };
    Some(found)
}

/// [`find`] for names known to exist.
pub(crate) fn get(name: &str) -> Instrument {
    find(name).unwrap_or_default()
}

/// Every name [`find`] accepts.
pub fn all_names() -> impl Iterator<Item = &'static str> {
    NAMES.into_iter().chain(MORE)
}
