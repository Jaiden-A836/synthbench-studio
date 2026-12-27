//! Master effects: echo, reverb, DC removal and peak normalization.

use crate::score::{Echo, Reverb, Score};
use crate::synth::{Audio, RATE};

/// Extra time the effects need to ring out.
pub fn tail_seconds(score: &Score) -> f64 {
    let echo = score.echo.as_ref().map_or(0.0, |e| {
        let repeats = if e.feedback > 0.0 {
            (0.02f64.ln() / e.feedback.ln()).ceil().max(1.0)
        } else {
            1.0
        };
        (repeats * e.beats * 60.0 / score.bpm).min(8.0)
    });
    let reverb = score.reverb.as_ref().map_or(0.0, |r| 0.6 + 2.4 * r.room);
    echo + reverb
}

/// Echoes that alternate between the two channels.
fn echo(e: &Echo, bpm: f64, audio: &mut Audio) {
    let delay = ((e.beats * 60.0 / bpm) * f64::from(RATE)) as usize;
    let mut lines = [vec![0.0f32; delay.max(1)], vec![0.0f32; delay.max(1)]];
    let (feedback, mix) = (e.feedback as f32, e.mix as f32);
    for i in 0..audio.left.len() {
        let at = i % lines[0].len();
        let (l, r) = (lines[0][at], lines[1][at]);
        lines[0][at] = 0.5 * (audio.left[i] + audio.right[i]) + r * feedback;
        lines[1][at] = l * feedback;
        audio.left[i] += l * mix;
        audio.right[i] += r * mix;
    }
}

/// Freeverb-style room: parallel damped combs into series all-passes.
fn reverb_channel(input: &[f32], room: f32, spread: usize) -> Vec<f32> {
    let feedback = 0.70 + 0.25 * room;
    let mut wet = vec![0.0f32; input.len()];
    for length in [1116, 1188, 1277, 1356, 1422, 1491] {
        let mut line = vec![0.0f32; length + spread];
        let mut damped = 0.0f32;
        for (i, (&x, out)) in input.iter().zip(&mut wet).enumerate() {
            let at = i % line.len();
            let y = line[at];
            damped = y * 0.7 + damped * 0.3;
            line[at] = x + damped * feedback;
            *out += y * 0.12;
        }
    }
    for length in [556, 441, 341] {
        let mut line = vec![0.0f32; length + spread];
        for (i, out) in wet.iter_mut().enumerate() {
            let at = i % line.len();
            let buffered = line[at];
            line[at] = *out + buffered * 0.5;
            *out = buffered - *out;
        }
    }
    wet
}

fn reverb(r: &Reverb, audio: &mut Audio) {
    let mix = r.mix as f32;
    for (channel, spread) in [(&mut audio.left, 0), (&mut audio.right, 23)] {
        let wet = reverb_channel(channel, r.room as f32, spread);
        for (s, w) in channel.iter_mut().zip(wet) {
            *s += (w - *s) * mix;
        }
    }
}

fn block_dc(channel: &mut [f32]) {
    let (mut last_in, mut last_out) = (0.0f32, 0.0f32);
    for s in channel {
        let out = *s - last_in + 0.9995 * last_out;
        last_in = *s;
        last_out = out;
        *s = out;
    }
}

pub fn master(score: &Score, audio: &mut Audio) {
    if let Some(e) = &score.echo {
        echo(e, score.bpm, audio);
    }
    if let Some(r) = &score.reverb {
        reverb(r, audio);
    }
    block_dc(&mut audio.left);
    block_dc(&mut audio.right);
    let top = audio
        .left
        .iter()
        .chain(&audio.right)
        .fold(0.0f32, |m, s| m.max(s.abs()));
    let gain = if top > 1e-6 {
        score.peak as f32 / top
    } else {
        0.0
    };
    let fade = (RATE / 200) as usize;
    for channel in [&mut audio.left, &mut audio.right] {
        let n = channel.len();
        for (i, s) in channel.iter_mut().enumerate() {
            *s *= gain * ((n - 1 - i) as f32 / fade as f32).min(1.0);
        }
    }
}
