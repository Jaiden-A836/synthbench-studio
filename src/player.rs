//! Non-blocking audition of mono sounds on the default output device.

use std::sync::{Arc, Mutex, PoisonError};

use anyhow::{bail, Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SizedSample};

#[derive(Default)]
struct Voice {
    samples: Vec<f32>,
    position: usize,
}

pub struct Player {
    voice: Arc<Mutex<Voice>>,
    rate: u32,
    _stream: cpal::Stream,
}

impl Player {
    pub fn open() -> Result<Self> {
        let device = cpal::default_host()
            .default_output_device()
            .context("no audio output device")?;
        let supported = device
            .default_output_config()
            .context("cannot query the audio device")?;
        let config = supported.config();
        let voice = Arc::new(Mutex::new(Voice::default()));
        let stream = match supported.sample_format() {
            cpal::SampleFormat::F32 => stream::<f32>(&device, &config, voice.clone()),
            cpal::SampleFormat::I16 => stream::<i16>(&device, &config, voice.clone()),
            cpal::SampleFormat::U16 => stream::<u16>(&device, &config, voice.clone()),
            other => bail!("unsupported device sample format {other}"),
        }?;
        stream.play()?;
        Ok(Self {
            voice,
            rate: config.sample_rate,
            _stream: stream,
        })
    }

    /// Replaces whatever is sounding with `samples`, recorded at `rate`.
    pub fn play(&self, samples: &[f32], rate: u32) {
        let mut voice = self.voice.lock().unwrap_or_else(PoisonError::into_inner);
        voice.samples = resample(samples, rate, self.rate);
        voice.position = 0;
    }
}

fn stream<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    voice: Arc<Mutex<Voice>>,
) -> Result<cpal::Stream> {
    let channels = usize::from(config.channels);
    Ok(device.build_output_stream(
        config,
        move |out: &mut [T], _: &cpal::OutputCallbackInfo| {
            let mut voice = voice.lock().unwrap_or_else(PoisonError::into_inner);
            for frame in out.chunks_mut(channels) {
                let s = voice.samples.get(voice.position).copied().unwrap_or(0.0);
                voice.position = voice.position.saturating_add(1);
                frame.fill(T::from_sample(s));
            }
        },
        |err| eprintln!("audio stream error: {err}"),
        None,
    )?)
}

fn resample(samples: &[f32], from: u32, to: u32) -> Vec<f32> {
    if from == to || samples.is_empty() {
        return samples.to_vec();
    }
    let step = f64::from(from) / f64::from(to);
    (0..(samples.len() as f64 / step) as usize)
        .map(|i| {
            let pos = i as f64 * step;
            let at = (pos as usize).min(samples.len() - 1);
            let next = samples[(at + 1).min(samples.len() - 1)];
            samples[at] + (next - samples[at]) * (pos - at as f64) as f32
        })
        .collect()
}
