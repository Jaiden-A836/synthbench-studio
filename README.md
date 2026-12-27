# SynthBench Studio

Procedural audio from code: sound effects, music and ambience. Every sound is synthesized (no samples), and the same seed gives the same audio. Output is 16-bit stereo WAV at 44.1 kHz.

```sh
cargo run --release                 # open the studio window
cargo install --path .              # install the command
```

## Studio window

- Three modes: Sound effects, Music, Ambience.
- Pick a kind or style and a feeling, or type a description such as "sad rainy piano".
- Waveform (click to seek), spectrogram, history, and an editor for the score behind the sound.
- Every Generate uses a new seed unless "keep" is ticked.
- Space plays and stops; G generates.

## Command line

```sh
synthbench-studio sfx explosion --mood epic
synthbench-studio sfx coin --seed goblin --count 5
synthbench-studio music lofi --mood nostalgic --bars 32 --key Am --lead vibraphone
synthbench-studio ambience forest --mood calm --seconds 120 --loop
synthbench-studio describe "tense chase music" --play
synthbench-studio render examples/theme.json
my-program | synthbench-studio render -     # score from any language
```

| | Choices |
| --- | --- |
| `sfx` | confirm, error, click, hover, notify, alarm, coin, powerup, levelup, heal, magic, teleport, jump, land, step, door, laser, blaster, sword, hit, explosion, whoosh, drop, bubble, engine, thunder |
| `music` | cinematic, lofi, synthwave, chiptune, ambient, jazz, pop, classical |
| `ambience` | rain, storm, wind, ocean, stream, fire, forest, night, cave, city, space, drone |
| `--mood` | neutral, happy, energetic, epic, calm, dreamy, romantic, nostalgic, sad, mysterious, tense, dark |
| instruments | `synthbench-studio instruments` |

Without `--seed` a new one is chosen and printed. `-o`, `--dir`, `--save-score`, `--force` and `--play` work with every command; existing files are not overwritten without `--force`.

Descriptions are matched by keyword, not by a language model. Words it does not know are ignored, and it prints what it understood.

## How it works

- **Sound effects** layer transient, body and tail. Each kind has several designs; the seed picks and varies one.
- **Music** builds a song form (intro, sections, outro), a functional chord progression with voice leading per section, motif-based melody, bass, arpeggios and drum patterns with fills, swing and humanized timing. Moods set tempo, mode, brightness, density and space.
- **Ambience** combines filtered noise beds with randomly scattered events.
- **Synthesis:** PolyBLEP oscillators with unison, FM, Karplus-Strong strings, modal and additive resonators, drum synthesis, state-variable filters.
- **Mastering:** chorus, echo, feedback delay network reverb, compression, BS.1770 loudness targeting and a look-ahead limiter.

These are standard published techniques implemented here; no third-party synth code is copied.

## Scores

A score is tracks of notes, each with an instrument. Only `notes` is required.

```json
{
  "bpm": 112,
  "tracks": [
    { "instrument": "piano", "notes": "C4+E4+G4:2 r:1 440hz:0.5@0.6", "pan": -0.3 },
    { "instrument": { "wave": "saw", "unison": 5, "detune": 12, "filter": { "cutoff": 1500 } },
      "notes": "C2:4" }
  ],
  "reverb": { "room": 0.4, "mix": 0.15 }
}
```

Notes are `pitch[:beats][@velocity]`: a name (`C4`, `F#3`, `Bb2`), a frequency (`440hz`) or a rest (`r`). `+` makes a chord; `|` is ignored. At 60 bpm, beats are seconds. All fields, units and ranges are in [`src/score.rs`](src/score.rs).

## Library

```rust
use synthbench_studio::{sfx, synth, Mood};

let audio = synth::render(&sfx::generate(sfx::Kind::Jump, Mood::Happy, "7"))?;
// audio.left and audio.right: f32 samples at 44.1 kHz
```

[`examples/melody.rs`](examples/melody.rs) turns a list of numbers into a tune: `cargo run --example melody`.

## Building

On Linux, install the ALSA headers (`libasound2-dev`). `cargo test` drives the window off screen; set `SNAPSHOT_DIR` to save pictures of it.
