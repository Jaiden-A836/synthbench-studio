//! Studio state, layout, drawing and input handling, independent of any window.

use std::path::PathBuf;

use crate::export;
use crate::gfx::{rgb, Canvas};
use crate::patch::{preset, Param, Patch, PRESET_NAMES};
use crate::synth::{self, BANDS, RATE};

pub const WIDTH: usize = 1160;
pub const HEIGHT: usize = 760;

const LEFT_W: i32 = 430;
const SLIDER_TOP: i32 = 144;
const SLIDER_PITCH: i32 = 42;
const HELP: &str = "SPACE: Play | 1-7: Presets | W: Waveform | R: Mutate | S: Export | ESC: Quit";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Play,
    Mutate,
    Export,
    NextWave,
    Preset(usize),
}

#[derive(Debug, Clone, Copy)]
struct Rect {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

impl Rect {
    fn contains(self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

fn buttons() -> Vec<(Rect, Action)> {
    let rect = |x, y, w, h| Rect { x, y, w, h };
    let width = WIDTH as i32;
    let top = [Action::Play, Action::Mutate, Action::Export]
        .into_iter()
        .enumerate()
        .map(|(i, a)| (rect(width - 535 + i as i32 * 176, 8, 168, 32), a));
    let count = PRESET_NAMES.len() as i32;
    let pw = (width - 32 - (count - 1) * 8) / count;
    let presets = (0..count).map(move |i| {
        (
            rect(16 + i * (pw + 8), 58, pw, 28),
            Action::Preset(i as usize),
        )
    });
    top.chain(presets)
        .chain([(rect(16, 98, LEFT_W, 30), Action::NextWave)])
        .collect()
}

fn slider_track(index: usize) -> Rect {
    Rect {
        x: 16,
        y: SLIDER_TOP + index as i32 * SLIDER_PITCH + 16,
        w: LEFT_W,
        h: 14,
    }
}

pub struct Studio {
    pub patch: Patch,
    pub status: String,
    pub export_dir: PathBuf,
    samples: Vec<f32>,
    spectrum: [f32; BANDS],
    dragging: Option<usize>,
    rng: fastrand::Rng,
}

impl Studio {
    pub fn new(patch: Patch, export_dir: PathBuf) -> Self {
        let mut studio = Self {
            patch,
            status: HELP.to_owned(),
            export_dir,
            samples: Vec::new(),
            spectrum: [0.0; BANDS],
            dragging: None,
            rng: fastrand::Rng::new(),
        };
        studio.refresh();
        studio
    }

    pub fn samples(&self) -> &[f32] {
        &self.samples
    }

    fn refresh(&mut self) {
        self.samples = synth::render(&self.patch);
        self.spectrum = synth::spectrum(&self.samples);
    }

    /// Performs an action; returns true when the sound should be auditioned.
    pub fn apply(&mut self, action: Action) -> bool {
        match action {
            Action::Play => return true,
            Action::Mutate => {
                self.patch.mutate(&mut self.rng);
                self.status = format!("GENERATED RANDOM PATCH: {}", self.patch.name);
            }
            Action::NextWave => self.patch.waveform = self.patch.waveform.next(),
            Action::Preset(i) => {
                self.patch = preset(i);
                self.status = format!("LOADED PRESET: {}", self.patch.name);
            }
            Action::Export => {
                self.status = match export::export(&self.patch, &self.export_dir) {
                    Ok(out) => format!("EXPORTED: {} (+ .py, .json)", out.wav.display()),
                    Err(e) => format!("EXPORT FAILED: {e:#}"),
                };
                return false;
            }
        }
        self.refresh();
        true
    }

    pub fn press(&mut self, x: i32, y: i32) -> bool {
        if let Some((_, action)) = buttons().into_iter().find(|(r, _)| r.contains(x, y)) {
            return self.apply(action);
        }
        self.dragging = (0..Param::ALL.len()).find(|&i| {
            let r = slider_track(i);
            Rect {
                y: r.y - 4,
                h: r.h + 8,
                ..r
            }
            .contains(x, y)
        });
        self.drag(x);
        false
    }

    pub fn drag(&mut self, x: i32) {
        let Some(index) = self.dragging else {
            return;
        };
        let (param, track) = (Param::ALL[index], slider_track(index));
        let (lo, hi) = param.range();
        let t = (f64::from(x - track.x) / f64::from(track.w - 1)).clamp(0.0, 1.0);
        let value = lo + t * (hi - lo);
        if value != self.patch.get(param) {
            self.patch.set(param, value);
            self.refresh();
        }
    }

    /// Ends a slider drag; returns true when the edited sound should be auditioned.
    pub fn release(&mut self) -> bool {
        self.dragging.take().is_some()
    }

    pub fn draw(&self, c: &mut Canvas) {
        let width = c.w as i32;
        let height = c.h as i32;
        c.clear(rgb(12, 15, 22));
        c.rect(0, 0, width, 48, rgb(18, 24, 36));
        c.rect(0, 46, width, 2, rgb(85, 235, 185));
        let title = format!("SYNTHBENCH // {}", self.patch.name);
        // Long names drop to the small font so they never run under the buttons.
        let scale = if Canvas::text_width(&title, 2) < width - 560 {
            2
        } else {
            1
        };
        c.text(16, 24 - 4 * scale, &title, scale, rgb(95, 250, 195));

        for (r, action) in buttons() {
            let (label, color, fill) = match action {
                Action::Play => (
                    "[SPACE] PLAY".to_owned(),
                    rgb(75, 225, 255),
                    rgb(26, 34, 48),
                ),
                Action::Mutate => ("[R] MUTATE".to_owned(), rgb(255, 120, 215), rgb(26, 34, 48)),
                Action::Export => ("[S] EXPORT".to_owned(), rgb(105, 255, 150), rgb(26, 34, 48)),
                Action::NextWave => (
                    format!("[W] OSCILLATOR WAVEFORM: {}", self.patch.waveform.name()),
                    rgb(255, 210, 100),
                    rgb(26, 34, 48),
                ),
                Action::Preset(i) => {
                    let active = PRESET_NAMES[i] == self.patch.name;
                    (
                        format!("[{}] {}", i + 1, PRESET_NAMES[i]),
                        if active {
                            rgb(95, 245, 255)
                        } else {
                            rgb(150, 165, 190)
                        },
                        if active {
                            rgb(32, 48, 66)
                        } else {
                            rgb(20, 25, 36)
                        },
                    )
                }
            };
            c.rect(r.x, r.y, r.w, r.h, fill);
            c.frame(r.x, r.y, r.w, r.h, color);
            c.text_center(r.x + r.w / 2, r.y + r.h / 2 - 4, &label, 1, color);
        }

        for (i, param) in Param::ALL.into_iter().enumerate() {
            let track = slider_track(i);
            let value = self.patch.get(param);
            let (lo, hi) = param.range();
            let norm = ((value - lo) / (hi - lo)).clamp(0.0, 1.0);
            // Short envelope times need the third decimal to be readable.
            let places = if hi <= 1.0 { 3 } else { 2 };
            let text = format!("{}: {value:.places$}", param.label());
            c.text(16, track.y - 13, &text, 1, rgb(200, 220, 235));
            c.rect(track.x, track.y, track.w, track.h, rgb(22, 28, 40));
            c.frame(track.x, track.y, track.w, track.h, rgb(60, 80, 110));
            let fill = (f64::from(track.w - 2) * norm) as i32;
            c.rect(
                track.x + 1,
                track.y + 1,
                fill,
                track.h - 2,
                rgb(95, 245, 195),
            );
        }

        let x = LEFT_W + 36;
        let w = width - x - 16;
        let h = (height - 152) / 2;
        self.draw_scope(c, Rect { x, y: 98, w, h });
        self.draw_spectrum(
            c,
            Rect {
                x,
                y: 112 + h,
                w,
                h,
            },
        );

        c.rect(0, height - 28, width, 28, rgb(18, 24, 36));
        let limit = (width as usize - 32) / 8;
        let status: String = self.status.chars().take(limit).collect();
        c.text(16, height - 18, &status, 1, rgb(175, 235, 220));
    }

    fn draw_scope(&self, c: &mut Canvas, r: Rect) {
        let color = rgb(75, 225, 255);
        c.rect(r.x, r.y, r.w, r.h, rgb(15, 20, 30));
        c.frame(r.x, r.y, r.w, r.h, color);
        c.text(r.x + 14, r.y + 10, "TIME-DOMAIN OSCILLOSCOPE", 1, color);
        let length = format!("{:.2}s", self.samples.len() as f64 / f64::from(RATE));
        c.text(
            r.x + r.w - 14 - Canvas::text_width(&length, 1),
            r.y + 10,
            &length,
            1,
            color,
        );
        let mid = r.y + r.h / 2 + 8;
        c.rect(r.x + 10, mid, r.w - 20, 1, rgb(40, 55, 75));
        let columns = (r.w - 24) as usize;
        let scale = (r.h as f32 - 48.0) / 2.0;
        // Each column spans its min and max so fast oscillation does not alias.
        for col in 0..columns {
            let from = col * self.samples.len() / columns;
            let to = ((col + 1) * self.samples.len() / columns + 1).min(self.samples.len());
            let (lo, hi) = self.samples[from..to]
                .iter()
                .fold((1.0f32, -1.0f32), |(lo, hi), &s| (lo.min(s), hi.max(s)));
            let px = r.x + 12 + col as i32;
            c.line(
                px,
                mid - (hi * scale) as i32,
                px,
                mid - (lo * scale) as i32,
                rgb(95, 250, 195),
            );
        }
    }

    fn draw_spectrum(&self, c: &mut Canvas, r: Rect) {
        let color = rgb(255, 145, 225);
        c.rect(r.x, r.y, r.w, r.h, rgb(15, 20, 30));
        c.frame(r.x, r.y, r.w, r.h, color);
        c.text(
            r.x + 14,
            r.y + 10,
            "64-BAND SPECTRUM (0-11 kHz, ATTACK)",
            1,
            color,
        );
        let bar = (r.w - 28) / BANDS as i32;
        for (i, mag) in self.spectrum.iter().enumerate() {
            let bh = (mag * (r.h - 48) as f32) as i32;
            let i = i as i32;
            let shade = rgb(255, (110 + i * 2) as u8, (215 - i * 2) as u8);
            c.rect(r.x + 14 + i * bar, r.y + r.h - 12 - bh, bar - 2, bh, shade);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn studio() -> Studio {
        Studio::new(preset(2), std::env::temp_dir().join("unused"))
    }

    #[test]
    fn clicking_buttons_and_sliders_edits_the_patch() {
        let mut s = studio();
        assert!(s.press(20, 70), "first preset button");
        assert_eq!(s.patch.name, "UI_CONFIRM");
        assert!(s.press(100, 110), "waveform button");
        assert_eq!(s.patch.waveform, preset(0).waveform.next());
        let volume = slider_track(12);
        assert!(!s.press(volume.x, volume.y + 5));
        assert_eq!(s.patch.volume, 0.0);
        s.drag(10_000);
        assert_eq!(s.patch.volume, 1.0);
        assert!(s.release());
        assert!(!s.release());
    }

    #[test]
    fn layout_fits_the_canvas_without_overlap() {
        let mut rects: Vec<Rect> = buttons().into_iter().map(|b| b.0).collect();
        rects.extend((0..Param::ALL.len()).map(slider_track));
        for (i, a) in rects.iter().enumerate() {
            assert!(a.x >= 0 && a.x + a.w <= WIDTH as i32);
            assert!(a.y + a.h <= HEIGHT as i32 - 28);
            for b in &rects[i + 1..] {
                let apart =
                    a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y;
                assert!(apart, "{a:?} overlaps {b:?}");
            }
        }
    }
}
