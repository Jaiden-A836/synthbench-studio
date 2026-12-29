use clap::ValueEnum;
use synthbench_studio::music::{self, Options, Style};
use synthbench_studio::request::{from_description, random_seed, Request};
use synthbench_studio::score::Wave;
use synthbench_studio::Quality;
use synthbench_studio::{
    ambience, instruments, loudness, sfx, synth, wav, Audio, Drum, Mood, Score,
};

fn check(score: &Score) -> Audio {
    let audio = synth::render(score).unwrap_or_else(|e| panic!("{}: {e:#}", score.name));
    let top = audio
        .left
        .iter()
        .chain(&audio.right)
        .fold(0.0f32, |m, s| m.max(s.abs()));
    assert!(
        top <= score.peak as f32 + 0.001,
        "{} peak {top}",
        score.name
    );
    assert!(top > 0.05, "{} is nearly silent: {top}", score.name);
    assert!(audio.left.iter().all(|s| s.is_finite()), "{}", score.name);
    let again = Score::from_json(&score.to_json().unwrap()).unwrap();
    assert_eq!(&again, score);
    audio
}

#[test]
fn every_effect_renders_and_repeats() {
    let moods = Mood::value_variants();
    for (n, &kind) in sfx::Kind::value_variants().iter().enumerate() {
        check(&sfx::generate(kind, moods[n % moods.len()], "a"));
        // Several seeds reach the alternative designs.
        for seed in ["b", "c", "d"] {
            check(&sfx::generate(kind, Mood::Neutral, seed));
        }
        let one = sfx::generate(kind, Mood::Neutral, "a");
        assert_eq!(one, sfx::generate(kind, Mood::Neutral, "a"));
        assert_ne!(
            one,
            sfx::generate(kind, Mood::Neutral, "b"),
            "{}",
            kind.name()
        );
    }
}

#[test]
fn gunshots_keep_their_body_in_mono_and_their_reflections_in_stereo() {
    use sfx::Kind::*;
    let rate = synth::RATE as usize;
    for kind in [Pistol, Rifle, Shotgun, Sniper, Machinegun, Cannon] {
        let score = sfx::generate(kind, Mood::Neutral, "steel");
        let audio = check(&score);
        let rms = |start: usize, end: usize, sign: f32| {
            let range = rate * start / 1000..rate * end / 1000;
            let count = range.len();
            let squares = audio.left[range.clone()]
                .iter()
                .zip(&audio.right[range])
                .map(|(l, r)| ((l + sign * r) * 0.5).powi(2))
                .sum::<f32>();
            (squares / count as f32).sqrt()
        };
        // A single peak can mask a thin report. Check the body after the crack
        // and the early room response well before the long reverb tail.
        assert!(rms(0, 10, 1.) > 0.16, "{} attack", kind.name());
        assert!(rms(12, 80, 1.) > 0.09, "{} body", kind.name());
        assert!(rms(22, 100, -1.) > 0.003, "{} stereo", kind.name());
    }
}

#[test]
fn burst_layers_share_a_firing_schedule() {
    let score = sfx::generate(sfx::Kind::Machinegun, Mood::Neutral, "steel");
    let shots: Vec<_> = score
        .tracks
        .iter()
        .filter(|t| t.instrument.drum == Drum::Boom && t.instrument.wave == Wave::Drum)
        .collect();
    assert!((8..=12).contains(&shots.len()));
    for shot in shots {
        let aligned = score
            .tracks
            .iter()
            .filter(|t| {
                t.instrument.wave == Wave::Noise
                    && t.start <= shot.start
                    && shot.start - t.start < 0.008
            })
            .count();
        assert_eq!(aligned, 2);
    }
}

#[test]
fn every_feeling_shapes_every_mode() {
    for &mood in Mood::value_variants() {
        check(&sfx::generate(sfx::Kind::Coin, mood, "a"));
        check(&sfx::generate(sfx::Kind::Explosion, mood, "a"));
        ambience::generate(ambience::Kind::Drone, mood, "a", 4.0, false)
            .parse()
            .unwrap();
        for &style in Style::value_variants() {
            let options = Options {
                style,
                mood,
                bars: 4,
                ..Options::default()
            };
            music::compose(&options, "m").parse().unwrap();
        }
    }
}

#[test]
fn every_scene_renders() {
    for &kind in ambience::Kind::value_variants() {
        let audio = check(&ambience::generate(kind, Mood::Neutral, "x", 6.0, false));
        assert!(audio.seconds() >= 5.9, "{}", kind.name());
    }
    let layered = ambience::mix(
        &[ambience::Kind::Rain, ambience::Kind::Fire],
        Mood::Dark,
        "x",
        6.0,
        true,
    );
    check(&layered);
}

#[test]
fn ambience_seeds_change_the_texture_and_the_timeline() {
    use ambience::Kind;
    let make = |kind, seed| ambience::generate(kind, Mood::Neutral, seed, 30.0, true);
    for kind in [
        Kind::Rain,
        Kind::Forest,
        Kind::City,
        Kind::Ocean,
        Kind::Fire,
        Kind::Wind,
    ] {
        let scene = make(kind, "close");
        assert_eq!(scene, make(kind, "close"));
        let other = make(kind, "far");
        let timeline = |score: &Score| {
            score
                .tracks
                .iter()
                .map(|t| t.notes.clone())
                .collect::<Vec<_>>()
        };
        assert_ne!(timeline(&scene), timeline(&other), "{}", kind.name());
        assert!(scene
            .tracks
            .iter()
            .any(|t| t.start > 0. || t.notes.contains("r:")));
        scene.parse().unwrap();
    }

    // White noise used to produce identical samples for every seed.
    let mut noise = ambience::generate(Kind::WhiteNoise, Mood::Neutral, "a", 1.0, true);
    let audio = check(&noise);
    assert_eq!(
        audio,
        synth::render(&Score::from_json(&noise.to_json().unwrap()).unwrap()).unwrap()
    );
    noise.noise_seed = make(Kind::WhiteNoise, "b").noise_seed;
    assert_ne!(audio, check(&noise));
}

#[test]
fn ambience_handles_short_clips_and_long_stereo_passes() {
    for &kind in ambience::Kind::value_variants() {
        for seconds in [1.0, 580.0] {
            let score = ambience::generate(kind, Mood::Neutral, "long", seconds, true);
            score
                .parse()
                .unwrap_or_else(|e| panic!("{} {seconds}: {e:#}", kind.name()));
        }
    }
}

#[test]
fn every_style_composes_at_its_loudness() {
    for &style in Style::value_variants() {
        let options = Options {
            style,
            bars: 8,
            ..Options::default()
        };
        let score = music::compose(&options, "x");
        let audio = check(&score);
        let target = score.loudness.unwrap();
        let got = loudness(&audio).unwrap();
        assert!(
            (got - target).abs() < 3.0,
            "{} {got} vs {target}",
            style.name()
        );
        assert_ne!(score, music::compose(&options, "y"), "{}", style.name());
        assert_eq!(score, music::compose(&options, "x"));
    }
}

#[test]
fn intensity_blending_and_long_pieces_work() {
    let options = Options {
        style: Style::Metal,
        bars: 64,
        intensity: 1.0,
        blend: Some(Style::Waltz),
        ..Options::default()
    };
    check(&music::compose(&options, "x"));
}

#[test]
fn every_instrument_sounds_and_drums_too() {
    for name in instruments::all_names() {
        let json = format!(r#"{{"tracks":[{{"instrument":"{name}","notes":"C4 E2 C6:0.25"}}]}}"#);
        check(&Score::from_json(&json).unwrap());
    }
    for drum in Drum::ALL {
        let name = drum.name();
        let json = format!(
            r#"{{"tracks":[{{"instrument":{{"wave":"drum","drum":"{name}","decay":0.2}},"notes":"100hz"}}]}}"#
        );
        check(&Score::from_json(&json).unwrap());
    }
    for (modifier, _) in instruments::MODIFIERS {
        let json =
            format!(r#"{{"tracks":[{{"instrument":"{modifier}.guitar","notes":"C3+G3 C4"}}]}}"#);
        check(&Score::from_json(&json).unwrap());
    }
    assert!(instruments::find("nope.piano").is_none());
}

/// Fundamental from the autocorrelation peak, which harmonics do not fool.
fn pitch_of(instrument: &str, note: &str) -> f64 {
    let json = format!(
        r#"{{"bpm":60,"quality":"medium","tracks":[{{"instrument":{instrument},"notes":"{note}:1"}}]}}"#
    );
    let audio = synth::render(&Score::from_json(&json).unwrap()).unwrap();
    let window = &audio.left[4410..13_230];
    let score = |lag: usize| -> f64 {
        window
            .iter()
            .zip(&window[lag..])
            .map(|(&a, &b)| f64::from(a * b))
            .sum::<f64>()
            / (window.len() - lag) as f64
    };
    let best = (60..400)
        .max_by(|&a, &b| score(a).total_cmp(&score(b)))
        .unwrap();
    let (l, m, r) = (score(best - 1), score(best), score(best + 1));
    44_100.0 / (best as f64 + 0.5 * (l - r) / (l - 2.0 * m + r))
}

#[test]
fn oscillators_and_strings_are_in_tune() {
    let sine = pitch_of("{}", "A4");
    assert!((sine - 440.0).abs() < 1.0, "{sine}");
    let string = pitch_of(r#"{"wave":"pluck","decay":4,"bright":0.0}"#, "A3");
    assert!((string - 220.0).abs() < 1.5, "{string}");
}

#[test]
fn descriptions_are_understood() {
    let cases = [
        ("a sad rainy piano tune", "music, sad mood, piano"),
        ("epic explosion", "explosion effect, epic mood"),
        ("calm ocean waves", "ocean ambience, calm mood"),
        ("dark 8-bit music", "chiptune music, dark mood"),
        ("very combat styled heavy music", "metal rhythm"),
        ("scary haunted house ambience", "haunted ambience"),
        (
            "distorted guitar punk",
            "punk music, neutral mood, distorted.guitar",
        ),
        ("rain and campfire ambience", "with "),
        ("car crash", "crash effect"),
    ];
    for (text, expected) in cases {
        let (request, heard) = from_description(text);
        assert!(heard.contains(expected), "{text}: {heard}");
        check(&match request {
            Request::Music(o) => music::compose(&Options { bars: 4, ..o }, "1"),
            other => other.score("1"),
        });
    }
    assert_ne!(random_seed(), random_seed());
}

#[test]
fn bad_scores_are_rejected() {
    for json in [
        r#"{"tracks":[]}"#,
        r#"{"tracks":[{"notes":"H4"}]}"#,
        r#"{"tracks":[{"notes":"C4:-1"}]}"#,
        r#"{"tracks":[{"notes":"C4:600","repeat":4000000}]}"#,
        r#"{"tracks":[{"notes":"C4","gain":99}]}"#,
        r#"{"tracks":[{"notes":"C4","typo":1}]}"#,
        r#"{"tracks":[{"notes":"C4","instrument":"kazoo"}]}"#,
        r#"{"bpm":0,"tracks":[{"notes":"C4"}]}"#,
    ] {
        assert!(Score::from_json(json).is_err(), "{json}");
    }
}

#[test]
fn example_score_renders() {
    check(&Score::from_json(include_str!("../examples/theme.json")).unwrap());
}

#[test]
fn files_are_never_overwritten() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("unique");
    let _ = std::fs::remove_dir_all(&dir);
    let (first, file) = wav::create_unique(&dir, "a").unwrap();
    let score = sfx::generate(sfx::Kind::Click, Mood::Neutral, "1");
    wav::write(file, &synth::render(&score).unwrap()).unwrap();
    let (second, _) = wav::create_unique(&dir, "a").unwrap();
    assert_ne!(first, second);
    assert!(std::fs::metadata(first).unwrap().len() > 44);
}

#[test]
fn every_quality_tier_sounds_different() {
    let styles = [Style::Metal, Style::Lofi, Style::Cinematic, Style::Chiptune];
    let mut scores: Vec<Score> = styles
        .iter()
        .map(|&style| {
            let options = Options {
                style,
                bars: 8,
                ..Options::default()
            };
            music::compose(&options, "q")
        })
        .collect();
    scores.push(sfx::generate(sfx::Kind::Explosion, Mood::Neutral, "q"));
    scores.push(sfx::generate(sfx::Kind::Coin, Mood::Neutral, "q"));
    scores.push(ambience::generate(
        ambience::Kind::Rain,
        Mood::Neutral,
        "q",
        6.0,
        true,
    ));
    for mut score in scores {
        let renders: Vec<Audio> = Quality::ALL
            .iter()
            .map(|&quality| {
                score.quality = quality;
                check(&score)
            })
            .collect();
        for (i, a) in renders.iter().enumerate() {
            for b in &renders[i + 1..] {
                assert_ne!(a, b, "{}", score.name);
            }
        }
        // Retro is mono; the produced tiers are not.
        assert_eq!(renders[4].left, renders[4].right, "{}", score.name);
        assert_ne!(renders[0].left, renders[0].right, "{}", score.name);
    }
}

#[test]
fn acoustic_tiers_preserve_the_score_and_repeat() {
    for name in [
        "violin",
        "clarinet",
        "flute",
        "trumpet",
        "grand_piano",
        "nylon_guitar",
        "upright_bass",
        "harp",
    ] {
        let json =
            format!(r#"{{"tracks":[{{"instrument":"{name}","notes":"C4+E4:0.5 D4:0.5"}}]}}"#);
        let mut score = Score::from_json(&json).unwrap();
        let saved = Score::from_json(&score.to_json().unwrap()).unwrap();
        assert_eq!(score, saved);
        let epic = check(&score);
        assert_eq!(epic, synth::render(&saved).unwrap());
        score.tracks[0].instrument.body = Default::default();
        assert_ne!(epic, check(&score), "{name}");
        score.quality = Quality::Medium;
        let plain = check(&score);
        assert_eq!(
            plain,
            check(&Score {
                quality: Quality::Medium,
                ..saved
            })
        );
    }
}
