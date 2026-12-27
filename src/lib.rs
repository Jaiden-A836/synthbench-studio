//! Procedural audio from code.
//!
//! Everything is a [`Score`]: instruments playing notes. Build one yourself,
//! or generate one from a seed with [`sfx`], [`music`] or [`ambience`], then
//! [`render`](synth::render) it to stereo samples.
//!
//! ```
//! use synthbench_studio::{sfx, synth, Mood};
//!
//! let audio = synth::render(&sfx::generate(sfx::Kind::Coin, Mood::Happy, "7")).unwrap();
//! assert!(audio.seconds() > 0.1);
//! ```

pub mod ambience;
mod dsp;
mod fx;
pub mod gui;
pub mod instruments;
pub mod mood;
pub mod music;
pub mod player;
pub mod request;
pub mod score;
pub mod sfx;
pub mod synth;
mod theory;
pub mod wav;

pub use fx::loudness;
pub use mood::Mood;
pub use score::{Drum, Echo, Filter, FilterKind, Instrument, Material, Reverb, Score, Track, Wave};
pub use synth::{Audio, RATE};

/// Turns any text into a random seed, the same on every machine (FNV-1a).
pub fn seed_from(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}
