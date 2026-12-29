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

/// Declares one of the built-in libraries: an enum whose variants each carry a
/// name, a family, words that mean it in a description, and a spec.
macro_rules! library {
    (
        $(#[$meta:meta])* $kind:ident {
            $first:ident $first_name:literal $first_group:literal $first_words:literal $first_spec:literal,
            $($v:ident $name:literal $group:literal $words:literal $spec:literal,)+
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, Default, PartialEq, Eq, clap::ValueEnum)]
        pub enum $kind {
            #[default]
            #[value(name = $first_name)]
            $first,
            $(#[value(name = $name)] $v,)+
        }

        impl $kind {
            /// Name, family, description words and spec.
            const fn row(self) -> [&'static str; 4] {
                match self {
                    Self::$first => [$first_name, $first_group, $first_words, $first_spec],
                    $(Self::$v => [$name, $group, $words, $spec],)+
                }
            }

            pub fn name(self) -> &'static str {
                self.row()[0]
            }

            /// The family it is listed under.
            pub fn group(self) -> &'static str {
                self.row()[1]
            }

            /// Other words that mean it in a description.
            pub fn words(self) -> &'static str {
                self.row()[2]
            }

            pub(crate) fn spec(self) -> &'static str {
                self.row()[3]
            }
        }
    };
}

pub mod ambience;
mod dsp;
mod fx;
pub mod gui;
pub mod instruments;
pub mod loops;
pub mod mood;
pub mod music;
pub mod player;
pub mod quality;
pub mod request;
pub mod score;
pub mod sfx;
mod spec;
mod styles;
pub mod synth;
mod theory;
pub mod wav;

pub use fx::loudness;
pub use mood::Mood;
pub use quality::Quality;
pub use score::{
    Drum, Echo, Filter, FilterKind, Instrument, Material, Reverb, Score, Track, Vowel, Wave,
};
pub use synth::{Audio, RATE};

/// Turns any text into a random seed, the same on every machine (FNV-1a).
pub fn seed_from(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}
