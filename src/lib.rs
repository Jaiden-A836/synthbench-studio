//! Procedural sound-effect design: patches, synthesis, export and the studio interface.

pub mod export;
pub mod gfx;
pub mod patch;
pub mod player;
pub mod studio;
pub mod synth;

#[cfg(test)]
mod tests {
    use super::patch::{preset, Patch, Waveform, PRESET_NAMES};
    use super::{export, synth};

    #[test]
    fn every_preset_is_valid_audible_and_ends_silent() {
        for i in 0..PRESET_NAMES.len() {
            let p = preset(i);
            p.validate().unwrap();
            let samples = synth::render(&p);
            assert_eq!(samples.len(), (p.duration * 44_100.0) as usize);
            assert!(samples.iter().any(|s| s.abs() > 0.2), "{}", p.name);
            assert!(samples.iter().all(|s| s.abs() <= 1.0));
            assert_eq!(samples.last(), Some(&0.0));
        }
    }

    #[test]
    fn release_applies_even_when_attack_fills_the_sound() {
        let p = Patch {
            attack: 1.0,
            release: 0.05,
            duration: 0.1,
            ..preset(0)
        };
        let env = synth::envelope(&p, 4410);
        assert!(env[2000] > 0.0);
        assert_eq!(env[4409], 0.0);
        assert!(env.windows(2).all(|w| (w[1] - w[0]).abs() < 0.01));
    }

    #[test]
    fn mutations_stay_valid() {
        let mut rng = fastrand::Rng::with_seed(1);
        let mut p = preset(0);
        for _ in 0..500 {
            p.mutate(&mut rng);
            p.validate().unwrap();
        }
    }

    #[test]
    fn spectrum_peaks_at_the_tone() {
        let p = Patch {
            waveform: Waveform::Sine,
            freq_start: 3000.0,
            freq_end: 3000.0,
            sustain: 1.0,
            ..preset(0)
        };
        let bands = synth::spectrum(&synth::render(&p));
        let loudest = (0..bands.len())
            .max_by(|&a, &b| bands[a].total_cmp(&bands[b]))
            .unwrap();
        // Each band is 8 bins of 21.5 Hz.
        assert_eq!(loudest, 17);
    }

    #[test]
    fn exports_never_overwrite_and_reload() {
        let dir = std::env::temp_dir().join(format!("synthbench-{}", std::process::id()));
        let first = export::export(&preset(1), &dir).unwrap();
        let second = export::export(&preset(1), &dir).unwrap();
        assert_ne!(first.wav, second.wav);
        assert_eq!(Patch::load(&first.patch).unwrap(), preset(1));
        assert!(std::fs::read_to_string(&first.python)
            .unwrap()
            .contains("def synth_ui_error("));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn rejects_names_that_could_escape_the_export_folder() {
        for name in ["", "../x", "a b", "q\"uote"] {
            let p = Patch {
                name: name.into(),
                ..preset(0)
            };
            assert!(p.validate().is_err(), "{name}");
        }
    }
}
