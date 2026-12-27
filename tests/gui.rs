//! Drives the window off screen. Set `SNAPSHOT_DIR` to also save pictures.

use std::cell::RefCell;
use std::rc::Rc;

use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use synthbench_studio::gui::{style, Mode, Studio};

#[test]
fn every_mode_generates_and_shows_a_sound() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("gui");
    let mut studio = Studio::new(dir);
    studio.set_auto_play(false);
    let studio = Rc::new(RefCell::new(studio));
    let shown = studio.clone();
    let mut harness = Harness::builder()
        .with_size([1200.0, 780.0])
        .wgpu()
        .build_ui(move |ui| {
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
        if let Ok(dir) = std::env::var("SNAPSHOT_DIR") {
            let image = harness.render().expect("cannot render the window");
            image.save(format!("{dir}/{name}.png")).unwrap();
        }
    }
    harness.get_by_label("Code").click();
    harness.run_steps(3);
    harness.get_by_label("Render code");
}
