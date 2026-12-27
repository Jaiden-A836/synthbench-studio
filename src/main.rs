use std::path::{Path, PathBuf};

use anyhow::{ensure, Context, Result};
use clap::Parser;
use synthbench_studio::export;
use synthbench_studio::gfx::{self, Canvas, Key, KeyRepeat, MouseButton, MouseMode};
use synthbench_studio::patch::{preset, Patch, PRESET_NAMES};
use synthbench_studio::player::Player;
use synthbench_studio::studio::{Action, Studio, HEIGHT, WIDTH};
use synthbench_studio::synth::RATE;

/// Sound-effect design studio. Opens a window unless --screenshot or --export is given.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// Start from a preset (1-7 or its name)
    #[arg(long, conflicts_with = "patch")]
    preset: Option<String>,
    /// Start from a patch JSON file
    #[arg(long)]
    patch: Option<PathBuf>,
    /// Folder for exports
    #[arg(long, default_value = "exports")]
    export_dir: PathBuf,
    /// Export WAV, Python and patch files without opening a window
    #[arg(long, conflicts_with = "screenshot")]
    export: bool,
    /// Render the interface to a PNG without opening a window
    #[arg(long)]
    screenshot: Option<PathBuf>,
    /// Frames to draw before the screenshot
    #[arg(long, default_value_t = 1, requires = "screenshot")]
    frames: u32,
}

fn parse_preset(text: &str) -> Result<Patch> {
    let index = text
        .parse::<usize>()
        .ok()
        .and_then(|n| n.checked_sub(1))
        .or_else(|| {
            PRESET_NAMES
                .iter()
                .position(|n| n.eq_ignore_ascii_case(text))
        })
        .filter(|&i| i < PRESET_NAMES.len());
    index.map(preset).with_context(|| {
        format!(
            "unknown preset {text:?}; use 1-7 or one of {}",
            PRESET_NAMES.join(", ")
        )
    })
}

fn state_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(Path::new(&home).join(".local/share/synthbench-studio/last_patch.json"))
}

fn main() -> Result<()> {
    let args = Args::parse();
    let chosen = match (&args.preset, &args.patch) {
        (Some(name), _) => Some(parse_preset(name)?),
        (None, Some(path)) => Some(Patch::load(path)?),
        (None, None) => None,
    };
    let headless = args.export || args.screenshot.is_some();
    // Only the interactive studio restores and remembers the last patch.
    let state = if headless { None } else { state_path() };
    let restored = match (&chosen, &state) {
        (None, Some(path)) if path.exists() => Patch::load(path)
            .map_err(|e| eprintln!("warning: ignoring saved patch: {e:#}"))
            .ok(),
        _ => None,
    };
    let patch = chosen.or(restored).unwrap_or_else(|| preset(2));

    if args.export {
        let out = export::export(&patch, &args.export_dir)?;
        for path in [out.wav, out.python, out.patch] {
            println!("Wrote {}", path.display());
        }
        return Ok(());
    }

    let mut studio = Studio::new(patch, args.export_dir);
    let mut canvas = Canvas::new(WIDTH, HEIGHT);
    if let Some(path) = args.screenshot {
        ensure!(args.frames >= 1, "frames must be at least 1");
        studio.draw(&mut canvas);
        let text = path
            .to_str()
            .context("screenshot path is not valid UTF-8")?;
        canvas
            .save_png(text)
            .with_context(|| format!("cannot write {text}"))?;
        println!("Wrote {text}");
        return Ok(());
    }

    run_window(&mut studio, &mut canvas)?;
    if let Some(path) = state {
        studio.patch.save(&path)?;
    }
    Ok(())
}

/// Maps a window position to canvas pixels, allowing for letterboxing.
fn to_canvas((x, y): (f32, f32), (w, h): (usize, usize)) -> (i32, i32) {
    let scale = (w as f32 / WIDTH as f32).min(h as f32 / HEIGHT as f32);
    let offset_x = (w as f32 - WIDTH as f32 * scale) / 2.0;
    let offset_y = (h as f32 - HEIGHT as f32 * scale) / 2.0;
    (
        ((x - offset_x) / scale) as i32,
        ((y - offset_y) / scale) as i32,
    )
}

fn run_window(studio: &mut Studio, canvas: &mut Canvas) -> Result<()> {
    const PRESET_KEYS: [Key; 7] = [
        Key::Key1,
        Key::Key2,
        Key::Key3,
        Key::Key4,
        Key::Key5,
        Key::Key6,
        Key::Key7,
    ];
    // The device is opened on the first sound the user asks for.
    let mut player: Option<Player> = None;
    let mut was_down = false;
    gfx::run("SynthBench Studio", canvas, |win, canvas, _| {
        if win.is_key_down(Key::Escape) {
            return false;
        }
        let pressed = |key| win.is_key_pressed(key, KeyRepeat::No);
        let mut audition = false;
        for (key, action) in [
            (Key::Space, Action::Play),
            (Key::W, Action::NextWave),
            (Key::R, Action::Mutate),
            (Key::S, Action::Export),
        ] {
            if pressed(key) {
                audition |= studio.apply(action);
            }
        }
        for (i, key) in PRESET_KEYS.into_iter().enumerate() {
            if pressed(key) {
                audition |= studio.apply(Action::Preset(i));
            }
        }
        let down = win.get_mouse_down(MouseButton::Left);
        if let Some(pos) = win.get_unscaled_mouse_pos(MouseMode::Pass) {
            let (x, y) = to_canvas(pos, win.get_size());
            if down && !was_down {
                audition |= studio.press(x, y);
            } else if down {
                studio.drag(x);
            }
        }
        if !down && was_down {
            audition |= studio.release();
        }
        was_down = down;

        if audition {
            if player.is_none() {
                match Player::open() {
                    Ok(p) => player = Some(p),
                    Err(e) => studio.status = format!("AUDIO UNAVAILABLE: {e:#}"),
                }
            }
            if let Some(player) = &player {
                player.play(studio.samples(), RATE);
            }
        }
        studio.draw(canvas);
        true
    })?;
    Ok(())
}
