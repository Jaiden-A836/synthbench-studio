//! Bus effects and mastering: chorus, echo, reverb, loudness and limiting.

use std::collections::VecDeque;
use std::f64::consts::{PI, TAU};

use crate::dsp::Svf;
use crate::quality;
use crate::score::{Echo, FilterKind, Reverb, Score, Vowel};
use crate::synth::{Audio, RATE};

const SR: f64 = RATE as f64;

/// Reverb decay time in seconds for a room size.
fn decay_seconds(room: f64) -> f64 {
    0.25 + room * room * 4.5
}

/// Extra time the effects need to ring out.
pub fn tail_seconds(score: &Score) -> f64 {
    let echo = score.echo.as_ref().map_or(0.0, |e| {
        let repeats = if e.feedback > 0.0 {
            (0.03f64.ln() / e.feedback.ln()).ceil().max(1.0)
        } else {
            1.0
        };
        (repeats * e.beats * 60.0 / score.bpm).min(8.0)
    });
    let reverb = score
        .reverb
        .as_ref()
        .filter(|r| r.mix > 0.0)
        .map_or(0.0, |r| decay_seconds(r.room) * 0.8);
    echo + reverb
}

/// A delay line read at a fractional distance behind the write position.
struct Delay {
    line: Vec<f32>,
    at: usize,
}

impl Delay {
    fn new(samples: usize) -> Self {
        Self {
            line: vec![0.0; samples.max(2)],
            at: 0,
        }
    }

    fn read(&self, back: f64) -> f32 {
        let n = self.line.len();
        let back = back.clamp(1.0, (n - 1) as f64);
        let whole = back as usize;
        let fraction = (back - whole as f64) as f32;
        let a = self.line[(self.at + n - whole) % n];
        let b = self.line[(self.at + n - whole - 1) % n];
        a + (b - a) * fraction
    }

    fn write(&mut self, s: f32) {
        self.line[self.at] = s;
        self.at = (self.at + 1) % self.line.len();
    }
}

/// Two slowly swept delays, out of phase between the sides.
pub fn chorus(audio: &mut Audio, amount: f64) {
    let mix = 0.7 * amount as f32;
    for (channel, phase, rate) in [
        (&mut audio.left, 0.0, 0.62),
        (&mut audio.right, PI / 2.0, 0.83),
    ] {
        let mut delay = Delay::new((SR * 0.04) as usize);
        for (n, s) in channel.iter_mut().enumerate() {
            let sweep = (TAU * rate * n as f64 / SR + phase).sin();
            let wet = delay.read(SR * (0.016 + 0.004 * sweep));
            delay.write(*s);
            *s = (*s + wet * mix) / (1.0 + 0.4 * mix);
        }
    }
}

/// Echoes that alternate between the two channels and darken as they repeat.
fn echo(e: &Echo, bpm: f64, audio: &mut Audio) {
    let delay = ((e.beats * 60.0 / bpm) * SR) as usize;
    let mut lines = [vec![0.0f32; delay.max(1)], vec![0.0f32; delay.max(1)]];
    let (feedback, mix) = (e.feedback as f32, e.mix as f32);
    let mut dark = [0.0f32; 2];
    for i in 0..audio.len() {
        let at = i % lines[0].len();
        let (l, r) = (lines[0][at], lines[1][at]);
        dark[0] += 0.45 * (r - dark[0]);
        dark[1] += 0.45 * (l - dark[1]);
        lines[0][at] = 0.5 * (audio.left[i] + audio.right[i]) + dark[0] * feedback;
        lines[1][at] = dark[1] * feedback;
        audio.left[i] += l * mix;
        audio.right[i] += r * mix;
    }
}

fn allpass(delay: &mut Delay, input: f32) -> f32 {
    let held = delay.read((delay.line.len() - 1) as f64);
    let fed = input + 0.6 * held;
    delay.write(fed);
    held - 0.6 * fed
}

/// Eight-line feedback delay network with a Householder mixing matrix,
/// input diffusion, damping and slight modulation.
fn reverb(r: &Reverb, send: &Audio, audio: &mut Audio) {
    const LENGTHS: [f64; 8] = [
        1433.0, 1601.0, 1867.0, 2053.0, 2251.0, 2399.0, 2617.0, 2797.0,
    ];
    let size = 0.45 + 0.85 * r.room;
    let t60 = decay_seconds(r.room);
    let lengths = LENGTHS.map(|l| l * size);
    let gains = lengths.map(|l| 0.001f64.powf(l / (t60 * SR)) as f32);
    let mut lines: Vec<Delay> = lengths
        .iter()
        .map(|&l| Delay::new(l as usize + 32))
        .collect();
    let mut diffusers: [Vec<Delay>; 2] = [
        [142, 107, 379, 277].map(Delay::new).into(),
        [151, 113, 367, 263].map(Delay::new).into(),
    ];
    let mut predelay = [
        Delay::new((SR * 0.05) as usize),
        Delay::new((SR * 0.05) as usize),
    ];
    let wait = SR * (0.004 + 0.022 * r.room);
    let smooth = (0.95 - 0.75 * r.damp) as f32;
    let mut damped = [0.0f32; 8];
    let mix = r.mix as f32 * 1.6;
    for i in 0..audio.len() {
        let mut input = [send.left[i], send.right[i]];
        for ((x, delay), chain) in input.iter_mut().zip(&mut predelay).zip(&mut diffusers) {
            delay.write(*x);
            *x = delay.read(wait);
            for stage in chain {
                *x = allpass(stage, *x);
            }
        }
        let mut out = [0.0f32; 8];
        for (k, line) in lines.iter().enumerate() {
            let wobble = if k < 2 {
                6.0 * (TAU * (0.5 + 0.3 * k as f64) * i as f64 / SR).sin()
            } else {
                0.0
            };
            let y = line.read(lengths[k] + wobble);
            damped[k] += smooth * (y - damped[k]);
            out[k] = damped[k] * gains[k];
        }
        let sum: f32 = out.iter().sum::<f32>() * 0.25;
        for (k, line) in lines.iter_mut().enumerate() {
            line.write(out[k] - sum + input[k % 2] * 0.5);
        }
        audio.left[i] += (out[0] - out[2] + out[4] - out[6]) * mix;
        audio.right[i] += (out[1] - out[3] + out[5] - out[7]) * mix;
    }
}

/// A biquad in transposed direct form II.
pub(crate) struct Biquad {
    b: [f64; 3],
    a: [f64; 2],
    z: [f64; 2],
}

impl Biquad {
    /// Coefficients already divided by the first denominator term.
    pub(crate) fn new(b: [f64; 3], a: [f64; 2]) -> Self {
        Self { b, a, z: [0.0; 2] }
    }

    pub(crate) fn run(&mut self, x: f64) -> f64 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        y
    }

    /// The high shelf of the ITU-R BS.1770 K-weighting curve.
    fn shelf() -> Self {
        let (f0, gain, q) = (
            1_681.974_450_955_533,
            3.999_843_853_973_347,
            0.707_175_236_955_419_6,
        );
        let k = (PI * f0 / SR).tan();
        let vh = 10f64.powf(gain / 20.0);
        let vb = vh.powf(0.499_666_774_154_541_6);
        let a0 = 1.0 + k / q + k * k;
        Self {
            b: [
                (vh + vb * k / q + k * k) / a0,
                2.0 * (k * k - vh) / a0,
                (vh - vb * k / q + k * k) / a0,
            ],
            a: [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0],
            z: [0.0; 2],
        }
    }

    /// The high-pass of the K-weighting curve.
    fn rumble() -> Self {
        let (f0, q) = (38.135_470_876_024_44, 0.500_327_037_323_877_3);
        let k = (PI * f0 / SR).tan();
        let a0 = 1.0 + k / q + k * k;
        Self {
            b: [1.0, -2.0, 1.0],
            a: [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0],
            z: [0.0; 2],
        }
    }
}

/// Gated integrated loudness in LUFS (ITU-R BS.1770); `None` for silence.
pub fn loudness(audio: &Audio) -> Option<f64> {
    let mut energy = vec![0.0f64; audio.len()];
    for channel in [&audio.left, &audio.right] {
        let (mut shelf, mut rumble) = (Biquad::shelf(), Biquad::rumble());
        for (e, &s) in energy.iter_mut().zip(channel) {
            let y = rumble.run(shelf.run(f64::from(s)));
            *e += y * y;
        }
    }
    let block = (SR * 0.4) as usize;
    let hop = block / 4;
    let blocks: Vec<f64> = if energy.len() <= block {
        vec![energy.iter().sum::<f64>() / energy.len().max(1) as f64]
    } else {
        (0..=(energy.len() - block) / hop)
            .map(|i| energy[i * hop..i * hop + block].iter().sum::<f64>() / block as f64)
            .collect()
    };
    let lufs = |power: f64| -0.691 + 10.0 * power.log10();
    let mean_above = |gate: f64| {
        let kept: Vec<f64> = blocks.iter().copied().filter(|&p| lufs(p) > gate).collect();
        (!kept.is_empty()).then(|| kept.iter().sum::<f64>() / kept.len() as f64)
    };
    let ungated = mean_above(-70.0)?;
    mean_above(lufs(ungated) - 10.0).map(lufs)
}

fn peak(audio: &Audio) -> f32 {
    audio
        .left
        .iter()
        .chain(&audio.right)
        .fold(0.0f32, |m, s| m.max(s.abs()))
}

fn scale(audio: &mut Audio, gain: f32) {
    audio
        .left
        .iter_mut()
        .chain(&mut audio.right)
        .for_each(|s| *s *= gain);
}

/// Gentle stereo-linked compression that glues a mix together.
fn compress(audio: &mut Audio) {
    let attack = (-1.0 / (0.012 * SR)).exp() as f32;
    let release = (-1.0 / (0.18 * SR)).exp() as f32;
    let threshold = 0.2f32;
    let mut level = 0.0f32;
    for i in 0..audio.len() {
        let input = audio.left[i].abs().max(audio.right[i].abs());
        let speed = if input > level { attack } else { release };
        level = input + speed * (level - input);
        if level > threshold {
            // Ratio of 2:1 above the threshold.
            let gain = (threshold / level).sqrt();
            audio.left[i] *= gain;
            audio.right[i] *= gain;
        }
    }
}

/// Look-ahead peak limiter: no sample ends up above `ceiling`.
fn limit(audio: &mut Audio, ceiling: f32) {
    let ahead = (SR * 0.004) as usize;
    let release = (1.0 - (-1.0 / (0.08 * SR)).exp()) as f32;
    let needed: Vec<f32> = audio
        .left
        .iter()
        .zip(&audio.right)
        .map(|(l, r)| (ceiling / l.abs().max(r.abs())).min(1.0))
        .collect();
    // The smallest gain needed by this sample or any in the look-ahead window.
    let mut window: VecDeque<usize> = VecDeque::new();
    let mut upcoming = 0;
    let mut gain = 1.0f32;
    let mut recent = VecDeque::from(vec![1.0f32; ahead]);
    let mut sum = ahead as f64;
    for i in 0..audio.len() {
        while upcoming < needed.len() && upcoming <= i + ahead {
            while window
                .back()
                .is_some_and(|&j| needed[j] >= needed[upcoming])
            {
                window.pop_back();
            }
            window.push_back(upcoming);
            upcoming += 1;
        }
        while window.front().is_some_and(|&j| j < i) {
            window.pop_front();
        }
        let target = window.front().map_or(1.0, |&j| needed[j]);
        gain = if target < gain {
            target
        } else {
            gain + (target - gain) * release
        };
        // Averaging turns the gain steps into ramps without overshooting.
        sum -= f64::from(recent.pop_front().unwrap_or(1.0));
        recent.push_back(gain);
        sum += f64::from(gain);
        let smooth = ((sum / ahead as f64) as f32).min(needed[i]);
        audio.left[i] *= smooth;
        audio.right[i] *= smooth;
    }
}

fn block_dc(channel: &mut [f32]) {
    let (mut last_in, mut last_out) = (0.0f32, 0.0f32);
    for s in channel {
        let out = *s - last_in + 0.997 * last_out;
        last_in = *s;
        last_out = out;
        *s = out;
    }
}

/// Folds the end of the sound into its start so it repeats without a seam.
fn make_loop(audio: &mut Audio, seconds: f64) {
    let fade = ((seconds * SR) as usize).min(audio.len() / 3);
    if fade == 0 {
        return;
    }
    let keep = audio.len() - fade;
    for channel in [&mut audio.left, &mut audio.right] {
        for i in 0..fade {
            let t = (i as f64 + 0.5) / fade as f64 * PI / 2.0;
            channel[i] = channel[i] * t.sin() as f32 + channel[keep + i] * t.cos() as f32;
        }
        channel.truncate(keep);
    }
}

/// Adds the shared effects, then sets the final level.
pub fn master(score: &Score, audio: &mut Audio, send: &Audio, cycle: Option<&crate::loops::Cycle>) {
    if let Some(e) = &score.echo {
        echo(e, score.bpm, audio);
    }
    if let Some(r) = score.reverb.as_ref().filter(|r| r.mix > 0.0) {
        if score.quality.studio() {
            let mut wet = Audio::silence(audio.len());
            reverb(r, send, &mut wet);
            quality::add_reverb(audio, wet);
        } else {
            reverb(r, send, audio);
        }
    }
    quality::polish(score.quality, audio);
    block_dc(&mut audio.left);
    block_dc(&mut audio.right);
    if let Some(cycle) = cycle {
        cycle.wrap(audio);
    } else {
        make_loop(audio, score.loop_fade);
    }

    let top = peak(audio);
    if top <= 1e-6 {
        scale(audio, 0.0);
        if let Some(cycle) = cycle {
            cycle.trim(audio);
        }
        return;
    }
    let ceiling = score.peak as f32;
    match score.loudness {
        Some(target) => {
            // A known starting level makes the compressor behave the same everywhere.
            scale(audio, 0.5 / top);
            compress(audio);
            if let Some(now) = loudness(audio) {
                scale(audio, 10f64.powf((target - now) / 20.0) as f32);
            }
            limit(audio, ceiling);
        }
        None => {
            // The produced tiers push into the limiter so effects hit harder.
            let push = quality::punch(score.quality);
            scale(audio, push * ceiling / top);
            if push > 1.0 {
                limit(audio, ceiling);
            }
        }
    }
    if let Some(cycle) = cycle {
        cycle.trim(audio);
    }
    quality::degrade(score.quality, audio);
    if cycle.is_none() && score.loop_fade == 0.0 {
        let fade = (RATE / 100) as usize;
        for channel in [&mut audio.left, &mut audio.right] {
            let n = channel.len();
            for (i, s) in channel.iter_mut().enumerate() {
                *s *= ((n - 1 - i) as f32 / fade as f32).min(1.0);
            }
        }
    }
}

/// Level of the loudest part of a bus, used to keep effects from changing it.
fn rms(audio: &Audio) -> f64 {
    let sum: f64 = audio
        .left
        .iter()
        .chain(&audio.right)
        .map(|&s| f64::from(s) * f64::from(s))
        .sum();
    (sum / (2 * audio.len()).max(1) as f64).sqrt()
}

fn rescale(audio: &mut Audio, target: f64) {
    let now = rms(audio);
    if now > 1e-9 {
        let gain = (target / now) as f32;
        for s in audio.left.iter_mut().chain(&mut audio.right) {
            *s *= gain;
        }
    }
}

/// An overdriven amplifier into a speaker cabinet. It works on the whole track,
/// so the notes of a chord distort against each other as on a real amp.
pub fn amp(bus: &mut Audio, amount: f64) {
    let before = rms(bus);
    let gain = 2.0 + 60.0 * amount * amount;
    let bias: f64 = 0.15;
    for channel in [&mut bus.left, &mut bus.right] {
        let mut tight = Svf::new(110.0, 0.7);
        let mut cabinet = [Svf::new(5200.0, 0.8), Svf::new(4200.0, 0.7)];
        let mut body = Svf::new(2200.0, 1.0);
        for s in channel.iter_mut() {
            let x = tight.run(FilterKind::High, f64::from(*s));
            let mut y = (gain * x + bias).tanh() - bias.tanh();
            y += 0.4 * body.run(FilterKind::Band, y);
            for stage in &mut cabinet {
                y = stage.run(FilterKind::Low, y);
            }
            *s = y as f32;
        }
    }
    rescale(bus, before);
}

/// Three resonances of the mouth for a sung vowel.
pub fn formant(bus: &mut Audio, vowel: Vowel) {
    let peaks = match vowel {
        Vowel::None => return,
        Vowel::A => [(800.0, 1.0), (1150.0, 0.6), (2900.0, 0.25)],
        Vowel::E => [(400.0, 1.0), (1700.0, 0.5), (2600.0, 0.25)],
        Vowel::I => [(300.0, 1.0), (2200.0, 0.4), (3000.0, 0.25)],
        Vowel::O => [(450.0, 1.0), (800.0, 0.6), (2800.0, 0.15)],
        Vowel::U => [(325.0, 1.0), (700.0, 0.45), (2500.0, 0.1)],
    };
    let before = rms(bus);
    for channel in [&mut bus.left, &mut bus.right] {
        let mut bank = peaks.map(|(hz, gain)| (Svf::new(hz, 7.0), gain));
        for s in channel.iter_mut() {
            let x = f64::from(*s);
            let y: f64 = bank
                .iter_mut()
                .map(|(f, gain)| *gain * f.run(FilterKind::Band, x))
                .sum();
            *s = (y + 0.08 * x) as f32;
        }
    }
    rescale(bus, before);
}
