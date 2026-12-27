//! 16-bit stereo WAV files.

use std::fs::{File, OpenOptions};
use std::io::{BufWriter, ErrorKind};
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

use crate::synth::{Audio, RATE};

/// Creates `dir/stem.wav`, or `stem_2.wav` and so on, without overwriting.
pub fn create_unique(dir: &Path, stem: &str) -> Result<(PathBuf, File)> {
    std::fs::create_dir_all(dir).with_context(|| format!("cannot create {}", dir.display()))?;
    for i in 1..10_000 {
        let name = if i == 1 {
            format!("{stem}.wav")
        } else {
            format!("{stem}_{i}.wav")
        };
        let path = dir.join(name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => return Ok((path, file)),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e).with_context(|| format!("cannot write {}", path.display())),
        }
    }
    bail!("too many files named {stem} in {}", dir.display())
}

pub fn write(file: File, audio: &Audio) -> Result<()> {
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::new(BufWriter::new(file), spec)?;
    // Triangular dither hides the steps of quiet tails.
    let mut rng = fastrand::Rng::with_seed(16);
    for (&l, &r) in audio.left.iter().zip(&audio.right) {
        for s in [l, r] {
            let dither = if s == 0.0 { 0.0 } else { rng.f32() - rng.f32() };
            let value = (s.clamp(-1.0, 1.0) * f32::from(i16::MAX - 1) + dither).round();
            writer.write_sample(value as i16)?;
        }
    }
    Ok(writer.finalize()?)
}
