# NEXT

<!-- Rendered from task.json. Change it with `dotfiles ai task`, not by editing this file. -->

Status: done · started 2026-12-29 00:23 · updated 2026-12-29 09:59

## Goal

NEXT:
I want you to add an option to these of where you can output a set of loops/loop generation/ if I have a audio/music/amebince/etc for a product and I want it to wstich and be random then I have to ensure that no matter where the loop is placed it will always sound jsut right as if it's continouse, kinda hard to epxlain. I want you to add capabilties like that

## Steps

1. [x] Render deterministic variations with a shared seamless join and exact cycle length · has: `src/loops.rs:fn render_set`
2. [x] Export numbered loop sets from the CLI and studio for every score type · has: `src/gui/mod.rs:Export loop set`
3. [x] Verify every ordered join, WAV timing and studio export · files: tests/loops.rs · run: `cargo test --test loops`

## Handoff

- Done: 3 of 3 steps.

## Log

- 2026-12-29 09:57 step 1 done (checks pass); step 2 done (checks pass)
- 2026-12-29 09:59 step 3 done (checks pass); all steps done
