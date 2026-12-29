//! The studio window: pick SFX, Music or Ambience, a feeling and the details,
//! then listen, look, edit the score and export.

mod view;

use crate::Quality;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::Arc;

use anyhow::{anyhow, Result};
use clap::ValueEnum;
use eframe::egui::{self, Color32, RichText};

use crate::mood::Mood;
use crate::music::{self, Key, Style};
use crate::player::Player;
use crate::request::{from_description, random_seed, Request};
use crate::score::Score;
use crate::synth::{self, Audio};
use crate::{ambience, instruments, sfx, wav};

const HISTORY: usize = 16;
const AUTO: &str = "auto";
const NONE: &str = "none";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Sfx,
    Music,
    Ambience,
}

impl Mode {
    const ALL: [Self; 3] = [Self::Sfx, Self::Music, Self::Ambience];

    fn label(self) -> &'static str {
        match self {
            Self::Sfx => "Sound effects",
            Self::Music => "Music",
            Self::Ambience => "Ambience",
        }
    }

    fn accent(self) -> Color32 {
        match self {
            Self::Sfx => Color32::from_rgb(255, 150, 80),
            Self::Music => Color32::from_rgb(168, 130, 255),
            Self::Ambience => Color32::from_rgb(70, 205, 175),
        }
    }
}

/// What is typed and picked to narrow one of the long lists.
#[derive(Default)]
struct Filter {
    search: String,
    /// Empty shows every family.
    group: &'static str,
}

/// A rendered sound and everything needed to draw it.
struct Take {
    score: Score,
    seed: Option<String>,
    request: Option<Request>,
    audio: Arc<Audio>,
    peaks: Vec<[(f32, f32); 2]>,
    picture: egui::ColorImage,
    loudness: Option<f64>,
}

enum Finished {
    Sound(Box<Take>),
    Loops(PathBuf),
}

type Job = Result<Finished>;

fn make(score: Score, seed: Option<String>, request: Option<Request>) -> Job {
    let audio = synth::render(&score)?;
    Ok(Finished::Sound(Box::new(Take {
        peaks: view::peaks(&audio, 900),
        picture: view::spectrogram(&audio),
        loudness: crate::fx::loudness(&audio),
        audio: Arc::new(audio),
        score,
        seed,
        request,
    })))
}

pub struct Studio {
    mode: Mode,
    mood: Mood,
    quality: Quality,
    sfx: sfx::Kind,
    style: Style,
    scene: ambience::Kind,
    bars: u32,
    key: String,
    bpm: Option<f64>,
    lead: String,
    chords: String,
    bass: String,
    /// Modifier put in front of the melody instrument.
    lead_effect: String,
    drums: bool,
    intensity: f64,
    blend: Option<Style>,
    layers: Vec<ambience::Kind>,
    /// Search state of the sound, style, scene and feeling lists.
    filters: [Filter; 4],
    seconds: f64,
    seamless: bool,
    seed: String,
    keep_seed: bool,
    description: String,
    code: String,
    show_code: bool,
    loop_playback: bool,
    auto_play: bool,
    loop_count: u32,
    status: String,
    takes: Vec<Take>,
    current: usize,
    pending: Option<Receiver<Job>>,
    texture: Option<(usize, egui::TextureHandle)>,
    player: Option<Player>,
    export_dir: PathBuf,
    /// Counts takes so the spectrogram texture can be refreshed.
    made: usize,
}

impl Studio {
    pub fn new(export_dir: PathBuf) -> Self {
        Self {
            mode: Mode::Sfx,
            mood: Mood::Neutral,
            quality: Quality::default(),
            sfx: sfx::Kind::default(),
            style: Style::default(),
            scene: ambience::Kind::default(),
            bars: 16,
            key: AUTO.to_owned(),
            bpm: None,
            lead: AUTO.to_owned(),
            chords: AUTO.to_owned(),
            bass: AUTO.to_owned(),
            lead_effect: NONE.to_owned(),
            drums: true,
            intensity: 0.5,
            blend: None,
            layers: Vec::new(),
            filters: Default::default(),
            seconds: 20.0,
            seamless: true,
            seed: random_seed(),
            keep_seed: false,
            description: String::new(),
            code: String::new(),
            show_code: false,
            loop_playback: false,
            auto_play: true,
            loop_count: 4,
            status: "Pick a mode and press Generate.".to_owned(),
            takes: Vec::new(),
            current: 0,
            pending: None,
            texture: None,
            player: None,
            export_dir,
            made: 0,
        }
    }

    pub fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
    }

    /// Turns off playback after generating, for tests and quiet use.
    pub fn set_auto_play(&mut self, on: bool) {
        self.auto_play = on;
    }

    fn request(&self) -> Request {
        let named = |s: &str| (s != AUTO).then(|| s.to_owned());
        match self.mode {
            Mode::Sfx => Request::Sfx {
                kind: self.sfx,
                mood: self.mood,
            },
            Mode::Music => Request::Music(music::Options {
                style: self.style,
                mood: self.mood,
                bars: self.bars,
                key: self.key.parse::<Key>().ok(),
                bpm: self.bpm,
                lead: named(&self.lead).map(|lead| {
                    if self.lead_effect == NONE {
                        lead
                    } else {
                        format!("{}.{lead}", self.lead_effect)
                    }
                }),
                chords: named(&self.chords),
                bass: named(&self.bass),
                drums: self.drums,
                intensity: self.intensity,
                blend: self.blend,
            }),
            Mode::Ambience => Request::Ambience {
                kind: self.scene,
                mood: self.mood,
                seconds: self.seconds,
                looped: self.seamless,
                with: self.layers.clone(),
            },
        }
    }

    /// Composes and renders on a worker thread.
    pub fn generate(&mut self, ctx: &egui::Context) {
        if self.pending.is_some() {
            return;
        }
        if !self.keep_seed {
            self.seed = random_seed();
        }
        let request = self.request();
        let (seed, quality) = (self.seed.clone(), self.quality);
        self.spawn(ctx, move || {
            let mut score = request.score(&seed);
            score.quality = quality;
            make(score, Some(seed), Some(request))
        });
    }

    fn spawn(&mut self, ctx: &egui::Context, job: impl FnOnce() -> Job + Send + 'static) {
        let (send, receive) = std::sync::mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            // The window may have closed meanwhile.
            let _ = send.send(job());
            ctx.request_repaint();
        });
        self.pending = Some(receive);
        self.status = "Rendering…".to_owned();
    }

    pub fn is_busy(&self) -> bool {
        self.pending.is_some()
    }

    /// Takes a finished render from the worker.
    fn collect(&mut self) {
        let Some(receive) = &self.pending else {
            return;
        };
        let job = match receive.try_recv() {
            Ok(job) => job,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err(anyhow!("the renderer stopped")),
        };
        self.pending = None;
        match job {
            Ok(Finished::Loops(path)) => {
                self.status = format!("Saved loop set to {}", path.display());
            }
            Ok(Finished::Sound(take)) => {
                self.code = take.score.to_json().unwrap_or_default();
                self.status = format!("Made {}", take.score.name);
                self.loop_playback = take.score.loop_fade > 0.0;
                self.takes.insert(0, *take);
                self.takes.truncate(HISTORY);
                self.current = 0;
                self.made += 1;
                if self.auto_play {
                    self.play(0.0);
                }
            }
            Err(e) => self.status = format!("Error: {e:#}"),
        }
    }

    fn take(&self) -> Option<&Take> {
        self.takes.get(self.current)
    }

    fn play(&mut self, from: f64) {
        let Some(audio) = self.take().map(|t| t.audio.clone()) else {
            return;
        };
        if self.player.is_none() {
            match Player::open() {
                Ok(player) => self.player = Some(player),
                Err(e) => {
                    self.status = format!("Audio unavailable: {e:#}");
                    return;
                }
            }
        }
        if let Some(player) = &self.player {
            player.play(audio, from, self.loop_playback);
        }
    }

    fn position(&self) -> Option<f64> {
        self.player.as_ref().and_then(Player::position)
    }

    fn toggle_play(&mut self) {
        match &self.player {
            Some(player) if player.position().is_some() => player.stop(),
            _ => self.play(0.0),
        }
    }

    fn export_loops(&mut self, ctx: &egui::Context) {
        let Some(take) = self.take() else { return };
        let score = take.score.clone();
        let source = take.request.clone().zip(take.seed.clone());
        let dir = self.export_dir.clone();
        let count = self.loop_count;
        self.spawn(ctx, move || {
            let source = source
                .as_ref()
                .map(|(request, seed)| (request, seed.as_str()));
            crate::loops::export(&dir, &score, count, source).map(Finished::Loops)
        });
        self.status = format!("Exporting {count} loops…");
    }

    fn export(&mut self) {
        let Some(take) = self.take() else {
            return;
        };
        let result = (|| -> Result<PathBuf> {
            let (path, file) = wav::create_unique(&self.export_dir, &take.score.name)?;
            wav::write(file, &take.audio)?;
            std::fs::write(path.with_extension("json"), take.score.to_json()?)?;
            Ok(path)
        })();
        self.status = match result {
            Ok(path) => format!("Saved {} and its score", path.display()),
            Err(e) => format!("Export failed: {e:#}"),
        };
    }

    fn describe(&mut self, ctx: &egui::Context) {
        if self.description.trim().is_empty() {
            return;
        }
        let (request, heard) = from_description(&self.description);
        match request {
            Request::Sfx { kind, mood } => {
                (self.mode, self.sfx, self.mood) = (Mode::Sfx, kind, mood);
            }
            Request::Music(o) => {
                (self.mode, self.style, self.mood) = (Mode::Music, o.style, o.mood);
                self.lead = o.lead.unwrap_or_else(|| AUTO.to_owned());
                self.chords = o.chords.unwrap_or_else(|| AUTO.to_owned());
                self.bass = o.bass.unwrap_or_else(|| AUTO.to_owned());
                self.lead_effect = NONE.to_owned();
                (self.intensity, self.blend) = (o.intensity, o.blend);
            }
            Request::Ambience {
                kind, mood, with, ..
            } => {
                (self.mode, self.scene, self.mood) = (Mode::Ambience, kind, mood);
                self.layers = with;
            }
        }
        self.generate(ctx);
        self.status = format!("Understood: {heard}. Rendering…");
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        ui.horizontal(|ui| {
            ui.label(RichText::new("SynthBench").size(22.0).strong());
            ui.add_space(16.0);
            for mode in Mode::ALL {
                let on = self.mode == mode;
                if chip(ui, mode.label(), on, mode.accent(), 16.0).clicked() {
                    self.mode = mode;
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let go = ui.button("Create").clicked();
                let edit = egui::TextEdit::singleline(&mut self.description)
                    .hint_text("Describe it: \"sad rainy piano\", \"epic explosion\"")
                    .desired_width(330.0);
                let entered =
                    ui.add(edit).lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if go || entered {
                    self.describe(&ctx);
                }
            });
        });
    }

    /// Picks a random sound, style or scene and feeling, then generates.
    fn surprise(&mut self, ctx: &egui::Context) {
        fn any<T: Copy>(all: &[T]) -> T {
            all[fastrand::usize(..all.len())]
        }
        match self.mode {
            Mode::Sfx => self.sfx = any(sfx::Kind::value_variants()),
            Mode::Music => {
                self.style = any(Style::value_variants());
                (self.lead, self.chords) = (AUTO.to_owned(), AUTO.to_owned());
                (self.bass, self.lead_effect) = (AUTO.to_owned(), NONE.to_owned());
                self.blend = None;
            }
            Mode::Ambience => {
                self.scene = any(ambience::Kind::value_variants());
                self.layers.clear();
            }
        }
        self.mood = any(Mood::value_variants());
        self.filters = Default::default();
        self.generate(ctx);
    }

    fn settings(&mut self, ui: &mut egui::Ui) {
        let accent = self.mode.accent();
        heading(ui, "Quality");
        ui.horizontal_wrapped(|ui| {
            for quality in Quality::ALL {
                let on = self.quality == quality;
                if chip(ui, quality.name(), on, accent, 13.0).clicked() {
                    self.quality = quality;
                }
            }
        });
        let [sounds, styles, scenes, moods] = &mut self.filters;
        match self.mode {
            Mode::Sfx => {
                heading(ui, "Effect");
                picker(
                    ui,
                    sfx::Kind::value_variants(),
                    &mut self.sfx,
                    |k| (k.name(), k.group(), k.words()),
                    sounds,
                    accent,
                );
            }
            Mode::Music => {
                heading(ui, "Style");
                picker(
                    ui,
                    Style::value_variants(),
                    &mut self.style,
                    |s| (s.name(), s.group(), s.words()),
                    styles,
                    accent,
                );
            }
            Mode::Ambience => {
                heading(ui, "Scene");
                picker(
                    ui,
                    ambience::Kind::value_variants(),
                    &mut self.scene,
                    |k| (k.name(), k.group(), k.words()),
                    scenes,
                    accent,
                );
            }
        }
        heading(ui, "Feeling");
        picker(
            ui,
            Mood::value_variants(),
            &mut self.mood,
            |m| (m.name(), m.group(), m.words()),
            moods,
            accent,
        );

        match self.mode {
            Mode::Sfx => {}
            Mode::Music => {
                heading(ui, "Arrangement");
                ui.add(egui::Slider::new(&mut self.bars, 4..=64).text("bars"));
                let mut fixed = self.bpm.is_some();
                ui.horizontal(|ui| {
                    ui.checkbox(&mut fixed, "set tempo");
                    let mut bpm = self.bpm.unwrap_or(100.0);
                    ui.add_enabled(fixed, egui::Slider::new(&mut bpm, 50.0..=180.0).text("bpm"));
                    self.bpm = fixed.then_some(bpm.round());
                });
                ui.add(egui::Slider::new(&mut self.intensity, 0.0..=1.0).text("intensity"));
                let keys = [
                    "C", "Db", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B",
                ];
                let all: Vec<String> = keys
                    .iter()
                    .flat_map(|k| [(*k).to_owned(), format!("{k}m")])
                    .collect();
                choice(ui, "key", &mut self.key, all.iter().map(String::as_str));
                instrument_choice(ui, "lead", &mut self.lead, |_| true);
                let modifiers = instruments::MODIFIERS.iter().map(|m| m.0);
                egui::ComboBox::from_label("lead effect")
                    .selected_text(self.lead_effect.clone())
                    .width(170.0)
                    .show_ui(ui, |ui| {
                        for name in std::iter::once(NONE).chain(modifiers) {
                            ui.selectable_value(&mut self.lead_effect, name.to_owned(), name);
                        }
                    });
                instrument_choice(ui, "chords", &mut self.chords, |_| true);
                instrument_choice(ui, "bass", &mut self.bass, |family| family == "bass");
                egui::ComboBox::from_label("blend rhythm")
                    .selected_text(self.blend.map_or(NONE, Style::name))
                    .width(170.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.blend, None, NONE);
                        for &style in Style::value_variants() {
                            ui.selectable_value(&mut self.blend, Some(style), style.name());
                        }
                    });
                ui.checkbox(&mut self.drums, "drums");
            }
            Mode::Ambience => {
                heading(ui, "Length");
                ui.add(
                    egui::Slider::new(&mut self.seconds, 5.0..=300.0)
                        .logarithmic(true)
                        .text("seconds"),
                );
                ui.checkbox(&mut self.seamless, "seamless loop");
                heading(ui, "Layers");
                let mut removed = None;
                ui.horizontal_wrapped(|ui| {
                    for (i, layer) in self.layers.iter().enumerate() {
                        if chip(ui, &format!("{}  x", layer.name()), true, accent, 13.0).clicked() {
                            removed = Some(i);
                        }
                    }
                });
                if let Some(i) = removed {
                    self.layers.remove(i);
                }
                if self.layers.len() < 3 {
                    egui::ComboBox::from_label("add layer")
                        .selected_text(NONE)
                        .width(170.0)
                        .show_ui(ui, |ui| {
                            for &kind in ambience::Kind::value_variants() {
                                if ui.selectable_label(false, kind.name()).clicked() {
                                    self.layers.push(kind);
                                }
                            }
                        });
                }
            }
        }

        heading(ui, "Seed");
        ui.horizontal(|ui| {
            let label = ui.label("seed");
            ui.add(egui::TextEdit::singleline(&mut self.seed).desired_width(130.0))
                .labelled_by(label.id);
            ui.checkbox(&mut self.keep_seed, "keep");
        });
        ui.label(
            RichText::new("Unless kept, every Generate is new.")
                .small()
                .weak(),
        );
    }

    fn generate_button(&mut self, ui: &mut egui::Ui) {
        let text = if self.is_busy() {
            "Rendering…"
        } else {
            "Generate  (G)"
        };
        let button = egui::Button::new(
            RichText::new(text)
                .size(18.0)
                .strong()
                .color(Color32::BLACK),
        )
        .fill(self.mode.accent())
        .min_size(egui::vec2(ui.available_width(), 44.0));
        if ui.add_enabled(!self.is_busy(), button).clicked() {
            let ctx = ui.ctx().clone();
            self.generate(&ctx);
        }
        let surprise = ui.add_enabled(!self.is_busy(), egui::Button::new("Surprise me"));
        if surprise.clicked() {
            let ctx = ui.ctx().clone();
            self.surprise(&ctx);
        }
    }

    fn transport(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let playing = self.position().is_some();
            let label = if playing {
                "Stop  (space)"
            } else {
                "Play  (space)"
            };
            let has = self.take().is_some();
            if ui
                .add_enabled(
                    has,
                    egui::Button::new(label).min_size(egui::vec2(120.0, 28.0)),
                )
                .clicked()
            {
                self.toggle_play();
            }
            if ui.checkbox(&mut self.loop_playback, "loop").changed() {
                if let Some(player) = &self.player {
                    player.set_looped(self.loop_playback);
                }
            }
            ui.checkbox(&mut self.auto_play, "play new sounds");
            if ui
                .add_enabled(has, egui::Button::new("Export WAV + score"))
                .clicked()
            {
                self.export();
            }
            ui.separator();
            let ready = has && !self.is_busy();
            ui.add_enabled(
                ready,
                egui::Slider::new(&mut self.loop_count, 2..=32).text("clips"),
            );
            if ui
                .add_enabled(ready, egui::Button::new("Export loop set"))
                .on_hover_text("Play full clips back to back in any order, including repeats.")
                .clicked()
            {
                self.export_loops(ui.ctx());
            }
        });
        ui.label(RichText::new(&self.status).weak());
    }

    fn history(&mut self, ui: &mut egui::Ui) {
        heading(ui, "History");
        if self.takes.is_empty() {
            ui.label(RichText::new("Nothing yet.").weak());
        }
        let mut chosen = None;
        for (i, take) in self.takes.iter().enumerate() {
            let seed = take.seed.as_deref().unwrap_or("edited");
            let text = format!("{}\n{:.1}s · {seed}", take.score.name, take.audio.seconds());
            if ui.selectable_label(i == self.current, text).clicked() {
                chosen = Some(i);
            }
        }
        if let Some(i) = chosen {
            self.current = i;
            self.made += 1;
            if let Some(take) = self.takes.get(i) {
                self.code = take.score.to_json().unwrap_or_default();
                if let Some(seed) = &take.seed {
                    self.seed.clone_from(seed);
                }
            }
            self.play(0.0);
        }
    }

    fn stage(&mut self, ui: &mut egui::Ui) {
        let accent = self.mode.accent();
        ui.horizontal(|ui| {
            if chip(ui, "Sound", !self.show_code, accent, 14.0).clicked() {
                self.show_code = false;
            }
            if chip(ui, "Code", self.show_code, accent, 14.0).clicked() {
                self.show_code = true;
            }
        });
        ui.add_space(6.0);
        if self.show_code {
            self.editor(ui);
            return;
        }
        let position = self.position();
        let Some(take) = self.takes.get(self.current) else {
            ui.add_space(80.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("Nothing to hear yet").size(24.0));
                ui.label(RichText::new("Choose on the left, then press Generate.").weak());
            });
            return;
        };
        ui.label(
            RichText::new(&take.score.name)
                .size(24.0)
                .strong()
                .color(accent),
        );
        let loudness = take
            .loudness
            .map_or_else(String::new, |l| format!("  ·  {l:.1} LUFS"));
        ui.label(
            RichText::new(format!(
                "{:.2}s  ·  layers: {}  ·  {:.0} bpm{loudness}",
                take.audio.seconds(),
                take.score.tracks.len(),
                take.score.bpm
            ))
            .weak(),
        );
        ui.add_space(8.0);
        let height = (ui.available_height() * 0.52).max(120.0);
        let seek = view::waveform(
            ui,
            &take.peaks,
            take.audio.seconds(),
            position,
            accent,
            height,
        );
        ui.add_space(8.0);
        if self.texture.as_ref().is_none_or(|(n, _)| *n != self.made) {
            let handle = ui.ctx().load_texture(
                "spectrogram",
                take.picture.clone(),
                egui::TextureOptions::LINEAR,
            );
            self.texture = Some((self.made, handle));
        }
        if let Some((_, texture)) = &self.texture {
            let size = egui::vec2(ui.available_width(), ui.available_height().max(60.0));
            ui.add(
                egui::Image::new(texture)
                    .fit_to_exact_size(size)
                    .maintain_aspect_ratio(false)
                    .corner_radius(10),
            );
        }
        if let Some(seconds) = seek {
            self.play(seconds);
        }
    }

    fn editor(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("The score behind the sound. Change it and render.").weak());
        if ui
            .add_enabled(
                !self.is_busy() && !self.code.is_empty(),
                egui::Button::new("Render code"),
            )
            .clicked()
        {
            match Score::from_json(&self.code) {
                Ok(score) => {
                    let ctx = ui.ctx().clone();
                    self.spawn(&ctx, move || make(score, None, None));
                }
                Err(e) => self.status = format!("Error: {e:#}"),
            }
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            let label = ui.label(RichText::new("score JSON").small().weak());
            ui.add(
                egui::TextEdit::multiline(&mut self.code)
                    .code_editor()
                    .desired_width(f32::INFINITY)
                    .desired_rows(30),
            )
            .labelled_by(label.id);
        });
    }

    /// Draws the whole window.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        self.collect();
        let ctx = ui.ctx().clone();
        if ctx.memory(|m| m.focused()).is_none() {
            let (space, again) =
                ctx.input(|i| (i.key_pressed(egui::Key::Space), i.key_pressed(egui::Key::G)));
            if space {
                self.toggle_play();
            }
            if again {
                self.generate(&ctx);
            }
        }
        egui::Panel::top("top").show(ui, |ui| {
            ui.add_space(8.0);
            self.top_bar(ui);
            ui.add_space(8.0);
        });
        egui::Panel::bottom("transport").show(ui, |ui| {
            ui.add_space(6.0);
            self.transport(ui);
            ui.add_space(6.0);
        });
        egui::Panel::left("settings")
            .exact_size(330.0)
            .resizable(false)
            .show(ui, |ui| {
                ui.add_space(8.0);
                self.generate_button(ui);
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.settings(ui));
            });
        egui::Panel::right("history")
            .exact_size(180.0)
            .resizable(false)
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.history(ui));
            });
        egui::CentralPanel::default().show(ui, |ui| self.stage(ui));
        if self.position().is_some() {
            ctx.request_repaint();
        }
    }
}

fn heading(ui: &mut egui::Ui, text: &str) {
    ui.add_space(12.0);
    ui.label(RichText::new(text.to_uppercase()).small().strong().weak());
    ui.add_space(2.0);
}

fn chip(ui: &mut egui::Ui, text: &str, on: bool, accent: Color32, size: f32) -> egui::Response {
    let label = RichText::new(text).size(size);
    let button = if on {
        egui::Button::new(label.color(Color32::BLACK).strong()).fill(accent)
    } else {
        egui::Button::new(label)
    };
    ui.add(button.corner_radius(14).selected(on))
}

/// A searchable list of chips, grouped by family, that selects one value.
fn picker<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    values: &[T],
    selected: &mut T,
    entry: impl Fn(T) -> (&'static str, &'static str, &'static str),
    filter: &mut Filter,
    accent: Color32,
) {
    let (current, ..) = entry(*selected);
    ui.horizontal(|ui| {
        chip(ui, current, true, accent, 13.0);
        let hint = format!("search {}", values.len());
        ui.add(
            egui::TextEdit::singleline(&mut filter.search)
                .hint_text(hint)
                .desired_width(150.0),
        );
    });
    let mut groups: Vec<&'static str> = Vec::new();
    for &value in values {
        let group = entry(value).1;
        if !groups.contains(&group) {
            groups.push(group);
        }
    }
    ui.horizontal_wrapped(|ui| {
        for group in std::iter::once("").chain(groups) {
            let label = if group.is_empty() { "all" } else { group };
            let text = RichText::new(label).small();
            if ui.selectable_label(filter.group == group, text).clicked() {
                filter.group = group;
            }
        }
    });
    let search = filter.search.to_lowercase();
    egui::ScrollArea::vertical()
        .id_salt(("picker", values.len()))
        .max_height(150.0)
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for &value in values {
                    let (name, group, words) = entry(value);
                    // A search looks through every family.
                    let shown = if search.is_empty() {
                        filter.group.is_empty() || filter.group == group
                    } else {
                        name.contains(&search) || group.contains(&search) || words.contains(&search)
                    };
                    let on = *selected == value;
                    // The current pick is already shown above the list.
                    if shown && !on && chip(ui, name, false, accent, 13.0).clicked() {
                        *selected = value;
                    }
                }
            });
        });
}

/// A menu of the instruments, under their family names.
fn instrument_choice(
    ui: &mut egui::Ui,
    label: &str,
    selected: &mut String,
    wanted: impl Fn(&str) -> bool,
) {
    egui::ComboBox::from_label(label)
        .selected_text(selected.clone())
        .width(170.0)
        .height(320.0)
        .show_ui(ui, |ui| {
            ui.selectable_value(selected, AUTO.to_owned(), AUTO);
            for family in instruments::families().filter(|f| wanted(f)) {
                ui.label(RichText::new(family.to_uppercase()).small().strong().weak());
                for name in instruments::family(family) {
                    ui.selectable_value(selected, name.to_owned(), name);
                }
            }
        });
}

fn choice<'a>(
    ui: &mut egui::Ui,
    label: &str,
    selected: &mut String,
    options: impl Iterator<Item = &'a str>,
) {
    egui::ComboBox::from_label(label)
        .selected_text(selected.clone())
        .width(170.0)
        .show_ui(ui, |ui| {
            for option in std::iter::once(AUTO).chain(options) {
                ui.selectable_value(selected, option.to_owned(), option);
            }
        });
}

/// Colors and spacing for the whole window.
pub fn style(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = Color32::from_rgb(22, 24, 36);
    visuals.window_fill = Color32::from_rgb(28, 30, 44);
    visuals.extreme_bg_color = Color32::from_rgb(14, 16, 26);
    visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(40, 43, 62);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(56, 60, 86);
    ctx.set_theme(egui::Theme::Dark);
    ctx.set_visuals(visuals);
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(6.0, 6.0);
        style.spacing.button_padding = egui::vec2(10.0, 4.0);
    });
}

impl eframe::App for Studio {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

/// Opens the window and runs until it is closed.
pub fn run(export_dir: PathBuf) -> Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 780.0])
            .with_min_inner_size([940.0, 620.0]),
        ..Default::default()
    };
    eframe::run_native(
        "SynthBench Studio",
        options,
        Box::new(|cc| {
            style(&cc.egui_ctx);
            Ok(Box::new(Studio::new(export_dir)))
        }),
    )
    .map_err(|e| anyhow!("cannot open the window: {e}"))
}
