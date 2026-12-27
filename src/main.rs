use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use anyhow::{ensure, Context, Result};
use clap::{Args, Parser, Subcommand};
use synthbench_studio::score::MAX_SECONDS;
use synthbench_studio::{ambience, music, player, sfx, synth, wav, Score};

/// Generate sound effects, music and ambience from code. Writes WAV files.
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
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

#[derive(Subcommand)]
enum Command {
    /// Sound effect from a kind and a seed
    Sfx {
        kind: sfx::Kind,
        /// Any text; 0 is the reference sound
        #[arg(short, long, default_value = "0")]
        seed: String,
        /// Number of variations to write
        #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..=100), conflicts_with_all = ["out", "save_score"])]
        count: u32,
    },
    /// Piece of music from a style and a seed
    Music {
        style: music::Style,
        #[arg(short, long, default_value = "0")]
        seed: String,
        /// Length in bars of four beats
        #[arg(long, default_value_t = 8, value_parser = clap::value_parser!(u32).range(1..=128))]
        bars: u32,
        /// Key such as C, F# or Am (default: chosen by the seed)
        #[arg(long)]
        key: Option<music::Key>,
        #[arg(long)]
        bpm: Option<f64>,
    },
    /// Background soundscape
    Ambience {
        kind: ambience::Kind,
        #[arg(short, long, default_value = "0")]
        seed: String,
        #[arg(long, default_value_t = 10.0)]
        seconds: f64,
    },
    /// Render a score written as JSON
    Render {
        /// Score file, or - to read standard input
        score: PathBuf,
    },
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
        player::play(&audio)?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let score = match cli.command {
        Command::Sfx { kind, seed, count } if count > 1 => {
            for i in 1..=count {
                let mut score = sfx::generate(kind, &format!("{seed}-{i}"));
                score.name = format!("{}-{i}", kind.name());
                produce(&score, &cli.output)?;
            }
            return Ok(());
        }
        Command::Sfx { kind, seed, .. } => sfx::generate(kind, &seed),
        Command::Music {
            style,
            seed,
            bars,
            key,
            bpm,
        } => music::compose(style, &seed, bars, key, bpm),
        Command::Ambience {
            kind,
            seed,
            seconds,
        } => {
            ensure!(
                (1.0..=MAX_SECONDS - 10.0).contains(&seconds),
                "--seconds must be between 1 and {}",
                MAX_SECONDS - 10.0
            );
            ambience::generate(kind, &seed, seconds)
        }
        Command::Render { score } => read_score(&score)?,
    };
    produce(&score, &cli.output)
}
