//! Builds a score in code and writes it to a WAV file:
//! `cargo run --example melody`

use std::path::Path;

use synthbench_studio::{synth, wav, Instrument, Score, Track, Wave};

fn main() -> anyhow::Result<()> {
    // Inputs decide the sound: here, numbers become notes of a pentatonic scale.
    let data = [3, 1, 4, 1, 5, 9, 2, 6, 5, 3, 5, 8, 9, 7, 9, 3];
    let scale = ["C4", "D4", "E4", "G4", "A4", "C5", "D5", "E5", "G5", "A5"];
    let notes: Vec<String> = data.iter().map(|&d| format!("{}:0.5", scale[d])).collect();

    let score = Score {
        name: "digits".to_owned(),
        tracks: vec![Track {
            instrument: Instrument {
                wave: Wave::Triangle,
                release: 0.2,
                ..Instrument::default()
            },
            notes: notes.join(" "),
            ..Track::default()
        }],
        ..Score::default()
    };

    let audio = synth::render(&score)?;
    let (path, file) = wav::create_unique(Path::new("exports"), &score.name)?;
    wav::write(file, &audio)?;
    println!("Wrote {}", path.display());
    Ok(())
}
