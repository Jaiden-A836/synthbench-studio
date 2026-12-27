//! Waveform and spectrogram drawing.

use std::f32::consts::TAU;

use eframe::egui::{self, Color32, ColorImage};

use crate::synth::{Audio, RATE};

/// Minimum and maximum of each of `columns` slices, per channel.
pub fn peaks(audio: &Audio, columns: usize) -> Vec<[(f32, f32); 2]> {
    let columns = columns.max(1);
    let span = |c: &[f32], from: usize, to: usize| {
        c[from..to]
            .iter()
            .fold((0.0f32, 0.0f32), |(lo, hi), &s| (lo.min(s), hi.max(s)))
    };
    (0..columns)
        .map(|i| {
            let from = i * audio.len() / columns;
            let to = ((i + 1) * audio.len() / columns)
                .max(from + 1)
                .min(audio.len());
            let from = from.min(to);
            [span(&audio.left, from, to), span(&audio.right, from, to)]
        })
        .collect()
}

fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let angle = -TAU / len as f32;
        for start in (0..n).step_by(len) {
            for k in 0..len / 2 {
                let (s, c) = (angle * k as f32).sin_cos();
                let (a, b) = (start + k, start + k + len / 2);
                let tr = re[b] * c - im[b] * s;
                let ti = re[b] * s + im[b] * c;
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
            }
        }
        len <<= 1;
    }
}

/// Black through violet and orange to pale yellow.
fn heat(t: f32) -> Color32 {
    const STOPS: [[f32; 3]; 5] = [
        [14.0, 16.0, 26.0],
        [58.0, 30.0, 110.0],
        [160.0, 45.0, 120.0],
        [240.0, 120.0, 60.0],
        [255.0, 240.0, 180.0],
    ];
    let x = t.clamp(0.0, 1.0) * 4.0;
    let i = (x as usize).min(3);
    let f = x - i as f32;
    let c = |k: usize| (STOPS[i][k] + (STOPS[i + 1][k] - STOPS[i][k]) * f) as u8;
    Color32::from_rgb(c(0), c(1), c(2))
}

/// Time across, pitch up (40 Hz to 16 kHz, logarithmic).
pub fn spectrogram(audio: &Audio) -> ColorImage {
    const SIZE: usize = 2048;
    const WIDTH: usize = 700;
    const HEIGHT: usize = 160;
    let mut pixels = vec![heat(0.0); WIDTH * HEIGHT];
    let (mut re, mut im) = (vec![0.0f32; SIZE], vec![0.0f32; SIZE]);
    for x in 0..WIDTH {
        let center = x * audio.len() / WIDTH;
        for i in 0..SIZE {
            let at = (center + i).checked_sub(SIZE / 2);
            let sample = at.and_then(|at| Some(0.5 * (audio.left.get(at)? + audio.right.get(at)?)));
            let window = 0.5 - 0.5 * (TAU * i as f32 / SIZE as f32).cos();
            re[i] = sample.unwrap_or(0.0) * window;
            im[i] = 0.0;
        }
        fft(&mut re, &mut im);
        for y in 0..HEIGHT {
            let bin = |row: f32| {
                let hz = 40.0 * 400f32.powf(row / HEIGHT as f32);
                ((hz * SIZE as f32 / RATE as f32) as usize).clamp(1, SIZE / 2 - 1)
            };
            let row = (HEIGHT - 1 - y) as f32;
            let (lo, hi) = (bin(row), bin(row + 1.0));
            let loudest = (lo..=hi).map(|k| re[k].hypot(im[k])).fold(0.0f32, f32::max);
            let db = 20.0 * (loudest / (SIZE as f32 / 4.0)).max(1e-6).log10();
            pixels[y * WIDTH + x] = heat((db + 80.0) / 75.0);
        }
    }
    ColorImage::new([WIDTH, HEIGHT], pixels)
}

/// Draws the two channels and the playhead; returns a clicked time in seconds.
pub fn waveform(
    ui: &mut egui::Ui,
    peaks: &[[(f32, f32); 2]],
    seconds: f64,
    position: Option<f64>,
    accent: Color32,
    height: f32,
) -> Option<f64> {
    let size = egui::vec2(ui.available_width(), height);
    let (response, painter) = ui.allocate_painter(size, egui::Sense::click());
    let rect = response.rect;
    painter.rect_filled(rect, 10.0, Color32::from_rgb(14, 16, 26));
    let lane = rect.height() / 2.0;
    let x_at = |fraction: f32| rect.left() + 8.0 + fraction * (rect.width() - 16.0);
    let played = position.map_or(0.0, |p| (p / seconds.max(1e-9)) as f32);
    for channel in 0..2 {
        let mid = rect.top() + lane * (channel as f32 + 0.5);
        painter.hline(
            rect.x_range(),
            mid,
            egui::Stroke::new(1.0, Color32::from_gray(34)),
        );
        for (i, peak) in peaks.iter().enumerate() {
            let fraction = i as f32 / peaks.len() as f32;
            let (lo, hi) = peak[channel];
            let color = if position.is_some() && fraction < played {
                Color32::WHITE
            } else {
                accent
            };
            painter.vline(
                x_at(fraction),
                (mid - hi * lane * 0.46)..=(mid - lo * lane * 0.46 + 1.0),
                egui::Stroke::new(1.4, color),
            );
        }
    }
    if position.is_some() {
        painter.vline(
            x_at(played),
            rect.y_range(),
            egui::Stroke::new(2.0, Color32::WHITE),
        );
    }
    let pointer = response.interact_pointer_pos()?;
    response.clicked().then(|| {
        let fraction = (pointer.x - x_at(0.0)) / (rect.width() - 16.0);
        f64::from(fraction.clamp(0.0, 1.0)) * seconds
    })
}
