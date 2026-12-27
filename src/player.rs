//! Plays audio on the default output device and waits until it ends.

use std::sync::mpsc;
use std::time::Duration;

use anyhow::{bail, Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SizedSample};

use crate::synth::{Audio, RATE};

pub fn play(audio: &Audio) -> Result<()> {
    let device = cpal::default_host()
        .default_output_device()
        .context("no audio output device")?;
    let supported = device
        .default_output_config()
        .context("cannot query the audio device")?;
    let config = supported.config();
    let frames = resample(audio, config.sample_rate);
    let seconds = audio.seconds();
    let (done, finished) = mpsc::channel();
    let stream = match supported.sample_format() {
        cpal::SampleFormat::F32 => stream::<f32>(&device, &config, frames, done),
        cpal::SampleFormat::I16 => stream::<i16>(&device, &config, frames, done),
        cpal::SampleFormat::U16 => stream::<u16>(&device, &config, frames, done),
        other => bail!("unsupported device sample format {other}"),
    }?;
    stream.play()?;
    finished
        .recv_timeout(Duration::from_secs_f64(seconds + 2.0))
        .context("the audio device stopped responding")?;
    // Let the device drain its last buffer.
    std::thread::sleep(Duration::from_millis(150));
    Ok(())
}

fn stream<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    frames: Vec<[f32; 2]>,
    done: mpsc::Sender<()>,
) -> Result<cpal::Stream> {
    let channels = usize::from(config.channels);
    let mut position = 0;
    Ok(device.build_output_stream(
        config,
        move |out: &mut [T], _: &cpal::OutputCallbackInfo| {
            for frame in out.chunks_mut(channels) {
                let [l, r] = frames.get(position).copied().unwrap_or_default();
                if channels == 1 {
                    frame.fill(T::from_sample(0.5 * (l + r)));
                } else {
                    for (i, slot) in frame.iter_mut().enumerate() {
                        *slot = T::from_sample(match i {
                            0 => l,
                            1 => r,
                            _ => 0.0,
                        });
                    }
                }
                position += 1;
            }
            if position >= frames.len() {
                // The receiver is gone once playback has been reported.
                let _ = done.send(());
            }
        },
        |err| eprintln!("audio stream error: {err}"),
        None,
    )?)
}

/// Linear resampling to the device rate.
fn resample(audio: &Audio, rate: u32) -> Vec<[f32; 2]> {
    let step = f64::from(RATE) / f64::from(rate);
    let at = |channel: &[f32], pos: f64| {
        let i = pos as usize;
        let a = channel.get(i).copied().unwrap_or(0.0);
        let b = channel.get(i + 1).copied().unwrap_or(a);
        a + (b - a) * (pos - i as f64) as f32
    };
    (0..(audio.left.len() as f64 / step) as usize)
        .map(|i| {
            let pos = i as f64 * step;
            [at(&audio.left, pos), at(&audio.right, pos)]
        })
        .collect()
}
