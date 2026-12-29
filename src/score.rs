//! The input format: a score of tracks, each an instrument playing notes.
//! Written as Rust values or as JSON; every field except the notes has a default.

use anyhow::{bail, ensure, Context, Result};
use serde::{Deserialize, Serialize};

use crate::quality::Quality;

/// Longest sound that can be rendered, in seconds.
pub const MAX_SECONDS: f64 = 600.0;
const MAX_TRACKS: usize = 512;
const MAX_NOTES: usize = 100_000;
/// Total length of all notes, which bounds the rendering work.
const MAX_VOICE_SECONDS: f64 = 60_000.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Score {
    pub name: String,
    /// Selects independent excitation noise for a generated soundscape.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noise_seed: Option<u32>,
    /// Beats per minute. At 60, note lengths are in seconds.
    pub bpm: f64,
    /// Level of the loudest sample in the result, 0 to 1.
    pub peak: f64,
    /// Delays off-beat eighth notes, 0 (straight) to 0.5.
    pub swing: f64,
    /// Random timing and loudness variation between notes, 0 to 1.
    pub humanize: f64,
    /// Target loudness in LUFS. Without it the result is only peak normalized.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loudness: Option<f64>,
    /// Seconds of crossfade that make the result loop without a seam; 0 is off.
    pub loop_fade: f64,
    /// How polished the result sounds.
    pub quality: Quality,
    pub tracks: Vec<Track>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub echo: Option<Echo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reverb: Option<Reverb>,
}

impl Default for Score {
    fn default() -> Self {
        Self {
            name: "untitled".to_owned(),
            noise_seed: None,
            bpm: 120.0,
            peak: 0.89,
            swing: 0.0,
            humanize: 0.0,
            loudness: None,
            loop_fade: 0.0,
            quality: Quality::default(),
            tracks: Vec::new(),
            echo: None,
            reverb: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Track {
    /// An instrument object, or the name of one in the library such as `"piano"`.
    #[serde(deserialize_with = "instrument_or_name")]
    pub instrument: Instrument,
    /// Notes separated by spaces: `C4`, `F#3:0.5`, `440hz:2@0.6`,
    /// `C4+E4+G4:4` for a chord, `r:1` for a rest. `|` is ignored.
    pub notes: String,
    pub gain: f64,
    /// -1 is left, 1 is right.
    pub pan: f64,
    /// Beats of silence before the first note.
    pub start: f64,
    /// Times the notes are played.
    pub repeat: u32,
}

impl Default for Track {
    fn default() -> Self {
        Self {
            instrument: Instrument::default(),
            notes: String::new(),
            gain: 1.0,
            pan: 0.0,
            start: 0.0,
            repeat: 1,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Wave {
    #[default]
    Sine,
    Square,
    Saw,
    Triangle,
    /// White noise.
    Noise,
    /// Noise that falls 3 dB per octave.
    Pink,
    /// Noise that falls 6 dB per octave.
    Brown,
    /// Plucked string (Karplus-Strong); `decay` is the ring time.
    Pluck,
    /// Struck or blown resonator made of partials; see `material`.
    Modal,
    /// Drum synthesizer; see `drum`.
    Drum,
}

macro_rules! named {
    ($(#[$meta:meta])* $name:ident: $first:ident $first_name:literal, $($variant:ident $text:literal),+) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "lowercase")]
        pub enum $name {
            #[default]
            $first,
            $($variant),+
        }

        impl $name {
            pub const ALL: &'static [Self] = &[Self::$first, $(Self::$variant),+];

            pub fn name(self) -> &'static str {
                match self {
                    Self::$first => $first_name,
                    $(Self::$variant => $text),+
                }
            }
        }
    };
}

named! {
    /// Partial structure used by [`Wave::Modal`].
    Material: Piano "piano", Marimba "marimba", Vibraphone "vibraphone", Bell "bell",
    Glass "glass", Kalimba "kalimba", Wood "wood", Metal "metal", Organ "organ",
    Drawbar "drawbar", Bar "bar", Bowl "bowl", Tube "tube", Chime "chime", Steelpan "steelpan"
}

named! {
    /// Drum used by [`Wave::Drum`]; the note's pitch tunes it.
    Drum: Kick "kick", Snare "snare", Hat "hat", Clap "clap", Tom "tom", Cymbal "cymbal",
    Rim "rim", Shaker "shaker", OpenHat "openhat", Ride "ride", China "china",
    Splash "splash", Cowbell "cowbell", Tambourine "tambourine", Clave "clave",
    Woodblock "woodblock", Conga "conga", Bongo "bongo", Timpani "timpani", Taiko "taiko",
    Gong "gong", Triangle "triangle", Snap "snap", Agogo "agogo", Cabasa "cabasa",
    Anvil "anvil", Impact "impact", Boom "boom"
}

named! {
    /// Vocal formants applied to a whole track.
    Vowel: None "none", A "a", E "e", I "i", O "o", U "u"
}

named! {
    /// Acoustic resonance and articulation profile for studio renders.
    Body: None "none", Bow "bow", Reed "reed", Air "air", Brass "brass",
    Guitar "guitar", Bass "bass", Piano "piano", Wood "wood"
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Instrument {
    pub wave: Wave,
    pub material: Material,
    pub body: Body,
    pub drum: Drum,
    /// Number of detuned copies of the oscillator, 1 to 7, spread by `detune`.
    pub unison: u32,
    /// Stereo width of the unison voices, 0 to 1.
    pub spread: f64,
    /// Level of a sine one octave below.
    pub sub: f64,
    /// Filtered noise that follows the pitch, for blown and bowed sounds.
    pub breath: f64,
    /// Brightness of plucked strings and struck resonators, 0 to 1.
    pub bright: f64,
    /// Seconds for the FM depth to die away; 0 keeps it constant.
    pub fm_decay: f64,
    /// Seconds before vibrato reaches full depth.
    pub vibrato_delay: f64,
    /// Stereo chorus amount.
    pub chorus: f64,
    /// Share of the score's reverb this instrument gets.
    pub send: f64,
    /// Square wave duty cycle.
    pub duty: f64,
    /// Envelope times in seconds; `sustain` is a level from 0 to 1.
    pub attack: f64,
    pub decay: f64,
    pub sustain: f64,
    pub release: f64,
    /// Pitch change over the note, in semitones.
    pub slide: f64,
    pub vibrato_rate: f64,
    /// Semitones.
    pub vibrato_depth: f64,
    /// Modulator frequency as a multiple of the note.
    pub fm_ratio: f64,
    pub fm_depth: f64,
    pub tremolo_rate: f64,
    pub tremolo_depth: f64,
    /// Share of white noise mixed into the oscillator.
    pub noise: f64,
    /// Cents between unison voices.
    pub detune: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<Filter>,
    /// Saturation; 1 is clean.
    pub drive: f64,
    /// Bit depth of the crusher; 0 is off.
    pub crush: u32,
    /// Semitones above the note of a second layer.
    pub interval: f64,
    /// Level of that second layer; 0 is off.
    pub layer: f64,
    /// Ring modulation with a sine at this multiple of the note; 0 is off.
    pub ring: f64,
    /// Wavefolding, 0 to 1.
    pub fold: f64,
    /// Amplifier and speaker cabinet on the whole track, 0 to 1.
    pub amp: f64,
    pub vowel: Vowel,
}

impl Default for Instrument {
    fn default() -> Self {
        Self {
            wave: Wave::Sine,
            material: Material::Piano,
            body: Body::None,
            drum: Drum::Kick,
            unison: 1,
            spread: 0.5,
            sub: 0.0,
            breath: 0.0,
            bright: 0.5,
            fm_decay: 0.0,
            vibrato_delay: 0.0,
            chorus: 0.0,
            send: 1.0,
            duty: 0.5,
            attack: 0.005,
            decay: 0.08,
            sustain: 0.6,
            release: 0.08,
            slide: 0.0,
            vibrato_rate: 0.0,
            vibrato_depth: 0.0,
            fm_ratio: 0.0,
            fm_depth: 0.0,
            tremolo_rate: 0.0,
            tremolo_depth: 0.0,
            noise: 0.0,
            detune: 0.0,
            filter: None,
            drive: 1.0,
            crush: 0,
            interval: 0.0,
            layer: 0.0,
            ring: 0.0,
            fold: 0.0,
            amp: 0.0,
            vowel: Vowel::None,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FilterKind {
    #[default]
    Low,
    High,
    Band,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Filter {
    pub kind: FilterKind,
    /// Hz.
    pub cutoff: f64,
    pub q: f64,
    /// Cutoff change over the note, in octaves.
    pub sweep: f64,
    pub lfo_rate: f64,
    /// Octaves.
    pub lfo_depth: f64,
    /// Octaves the cutoff starts above its resting value on each note.
    pub env: f64,
    /// Seconds for that envelope to fall.
    pub env_decay: f64,
}

impl Default for Filter {
    fn default() -> Self {
        Self {
            kind: FilterKind::Low,
            cutoff: 2000.0,
            q: 0.7,
            sweep: 0.0,
            lfo_rate: 0.0,
            lfo_depth: 0.0,
            env: 0.0,
            env_decay: 0.2,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Echo {
    pub beats: f64,
    pub feedback: f64,
    pub mix: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reverb {
    /// Room size, 0 to 1.
    pub room: f64,
    pub mix: f64,
    /// How fast high frequencies die away, 0 to 1.
    #[serde(default = "half")]
    pub damp: f64,
}

fn half() -> f64 {
    0.5
}

fn instrument_or_name<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Instrument, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Choice {
        Name(String),
        Custom(Box<serde_json::Value>),
    }
    match Choice::deserialize(deserializer)? {
        Choice::Name(name) => crate::instruments::find(&name)
            .ok_or_else(|| serde::de::Error::custom(format!("unknown instrument {name:?}"))),
        Choice::Custom(value) => Instrument::deserialize(*value).map_err(serde::de::Error::custom),
    }
}

/// One parsed note or chord; no pitches means a rest.
#[derive(Debug, Clone, PartialEq)]
pub struct Note {
    pub pitches: Vec<f64>,
    pub beats: f64,
    pub velocity: f64,
}

/// Frequency of a MIDI note number (69 is A4, 440 Hz).
pub fn midi_hz(midi: i32) -> f64 {
    440.0 * 2f64.powf(f64::from(midi - 69) / 12.0)
}

fn parse_pitch(text: &str) -> Result<f64> {
    let lower = text.to_ascii_lowercase();
    if let Some(hz) = lower.strip_suffix("hz") {
        let hz: f64 = hz.parse().context("bad frequency")?;
        ensure!(
            (1.0..=20_000.0).contains(&hz),
            "frequency must be 1 to 20000 Hz"
        );
        return Ok(hz);
    }
    let mut chars = lower.chars();
    let base = match chars.next() {
        Some('c') => 0,
        Some('d') => 2,
        Some('e') => 4,
        Some('f') => 5,
        Some('g') => 7,
        Some('a') => 9,
        Some('b') => 11,
        _ => bail!("expected a note such as C4, a frequency such as 440hz, or r"),
    };
    let rest = chars.as_str();
    let (shift, octave) = match rest.chars().next() {
        Some('#') => (1, &rest[1..]),
        Some('b') => (-1, &rest[1..]),
        _ => (0, rest),
    };
    let octave: i32 = octave
        .parse()
        .context("a note needs an octave, such as C4")?;
    ensure!((0..=9).contains(&octave), "octave must be 0 to 9");
    Ok(midi_hz((octave + 1) * 12 + base + shift))
}

pub fn parse_notes(text: &str) -> Result<Vec<Note>> {
    text.split_whitespace()
        .filter(|t| *t != "|")
        .map(|token| parse_note(token).with_context(|| format!("bad note {token:?}")))
        .collect()
}

fn parse_note(token: &str) -> Result<Note> {
    let (token, velocity) = match token.split_once('@') {
        Some((head, v)) => (head, v.parse().context("bad velocity")?),
        None => (token, 1.0),
    };
    let (pitch, beats) = match token.split_once(':') {
        Some((head, b)) => (head, b.parse().context("bad length")?),
        None => (token, 1.0),
    };
    ensure!(beats > 0.0 && beats <= MAX_SECONDS, "length out of range");
    ensure!((0.0..=1.0).contains(&velocity), "velocity must be 0 to 1");
    let pitches = if pitch.eq_ignore_ascii_case("r") {
        Vec::new()
    } else {
        pitch.split('+').map(parse_pitch).collect::<Result<_>>()?
    };
    Ok(Note {
        pitches,
        beats,
        velocity,
    })
}

fn check(name: &str, value: f64, lo: f64, hi: f64) -> Result<()> {
    ensure!(
        (lo..=hi).contains(&value),
        "{name} must be between {lo} and {hi}, got {value}"
    );
    Ok(())
}

impl Instrument {
    /// Longest time a note can sound after it is let go, in seconds.
    pub fn tail(&self) -> f64 {
        match self.wave {
            Wave::Drum => self.decay * 1.5 + 0.05,
            _ => self.release,
        }
    }

    fn validate(&self) -> Result<()> {
        check("duty", self.duty, 0.05, 0.95)?;
        check("attack", self.attack, 0.0, 30.0)?;
        check("decay", self.decay, 0.0, 30.0)?;
        check("sustain", self.sustain, 0.0, 1.0)?;
        check("release", self.release, 0.0, 30.0)?;
        check("slide", self.slide, -96.0, 96.0)?;
        check("vibrato_rate", self.vibrato_rate, 0.0, 200.0)?;
        check("vibrato_depth", self.vibrato_depth, 0.0, 48.0)?;
        check("fm_ratio", self.fm_ratio, 0.0, 32.0)?;
        check("fm_depth", self.fm_depth, 0.0, 32.0)?;
        check("tremolo_rate", self.tremolo_rate, 0.0, 200.0)?;
        check("tremolo_depth", self.tremolo_depth, 0.0, 1.0)?;
        check("noise", self.noise, 0.0, 1.0)?;
        check("detune", self.detune, 0.0, 1200.0)?;
        ensure!((1..=7).contains(&self.unison), "unison must be 1 to 7");
        check("spread", self.spread, 0.0, 1.0)?;
        check("sub", self.sub, 0.0, 1.0)?;
        check("breath", self.breath, 0.0, 1.0)?;
        check("bright", self.bright, 0.0, 1.0)?;
        check("fm_decay", self.fm_decay, 0.0, 30.0)?;
        check("vibrato_delay", self.vibrato_delay, 0.0, 10.0)?;
        check("chorus", self.chorus, 0.0, 1.0)?;
        check("send", self.send, 0.0, 2.0)?;
        check("drive", self.drive, 1.0, 20.0)?;
        check("interval", self.interval, -48.0, 48.0)?;
        check("layer", self.layer, 0.0, 1.0)?;
        check("ring", self.ring, 0.0, 32.0)?;
        check("fold", self.fold, 0.0, 1.0)?;
        check("amp", self.amp, 0.0, 1.0)?;
        ensure!(
            self.crush == 0 || (2..=16).contains(&self.crush),
            "crush must be 0 or 2 to 16"
        );
        if let Some(f) = &self.filter {
            check("filter cutoff", f.cutoff, 10.0, 20_000.0)?;
            check("filter q", f.q, 0.1, 30.0)?;
            check("filter sweep", f.sweep, -12.0, 12.0)?;
            check("filter lfo_rate", f.lfo_rate, 0.0, 200.0)?;
            check("filter lfo_depth", f.lfo_depth, 0.0, 8.0)?;
            check("filter env", f.env, -10.0, 10.0)?;
            check("filter env_decay", f.env_decay, 0.001, 30.0)?;
        }
        Ok(())
    }
}

impl Score {
    pub fn from_json(text: &str) -> Result<Self> {
        let score: Self = serde_json::from_str(text).context("invalid score")?;
        score.parse()?;
        Ok(score)
    }

    pub fn to_json(&self) -> Result<String> {
        Ok(serde_json::to_string_pretty(self)? + "\n")
    }

    /// Checks every limit and returns the parsed notes of each track.
    pub fn parse(&self) -> Result<Vec<Vec<Note>>> {
        check("bpm", self.bpm, 10.0, 999.0)?;
        check("peak", self.peak, 0.0, 1.0)?;
        check("swing", self.swing, 0.0, 0.5)?;
        check("humanize", self.humanize, 0.0, 1.0)?;
        check("loop_fade", self.loop_fade, 0.0, 10.0)?;
        if let Some(lufs) = self.loudness {
            check("loudness", lufs, -60.0, -6.0)?;
        }
        ensure!(
            (1..=MAX_TRACKS).contains(&self.tracks.len()),
            "a score needs 1 to {MAX_TRACKS} tracks"
        );
        if let Some(e) = &self.echo {
            check("echo beats", e.beats, 0.01, 16.0)?;
            check("echo feedback", e.feedback, 0.0, 0.9)?;
            check("echo mix", e.mix, 0.0, 1.0)?;
        }
        if let Some(r) = &self.reverb {
            check("reverb room", r.room, 0.0, 1.0)?;
            check("reverb mix", r.mix, 0.0, 1.0)?;
            check("reverb damp", r.damp, 0.0, 1.0)?;
        }
        let spb = 60.0 / self.bpm;
        let (mut count, mut voiced) = (0usize, 0.0f64);
        let mut parsed = Vec::with_capacity(self.tracks.len());
        for (i, track) in self.tracks.iter().enumerate() {
            let context = || format!("track {}", i + 1);
            track.instrument.validate().with_context(context)?;
            check("gain", track.gain, 0.0, 8.0).with_context(context)?;
            check("pan", track.pan, -1.0, 1.0).with_context(context)?;
            check("start", track.start, 0.0, 10_000.0).with_context(context)?;
            let notes = parse_notes(&track.notes).with_context(context)?;
            let repeat = track.repeat as usize;
            let beats: f64 = notes.iter().map(|n| n.beats).sum();
            let seconds = (track.start + beats * repeat as f64) * spb;
            ensure!(
                seconds <= MAX_SECONDS,
                "track {} is longer than {MAX_SECONDS} seconds",
                i + 1
            );
            for note in &notes {
                let voices = note.pitches.len().saturating_mul(repeat);
                count = count.saturating_add(voices);
                voiced += voices as f64
                    * (note.beats * spb + track.instrument.tail())
                    * f64::from(track.instrument.unison.max(1))
                    * if track.instrument.layer > 0.0 {
                        2.0
                    } else {
                        1.0
                    };
            }
            ensure!(
                count <= MAX_NOTES && voiced <= MAX_VOICE_SECONDS,
                "the score has too many or too long notes"
            );
            parsed.push(notes);
        }
        Ok(parsed)
    }
}
