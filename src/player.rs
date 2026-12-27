//! Playback on the default output device, with stop, looping and position.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SizedSample};

use crate::synth::{Audio, RATE};

#[derive(Default)]
struct State {
    audio: Arc<Audio>,
    /// Position in source samples.
    position: f64,
    playing: bool,
    looped: bool,
}

pub struct Player {
    state: Arc<Mutex<State>>,
    _stream: cpal::Stream,
}

fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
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
        let state = Arc::new(Mutex::new(State::default()));
        let stream = match supported.sample_format() {
            cpal::SampleFormat::F32 => stream::<f32>(&device, &config, state.clone()),
            cpal::SampleFormat::I16 => stream::<i16>(&device, &config, state.clone()),
            cpal::SampleFormat::U16 => stream::<u16>(&device, &config, state.clone()),
            other => bail!("unsupported device sample format {other}"),
        }?;
        stream.play()?;
        Ok(Self {
            state,
            _stream: stream,
        })
    }

    /// Replaces whatever is sounding, starting `from` seconds in.
    pub fn play(&self, audio: Arc<Audio>, from: f64, looped: bool) {
        let mut state = lock(&self.state);
        state.position = (from * f64::from(RATE)).clamp(0.0, audio.len() as f64);
        state.audio = audio;
        state.looped = looped;
        state.playing = true;
    }

    pub fn stop(&self) {
        lock(&self.state).playing = false;
    }

    pub fn set_looped(&self, looped: bool) {
        lock(&self.state).looped = looped;
    }

    /// Seconds into the sound while it is playing.
    pub fn position(&self) -> Option<f64> {
        let state = lock(&self.state);
        state.playing.then(|| state.position / f64::from(RATE))
    }

    /// Blocks until playback ends.
    pub fn wait(&self) -> Result<()> {
        let mut last = (Instant::now(), self.position());
        while let Some(now) = self.position() {
            if Some(now) != last.1 {
                last = (Instant::now(), Some(now));
            } else if last.0.elapsed() > Duration::from_secs(2) {
                bail!("the audio device stopped responding");
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        // Let the device drain its last buffer.
        std::thread::sleep(Duration::from_millis(150));
        Ok(())
    }
}

fn stream<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    state: Arc<Mutex<State>>,
) -> Result<cpal::Stream> {
    let channels = usize::from(config.channels);
    let step = f64::from(RATE) / f64::from(config.sample_rate);
    Ok(device.build_output_stream(
        config,
        move |out: &mut [T], _: &cpal::OutputCallbackInfo| {
            let mut state = lock(&state);
            for frame in out.chunks_mut(channels) {
                let [l, r] = next_frame(&mut state, step);
                if channels == 1 {
                    frame.fill(T::from_sample(0.5 * (l + r)));
                } else {
                    for (i, slot) in frame.iter_mut().enumerate() {
                        *slot = T::from_sample([l, r].get(i).copied().unwrap_or(0.0));
                    }
                }
            }
        },
        |err| eprintln!("audio stream error: {err}"),
        None,
    )?)
}

/// The next output frame, resampled linearly to the device rate.
fn next_frame(state: &mut State, step: f64) -> [f32; 2] {
    if !state.playing {
        return [0.0; 2];
    }
    let length = state.audio.len();
    let i = state.position as usize;
    if i >= length {
        state.playing = false;
        return [0.0; 2];
    }
    let next = if i + 1 < length {
        i + 1
    } else if state.looped {
        0
    } else {
        i
    };
    let t = (state.position - i as f64) as f32;
    let blend = |c: &[f32]| c[i] + (c[next] - c[i]) * t;
    let frame = [blend(&state.audio.left), blend(&state.audio.right)];
    state.position += step;
    if state.looped && state.position >= length as f64 {
        state.position -= length as f64;
    }
    frame
}
