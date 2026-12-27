//! Oscillator, noise and filter building blocks.

use std::f64::consts::{PI, TAU};

use crate::score::FilterKind;
use crate::synth::RATE;

pub const SR: f64 = RATE as f64;

/// Smooths the jump of a square or saw wave to reduce aliasing (PolyBLEP).
pub fn blep(phase: f64, step: f64) -> f64 {
    if phase < step {
        let x = phase / step;
        x + x - x * x - 1.0
    } else if phase > 1.0 - step {
        let x = (phase - 1.0) / step;
        x * x + x + x + 1.0
    } else {
        0.0
    }
}

pub fn saw(phase: f64, step: f64) -> f64 {
    let p = phase.rem_euclid(1.0);
    2.0 * p - 1.0 - blep(p, step)
}

pub fn square(phase: f64, step: f64, duty: f64) -> f64 {
    let p = phase.rem_euclid(1.0);
    let naive = if p < duty { 1.0 } else { -1.0 };
    naive + blep(p, step) - blep((p + 1.0 - duty).rem_euclid(1.0), step)
}

pub fn triangle(phase: f64) -> f64 {
    2.0 * (2.0 * phase.rem_euclid(1.0) - 1.0).abs() - 1.0
}

/// White, pink (Paul Kellet's filter) and brown noise from one generator.
pub struct Noise {
    rng: fastrand::Rng,
    pink: [f64; 3],
    brown: f64,
}

impl Noise {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: fastrand::Rng::with_seed(seed),
            pink: [0.0; 3],
            brown: 0.0,
        }
    }

    pub fn white(&mut self) -> f64 {
        self.rng.f64() * 2.0 - 1.0
    }

    pub fn pink(&mut self) -> f64 {
        let w = self.white();
        let [a, b, c] = &mut self.pink;
        *a = 0.99765 * *a + w * 0.099_046;
        *b = 0.963 * *b + w * 0.296_516_4;
        *c = 0.57 * *c + w * 1.052_691_3;
        (*a + *b + *c + w * 0.1848) * 0.25
    }

    pub fn brown(&mut self) -> f64 {
        self.brown = (self.brown + 0.02 * self.white()) / 1.02;
        self.brown * 3.5
    }
}

/// State-variable filter (Simper's trapezoidal form), stable under modulation.
#[derive(Default, Clone, Copy)]
pub struct Svf {
    ic1: f64,
    ic2: f64,
    g: f64,
    k: f64,
}

impl Svf {
    pub fn new(cutoff: f64, q: f64) -> Self {
        let mut svf = Self::default();
        svf.tune(cutoff, q);
        svf
    }

    pub fn tune(&mut self, cutoff: f64, q: f64) {
        self.g = (PI * cutoff.clamp(10.0, SR * 0.45) / SR).tan();
        self.k = 1.0 / q;
    }

    pub fn run(&mut self, kind: FilterKind, input: f64) -> f64 {
        let a1 = 1.0 / (1.0 + self.g * (self.g + self.k));
        let a2 = self.g * a1;
        let v3 = input - self.ic2;
        let v1 = a1 * self.ic1 + a2 * v3;
        let v2 = self.ic2 + a2 * self.ic1 + self.g * a2 * v3;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        match kind {
            FilterKind::Low => v2,
            // Scaled so the peak does not grow with resonance.
            FilterKind::Band => v1 * self.k.min(1.5),
            FilterKind::High => input - self.k * v1 - v2,
        }
    }
}

/// A decaying sine computed by rotating a vector, much cheaper than `sin`.
pub struct Partial {
    x: f64,
    y: f64,
    cos: f64,
    sin: f64,
}

impl Partial {
    /// `t60` is the seconds needed to fall by 60 dB; infinite never decays.
    pub fn new(hz: f64, amp: f64, t60: f64) -> Self {
        let radius = 0.001f64.powf(1.0 / (t60 * SR));
        let angle = TAU * hz / SR;
        Self {
            x: amp,
            y: 0.0,
            cos: angle.cos() * radius,
            sin: angle.sin() * radius,
        }
    }

    pub fn next_sample(&mut self) -> f64 {
        let y = self.y;
        (self.x, self.y) = (
            self.x * self.cos - self.y * self.sin,
            self.x * self.sin + self.y * self.cos,
        );
        y
    }
}
