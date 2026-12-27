# SynthBench Studio

Procedural audio from code. Inputs go in (a seed, a style, a JSON score or Rust values), and sound effects, music or ambience come out as 16-bit stereo WAV. No samples or assets: every sound is synthesized, and the same input always renders the same audio.

```sh
cargo install --path .

synthbench-studio sfx laser                          # exports/laser.wav
synthbench-studio sfx coin --seed goblin --count 5   # five variations
synthbench-studio music lofi --seed 42 --bars 16 --key Am
synthbench-studio ambience rain --seconds 60
synthbench-studio render examples/theme.json --play
my-program | synthbench-studio render -              # score from any language
```

| Command | Kinds |
| --- | --- |
| `sfx` | confirm, error, click, coin, powerup, jump, laser, hit, explosion, whoosh, engine |
| `music` | chiptune, lofi, synthwave, ambient |
| `ambience` | rain, wind, ocean, fire, drone |

A seed is any text. For `sfx`, seed `0` is the reference sound.

| Option | Effect |
| --- | --- |
| `-o FILE` | output file; by default a new file in `--dir` (`exports/`) |
| `--save-score FILE` | also write the generated score, to edit and `render` |
| `--force` | allow replacing files named by `-o` or `--save-score` |
| `--play` | play the result |

## Scores

A score is tracks of notes, each with an instrument. Only `notes` is required.

```json
{
  "bpm": 112,
  "tracks": [
    {
      "instrument": { "wave": "saw", "detune": 12, "filter": { "cutoff": 1500 } },
      "notes": "C4+E4+G4:2 r:1 440hz:0.5@0.6",
      "pan": -0.3,
      "repeat": 4
    }
  ],
  "reverb": { "room": 0.4, "mix": 0.15 }
}
```

Notes are `pitch[:beats][@velocity]`: a name (`C4`, `F#3`, `Bb2`), a frequency (`440hz`) or a rest (`r`). `+` makes a chord; `|` is ignored. At 60 bpm, beats are seconds.

| Level | Fields |
| --- | --- |
| score | `name`, `bpm`, `peak`, `tracks`, `echo` {`beats`, `feedback`, `mix`}, `reverb` {`room`, `mix`} |
| track | `instrument`, `notes`, `gain`, `pan`, `start`, `repeat` |
| instrument | `wave` (sine, square, saw, triangle, noise), `duty`, `attack`, `decay`, `sustain`, `release`, `slide`, `vibrato_rate`, `vibrato_depth`, `fm_ratio`, `fm_depth`, `tremolo_rate`, `tremolo_depth`, `noise`, `detune`, `drive`, `crush`, `filter` |
| filter | `kind` (low, high, band), `cutoff`, `q`, `sweep`, `lfo_rate`, `lfo_depth` |

A score renders up to 600 seconds. Units and ranges are in [`src/score.rs`](src/score.rs).

## Library

```rust
use synthbench_studio::{sfx, synth};

let audio = synth::render(&sfx::generate(sfx::Kind::Jump, "7"))?;
// audio.left and audio.right: f32 samples at 44.1 kHz
```

[`examples/melody.rs`](examples/melody.rs) turns a list of numbers into a tune: `cargo run --example melody`.

On Linux, building needs the ALSA headers (`libasound2-dev`).
