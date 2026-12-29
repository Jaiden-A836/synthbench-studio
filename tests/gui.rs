//! Drives the window off screen. Set `SNAPSHOT_DIR` to also save pictures.

use std::cell::RefCell;
use std::rc::Rc;

use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use synthbench_studio::gui::{style, Mode, Studio};

#[test]
fn every_mode_generates_and_shows_a_sound() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("gui");
    let dir = dir.join(std::process::id().to_string());
    let mut studio = Studio::new(dir.clone());
    studio.set_auto_play(false);
    let studio = Rc::new(RefCell::new(studio));
    let shown = studio.clone();
    let snapshots = std::env::var_os("SNAPSHOT_DIR").map(std::path::PathBuf::from);
    let mut builder = Harness::builder().with_size([1200.0, 780.0]);
    if snapshots.is_some() {
        builder = builder.wgpu();
    }
    let mut harness = builder.build_ui(move |ui| {
        style(ui.ctx());
        shown.borrow_mut().show(ui);
    });
    for (mode, name) in [
        (Mode::Sfx, "sfx"),
        (Mode::Music, "music"),
        (Mode::Ambience, "ambience"),
    ] {
        studio.borrow_mut().set_mode(mode);
        harness.run();
        harness.get_by_label("Generate  (G)").click();
        harness.run_steps(2);
        while studio.borrow().is_busy() {
            std::thread::sleep(std::time::Duration::from_millis(50));
            harness.step();
        }
        harness.run_steps(3);
        harness.get_by_label("Export WAV + score");
        let export = harness.get_by_label("Export loop set");
        if mode == Mode::Sfx {
            export.click();
            harness.run_steps(2);
            while studio.borrow().is_busy() {
                std::thread::sleep(std::time::Duration::from_millis(50));
                harness.step();
            }
            harness.run_steps(3);
            assert!(std::fs::read_dir(&dir)
                .unwrap()
                .flatten()
                .any(|entry| { entry.path().join("loop-04.wav").is_file() }));
        }
        if let Some(dir) = &snapshots {
            let image = harness.render().expect("cannot render the window");
            image.save(dir.join(format!("{name}.png"))).unwrap();
        }
    }
    harness.get_by_label("Code").click();
    harness.run_steps(3);
    harness.get_by_label("Render code");
}
