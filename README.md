# SynthBench Studio

Procedural audio from code: sound effects, music and ambience. Every sound is synthesized (no samples), and the same seed gives the same audio. Output is 16-bit stereo WAV at 44.1 kHz.

```sh
cargo run --release                 # open the studio window
cargo install --path .              # install the command
```

## Quality

Pick one in the window, or with `--quality` (`-q`) on any command; scores store it as `"quality"`.

| Tier | Sound |
| --- | --- |
| `epic` (default) | pressure-sensitive wind and bow harmonics, piano string groups, varied pluck positions, acoustic resonances, per-track EQ, compression, saturation and doubling, multiband mastering, early reflections, wide stereo |
| `high` | instrument body resonances and attack detail, per-track and master EQ and compression |
| `medium` | the plain synthesizer |
| `low` | narrow band, nearly mono, coarse |
| `retro` | 8-bit sound chip: square, triangle and noise voices, arpeggiated chords, mono |

## Studio window

- Three modes: Sound effects, Music, Ambience.
- Search or browse by family, press "Surprise me", or type a description such as "sad rainy piano".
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

| Library | Size | Examples |
| --- | --- | --- |
| `music` styles | 137 | cinematic, battle, boss, metal, djent, dnb, trap, lofi, jazz, salsa, japanese, horror |
| `--mood` feelings | 48 | fierce, triumphant, peaceful, melancholy, sneaky, ominous, futuristic |
| instruments | 248 | distortion_guitar, slap_bass, violins, sitar, choir, supersaw |
| `sfx` effects | 213 | ui, game, weapons, combat, magic, sci-fi, creatures, vehicles, foley, cartoon |
| `ambience` scenes | 72 | weather, nature, water, urban, underground, sci-fi, noise |

`synthbench-studio list` prints every name.

```sh
synthbench-studio music battle --blend metal --intensity 0.9 --mood fierce
synthbench-studio music djent --lead wide.octave_up.violins
synthbench-studio ambience rain --with fire --with night
```

- **Intensity** (0 to 1) changes tempo, density and which parts play.
- **Blend** takes the drums, bass and part of the tempo from a second style.
- **Modifiers** reshape any instrument: `distorted.`, `dark.`, `wide.`, `echoing.`, `lofi.` and more, stacked with dots.
- **Layers** add up to any number of scenes with `--with` (three in the window).

Without `--seed` a new one is chosen and printed. `-o`, `--dir`, `--save-score`, `--force` and `--play` work with every command; existing files are not overwritten without `--force`.

Descriptions are matched by keyword, not by a language model. Words it does not know are ignored, and it prints what it understood.

## Interchangeable loops

In the studio, generate or select a take, choose the number of clips next to **Export loop set**, then press the button. The studio writes 2–32 numbered stereo WAVs to a fresh folder in the export directory.

```sh
synthbench-studio music lofi --bars 4 --bpm 100 --seed night --loop-set 6
synthbench-studio ambience rain --with night --seconds 15 --loop-set 4
synthbench-studio sfx coin --seed gold --loop-set 3
synthbench-studio render examples/theme.json --loop-set 4
```

Queue any member of the same set at the exact end of the current file, including a repeat. Use gapless playback with no added fades, silence or overlap. Each file has the same frame count and shares the sound around the cut. Random selection happens in the playback engine.

Generated music keeps its tempo and key, starts in the groove and leads the bass back to the opening chord. Parts and accents change across the set. Ambience keeps the requested duration and varies the textures. Effects keep the strike and release timing with changes in pitch and detail. Edited scores use the written duration less any `loop_fade`. Delays and room tails wrap into the next cycle.

Use `--dir` for the parent folder. Single-file output, score saving, preview playback and the separate SFX batch option (`--count`) are exclusive with `--loop-set`.

## How it works

- **Sound effects** layer transient, body and tail. Each kind has several designs; the seed picks and varies one.
- **Music** chooses a seeded form with weighted section lengths. A piece can start on the hook, trade phrases between instruments, revisit a theme, move through new material, break down to bass and drums or end on a solo. The composer uses a functional chord progression with voice leading per section, motif-based melody, bass lines, guitar riffs, arpeggios and drum grooves with fills, swing and humanized timing. Moods set tempo, mode, brightness, density and space.
- **Ambience** uses the seed to vary background textures, busy spells and lulls. Linked sounds move across the stereo field, such as a wave breaking and washing back or a cup touching down and sliding. Noise presets stay steady.
- **Synthesis:** PolyBLEP oscillators with unison, FM, Karplus-Strong strings, modal and additive resonators, drum synthesis, wavefolding, ring modulation, vocal formants, amplifier distortion, state-variable filters.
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
