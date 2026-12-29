//! Equal-length WAV variations for gapless playback in any order.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{ensure, Context, Result};

use crate::request::Request;
use crate::score::Note;
use crate::{seed_from, synth, wav, Audio, Score, RATE};

pub(crate) struct Cycle {
    frames: usize,
    overlap: usize,
    effect: bool,
    variation: u64,
}

impl Cycle {
    fn new(score: &Score, source: Option<&Request>) -> Result<Self> {
        let notes = score.parse()?;
        let effect = matches!(source, Some(Request::Sfx { .. }));
        let seconds = match source {
            Some(Request::Ambience { seconds, .. }) => *seconds,
            _ => {
                let mut length = 0.0_f64;
                for (track, line) in score.tracks.iter().zip(notes) {
                    let beats: f64 = line.iter().map(|n| n.beats).sum();
                    let end = (track.start + beats * f64::from(track.repeat)) * 60.0 / score.bpm;
                    // One-shot gates can be much shorter than the actual strike.
                    let tail = if effect { track.instrument.tail() } else { 0.0 };
                    length = length.max(end + tail);
                }
                length - score.loop_fade
            }
        };
        let frames = (seconds * f64::from(RATE)).round() as usize;
        ensure!(
            frames >= 5,
            "loop needs a longer score or shorter loop fade"
        );
        Ok(Self {
            frames,
            overlap: ((score.loop_fade * f64::from(RATE)).round() as usize).min(frames / 2),
            effect,
            variation: 0,
        })
    }

    // Keep the same harmony and beat grid. Change the balance of the parts,
    // accents and passing notes. Pitch variation is reserved for one-shots.
    pub(crate) fn vary(&self, tracks: &mut [Vec<Note>]) {
        if self.variation == 0 {
            return;
        }
        let mut rng = fastrand::Rng::with_seed(self.variation);
        let tuning = if self.effect {
            0.92 + rng.f64() * 0.16
        } else {
            1.0
        };
        for line in tracks {
            let gain = 0.58 + 0.62 * rng.f64();
            for note in line {
                let accent = if note.beats < 1.0 && rng.f64() < 0.22 {
                    0.15
                } else {
                    0.77 + 0.39 * rng.f64()
                };
                note.velocity = (note.velocity * gain * accent).min(1.0);
                for hz in &mut note.pitches {
                    *hz *= tuning;
                }
            }
        }
    }

    // A held tone or a single wind layer has no second note to accent.
    // Give each layer its own slow swells, tied to the length of the take.
    pub(crate) fn shape(&self, bus: &mut Audio, part: usize) {
        if self.variation == 0 || self.effect {
            return;
        }
        let mut rng = fastrand::Rng::with_seed(self.variation ^ part as u64);
        let mut gain = 1.0;
        let span = (self.frames / 4).clamp(1, RATE as usize * 2);
        for (left, right) in bus.left.chunks_mut(span).zip(bus.right.chunks_mut(span)) {
            let next = 0.68 + rng.f32() * 0.46;
            for (l, r) in left.iter_mut().zip(right) {
                gain += (next - gain) * (6.0 / span as f32).min(1.0);
                *l *= gain;
                *r *= gain;
            }
        }
    }

    // Give the compressor a preceding release and the limiter the next attack.
    fn preroll(&self) -> usize {
        self.frames.min(RATE as usize / 2)
    }

    pub(crate) fn trim(&self, audio: &mut Audio) {
        for channel in [&mut audio.left, &mut audio.right] {
            channel.copy_within(self.preroll()..self.preroll() + self.frames, 0);
            channel.truncate(self.frames);
        }
    }

    // Wrap releases, delays and room tails onto the next downbeat before
    // mastering. A scene's extra overlap pays for its entrance envelope.
    pub(crate) fn wrap(&self, audio: &mut Audio) {
        for channel in [&mut audio.left, &mut audio.right] {
            channel.resize(channel.len().max(self.frames), 0.0);
            let (body, tail) = channel.split_at_mut(self.frames);
            // The dry attack begins over a running tail, even for an
            // oscillator whose first sample has a nonzero phase.
            let attack = body.len().min(RATE as usize / 2000);
            for (i, sample) in body[..attack].iter_mut().enumerate() {
                *sample *= i as f32 / attack as f32;
            }
            let taper = tail.len().min(RATE as usize / 100);
            for (i, &sample) in tail.iter().enumerate() {
                let at = i % self.frames;
                let gain = (tail.len() - i).min(taper) as f32 / taper as f32;
                if i < self.overlap {
                    let phase = i as f32 / self.overlap as f32 * std::f32::consts::FRAC_PI_2;
                    body[i] = body[i] * phase.sin() + sample * gain * phase.cos();
                } else {
                    body[at] += sample * gain;
                }
            }
            channel.truncate(self.frames);
            let before = self.preroll();
            channel.extend_from_within(self.frames - before..);
            channel.rotate_right(before);
            channel.extend_from_within(before..before + self.frames.min(RATE as usize / 100));
        }
    }

    // Both sides of the cut follow one continuous performance. A raised
    // cosine returns to the variation away from the cut, with zero end slope.
    fn match_edges(&self, audio: &mut Audio, reference: &Audio) {
        let seconds = if self.effect { 0.020 } else { 0.30 };
        let width = (self.frames / 5).min((seconds * f64::from(RATE)) as usize);
        for (samples, original) in [
            (&mut audio.left, &reference.left),
            (&mut audio.right, &reference.right),
        ] {
            for i in 0..width {
                let x = (i as f32 / width as f32 - 0.1).max(0.0) / 0.9;
                let blend = 0.5 - 0.5 * (x * std::f32::consts::PI).cos();
                for j in [i, self.frames - 1 - i] {
                    samples[j] = original[j] + blend * (samples[j] - original[j]);
                }
            }
        }
    }
}

/// Writes a fresh directory of interchangeable loops from a take or edited score.
/// With a request and seed, arrange the original generation for cyclic playback
/// at the selected quality. Pass None to use the written score directly.
pub fn export(
    dir: &Path,
    score: &Score,
    count: u32,
    source: Option<(&Request, &str)>,
) -> Result<PathBuf> {
    ensure!((2..=32).contains(&count), "a loop set needs 2 to 32 clips");
    let mut score = match source {
        Some((request, seed)) => Score {
            quality: score.quality,
            ..request.arrange(seed, true)
        },
        None => score.clone(),
    };
    let cycle = Cycle::new(&score, source.map(|(request, _)| request))?;
    let reference = synth::render_take(&score, Some(&cycle))?;
    let stem: String = score
        .name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        .take(48)
        .collect();
    let stem = if stem.is_empty() { "untitled" } else { &stem };
    fs::create_dir_all(dir)?;
    let folder = (1..10_000)
        .map(|n| dir.join(format!("{stem}-loops-{n}")))
        .find_map(|path| match fs::create_dir(&path) {
            Ok(()) => Some(Ok(path)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => None,
            Err(e) => Some(Err(e)),
        })
        .context("too many loop sets")??;
    render_set(&folder, &mut score, cycle, reference, count)
        .with_context(|| format!("incomplete loop set in {}", folder.display()))?;
    Ok(folder)
}

fn render_set(
    folder: &Path,
    score: &mut Score,
    mut cycle: Cycle,
    reference: Audio,
    count: u32,
) -> Result<()> {
    let write = |index, audio: &Audio| {
        let (_, file) = wav::create_unique(folder, &format!("loop-{index:02}"))?;
        wav::write(file, audio)
    };
    write(1, &reference)?;
    let seed = seed_from(&score.name) ^ u64::from(score.noise_seed.unwrap_or_default());
    for index in 2..=count {
        cycle.variation = seed_from(&format!("{seed}-{index}"));
        score.noise_seed = Some(cycle.variation as u32);
        let mut audio = synth::render_take(score, Some(&cycle))?;
        cycle.match_edges(&mut audio, &reference);
        write(index, &audio)?;
    }
    Ok(())
}
