//! Writes a patch as a WAV file, a standalone numpy synth function and a patch file.

use std::fs::OpenOptions;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

use crate::patch::{Param, Patch};
use crate::synth::{self, RATE};

#[derive(Debug)]
pub struct Exported {
    pub wav: PathBuf,
    pub python: PathBuf,
    pub patch: PathBuf,
}

const PYTHON_BODY: &str = r#"    n = max(64, int(sample_rate * p["duration"]))
    t = np.arange(n) / sample_rate
    rng = np.random.default_rng(42)

    attack = int(p["attack"] * sample_rate)
    decay = int(p["decay"] * sample_rate)
    release = min(n, int(p["release"] * sample_rate))
    release_at = n - release

    def held(i):
        a = i / max(attack, 1)
        d = 1.0 - (1.0 - p["sustain"]) * (i - attack) / max(decay, 1)
        return np.where(i < attack, a, np.where(i < attack + decay, d, p["sustain"]))

    i = np.arange(n)
    env = held(i).astype(float)
    if release:
        left = (n - 1 - i[release_at:]) / (max(release, 2) - 1)
        env[release_at:] = held(np.array(release_at)) * left

    ratio = max(1.0, p["freq_end"]) / max(1.0, p["freq_start"])
    freq = p["freq_start"] * ratio ** (i / (n - 1))
    if p["fm_depth"] > 0.001 and p["fm_freq"] > 0.1:
        freq = freq * (1.0 + p["fm_depth"] * np.sin(2.0 * np.pi * p["fm_freq"] * t))
    phase = np.cumsum(freq / sample_rate)
    frac = phase % 1.0

    wave = p["waveform"]
    if wave == "SINE":
        osc = np.sin(2.0 * np.pi * phase)
    elif wave == "SQUARE":
        osc = np.sign(np.sin(2.0 * np.pi * phase))
    elif wave == "SAWTOOTH":
        osc = 2.0 * frac - 1.0
    elif wave == "TRIANGLE":
        osc = 2.0 * np.abs(2.0 * frac - 1.0) - 1.0
    else:
        osc = rng.uniform(-1.0, 1.0, n)
    if p["noise_mix"] > 0.001 and wave != "NOISE":
        osc = osc * (1.0 - p["noise_mix"]) + rng.uniform(-1.0, 1.0, n) * p["noise_mix"]
    sig = osc * env

    alpha = min(1.0, max(0.02, p["lp_cutoff"] ** 2))
    if alpha < 0.99:
        low = 0.0
        for k in range(n):
            low += alpha * (sig[k] - low)
            sig[k] = low
    if p["drive"] > 1.01:
        sig = np.tanh(sig * p["drive"]) / np.tanh(p["drive"])
    tail = np.minimum(1.0, (n - 1 - i) / 64.0)
    return np.clip(sig * p["volume"] * tail, -1.0, 1.0).astype(np.float32)
"#;

/// Source for a numpy function that synthesizes the patch (noise uses numpy's generator).
pub fn python_source(p: &Patch) -> String {
    let values: String = Param::ALL
        .iter()
        .zip(FIELDS)
        .map(|(param, key)| format!("        \"{key}\": {:?},\n", p.get(*param)))
        .collect();
    format!(
        "\"\"\"{name} sound effect.\"\"\"\nimport numpy as np\n\n\ndef synth_{lower}(sample_rate: int = {RATE}) -> np.ndarray:\n    p = {{\n        \"waveform\": \"{wave}\",\n{values}    }}\n{PYTHON_BODY}",
        name = p.name,
        lower = p.name.to_lowercase(),
        wave = p.waveform.name(),
    )
}

/// Python keys, in the order of [`Param::ALL`].
const FIELDS: [&str; 13] = [
    "duration",
    "freq_start",
    "freq_end",
    "attack",
    "decay",
    "sustain",
    "release",
    "fm_freq",
    "fm_depth",
    "noise_mix",
    "lp_cutoff",
    "drive",
    "volume",
];

pub fn write_wav(path: &Path, samples: &[f32]) -> Result<()> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let context = || format!("cannot write {}", path.display());
    let mut writer = hound::WavWriter::create(path, spec).with_context(context)?;
    for s in samples {
        writer
            .write_sample((s.clamp(-1.0, 1.0) * f32::from(i16::MAX)).round() as i16)
            .with_context(context)?;
    }
    writer.finalize().with_context(context)
}

/// Picks a file stem that does not overwrite an earlier export.
fn free_stem(dir: &Path, base: &str) -> Result<Exported> {
    for i in 1..10_000 {
        let stem = if i == 1 {
            base.to_owned()
        } else {
            format!("{base}_{i}")
        };
        let out = Exported {
            wav: dir.join(format!("{stem}.wav")),
            python: dir.join(format!("{stem}_synth.py")),
            patch: dir.join(format!("{stem}.json")),
        };
        if [&out.wav, &out.python, &out.patch]
            .iter()
            .all(|p| !p.exists())
        {
            // Claim the stem so a concurrent export picks another one.
            OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&out.wav)
                .with_context(|| format!("cannot write {}", out.wav.display()))?;
            return Ok(out);
        }
    }
    bail!("too many exports of {base} in {}", dir.display())
}

pub fn export(patch: &Patch, dir: &Path) -> Result<Exported> {
    patch.validate()?;
    std::fs::create_dir_all(dir).with_context(|| format!("cannot create {}", dir.display()))?;
    let out = free_stem(dir, &patch.name.to_lowercase())?;
    write_wav(&out.wav, &synth::render(patch))?;
    std::fs::write(&out.python, python_source(patch))
        .with_context(|| format!("cannot write {}", out.python.display()))?;
    patch.save(&out.patch)?;
    Ok(out)
}
