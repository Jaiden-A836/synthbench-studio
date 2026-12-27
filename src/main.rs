use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{ensure, Context, Result};
use clap::{Args, Parser, Subcommand};
use synthbench_studio::music::{self, Key, Style};
use synthbench_studio::player::Player;
use synthbench_studio::request::{from_description, random_seed, Request};
use synthbench_studio::score::MAX_SECONDS;
use synthbench_studio::{ambience, gui, instruments, sfx, synth, wav, Mood, Score};

/// Generate sound effects, music and ambience from code. Without a command,
/// opens the studio window.
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
    #[command(flatten)]
    output: Output,
}

#[derive(Args)]
struct Output {
    /// Output file (default: a new file in --dir)
    #[arg(short, long, global = true)]
    out: Option<PathBuf>,
    /// Folder for generated files
    #[arg(long, global = true, default_value = "exports")]
    dir: PathBuf,
    /// Allow --out and --save-score to replace existing files
    #[arg(long, global = true)]
    force: bool,
    /// Also save the score as JSON, to edit and render again
    #[arg(long, global = true)]
    save_score: Option<PathBuf>,
    /// Play the result
    #[arg(long, global = true)]
    play: bool,
}

#[derive(Args)]
struct Common {
    /// Any text; the same seed gives the same sound (default: a new one)
    #[arg(short, long)]
    seed: Option<String>,
    #[arg(short, long, default_value = "neutral")]
    mood: Mood,
}

#[derive(Subcommand)]
enum Command {
    /// Open the studio window
    Gui,
    /// Sound effect
    Sfx {
        kind: sfx::Kind,
        #[command(flatten)]
        common: Common,
        /// Number of variations to write
        #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..=100), conflicts_with_all = ["out", "save_score"])]
        count: u32,
    },
    /// Piece of music
    Music {
        style: Style,
        #[command(flatten)]
        common: Common,
        /// Length in bars of four beats
        #[arg(long, default_value_t = 16, value_parser = clap::value_parser!(u32).range(1..=128))]
        bars: u32,
        /// Key such as C, F# or Am
        #[arg(long)]
        key: Option<Key>,
        #[arg(long)]
        bpm: Option<f64>,
        /// Melody instrument (see `instruments`)
        #[arg(long, value_parser = instrument)]
        lead: Option<String>,
        /// Chord instrument
        #[arg(long, value_parser = instrument)]
        chords: Option<String>,
        /// Bass instrument
        #[arg(long, value_parser = instrument)]
        bass: Option<String>,
        #[arg(long)]
        no_drums: bool,
    },
    /// Background soundscape
    Ambience {
        kind: ambience::Kind,
        #[command(flatten)]
        common: Common,
        #[arg(long, default_value_t = 20.0)]
        seconds: f64,
        /// Make the end flow into the start
        #[arg(long = "loop")]
        looped: bool,
    },
    /// Generate from a description, such as "sad rainy piano"
    Describe {
        text: Vec<String>,
        #[arg(short, long)]
        seed: Option<String>,
    },
    /// Render a score written as JSON
    Render {
        /// Score file, or - to read standard input
        score: PathBuf,
    },
    /// List the instrument names
    Instruments,
}

fn instrument(name: &str) -> Result<String, String> {
    if instruments::find(name).is_some() {
        Ok(name.to_owned())
    } else {
        Err("unknown instrument; run `synthbench-studio instruments`".to_owned())
    }
}

fn read_score(path: &Path) -> Result<Score> {
    let text = if path == Path::new("-") {
        let mut text = String::new();
        std::io::stdin()
            .read_to_string(&mut text)
            .context("cannot read standard input")?;
        text
    } else {
        std::fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?
    };
    Score::from_json(&text)
}

fn open_output(path: &Path, force: bool) -> Result<std::fs::File> {
    let mut options = OpenOptions::new();
    options.write(true);
    if force {
        options.create(true).truncate(true);
    } else {
        options.create_new(true);
    }
    options.open(path).with_context(|| {
        format!(
            "cannot write {} (use --force to replace a file)",
            path.display()
        )
    })
}

fn produce(score: &Score, output: &Output) -> Result<()> {
    let audio = synth::render(score)?;
    if let Some(path) = &output.save_score {
        open_output(path, output.force)?
            .write_all(score.to_json()?.as_bytes())
            .with_context(|| format!("cannot write {}", path.display()))?;
        println!("Wrote {}", path.display());
    }
    let (path, file) = match &output.out {
        Some(path) => (path.clone(), open_output(path, output.force)?),
        None => {
            // A score's name is free text, so keep only safe characters.
            let stem: String = score
                .name
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
                .take(48)
                .collect();
            let stem = if stem.is_empty() { "untitled" } else { &stem };
            wav::create_unique(&output.dir, stem)?
        }
    };
    wav::write(file, &audio).with_context(|| format!("cannot write {}", path.display()))?;
    println!("Wrote {} ({:.2}s)", path.display(), audio.seconds());
    if output.play {
        let player = Player::open()?;
        player.play(Arc::new(audio), 0.0, false);
        player.wait()?;
    }
    Ok(())
}

/// Generates from a request, saying which seed reproduces it.
fn make(request: &Request, seed: Option<String>, output: &Output) -> Result<()> {
    let seed = seed.unwrap_or_else(random_seed);
    println!("Seed {seed}");
    produce(&request.score(&seed), output)
}

fn main() -> Result<()> {
    let Cli { command, output } = Cli::parse();
    match command.unwrap_or(Command::Gui) {
        Command::Gui => gui::run(output.dir),
        Command::Sfx {
            kind,
            common,
            count,
        } => {
            let request = Request::Sfx {
                kind,
                mood: common.mood,
            };
            if count == 1 {
                return make(&request, common.seed, &output);
            }
            let seed = common.seed.unwrap_or_else(random_seed);
            println!("Seed {seed}");
            for i in 1..=count {
                let mut score = request.score(&format!("{seed}-{i}"));
                score.name = format!("{}-{i}", kind.name());
                produce(&score, &output)?;
            }
            Ok(())
        }
        Command::Music {
            style,
            common,
            bars,
            key,
            bpm,
            lead,
            chords,
            bass,
            no_drums,
        } => {
            let request = Request::Music(music::Options {
                style,
                mood: common.mood,
                bars,
                key,
                bpm,
                lead,
                chords,
                bass,
                drums: !no_drums,
            });
            make(&request, common.seed, &output)
        }
        Command::Ambience {
            kind,
            common,
            seconds,
            looped,
        } => {
            ensure!(
                (1.0..=MAX_SECONDS - 20.0).contains(&seconds),
                "--seconds must be between 1 and {}",
                MAX_SECONDS - 20.0
            );
            let request = Request::Ambience {
                kind,
                mood: common.mood,
                seconds,
                looped,
            };
            make(&request, common.seed, &output)
        }
        Command::Describe { text, seed } => {
            let (request, heard) = from_description(&text.join(" "));
            println!("Understood: {heard}");
            make(&request, seed, &output)
        }
        Command::Render { score } => produce(&read_score(&score)?, &output),
        Command::Instruments => {
            for name in instruments::all_names() {
                println!("{name}");
            }
            Ok(())
        }
    }
}
