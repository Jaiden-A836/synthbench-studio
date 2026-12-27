# SynthBench Studio

Design sound effects and UI tones: seven presets, thirteen sliders, oscilloscope and 64-band spectrum. Exports a 16-bit WAV, a standalone numpy synth function and a reloadable patch file.

```sh
cargo run                                      # open the studio
cargo run -- --preset coin_pickup --export     # export without a window
cargo run -- --screenshot studio.png           # render the interface to PNG
```

| Control | Action |
| --- | --- |
| Space | play |
| 1-7 | load preset |
| W | cycle waveform |
| R | mutate |
| S | export to `--export-dir` (default `./exports`) |
| mouse drag | sliders |
| Esc | quit |

Sound plays only in the window, in response to these controls. Exports never overwrite earlier ones. The last patch is restored on the next launch (`~/.local/share/synthbench-studio/`). Flags `--preset` and `--patch` choose the starting patch.
