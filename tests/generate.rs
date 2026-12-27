use clap::ValueEnum;
use synthbench_studio::music::{self, Options, Style};
use synthbench_studio::request::{from_description, random_seed, Request};
use synthbench_studio::{ambience, instruments, loudness, sfx, synth, wav, Audio, Mood, Score};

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
    assert!(top > 0.2, "{} is nearly silent: {top}", score.name);
    assert!(audio.left.iter().all(|s| s.is_finite()), "{}", score.name);
    let again = Score::from_json(&score.to_json().unwrap()).unwrap();
    assert_eq!(&again, score);
    audio
}

#[test]
fn every_effect_in_every_mood_renders_and_repeats() {
    for &kind in sfx::Kind::value_variants() {
        for &mood in Mood::value_variants() {
            check(&sfx::generate(kind, mood, "a"));
        }
        for seed in ["b", "c", "d", "e"] {
            check(&sfx::generate(kind, Mood::Neutral, seed));
        }
        let one = sfx::generate(kind, Mood::Neutral, "a");
        assert_eq!(check(&one), check(&one));
        assert_ne!(one, sfx::generate(kind, Mood::Neutral, "b"));
    }
}

#[test]
fn every_scene_renders() {
    for &kind in ambience::Kind::value_variants() {
        let audio = check(&ambience::generate(kind, Mood::Neutral, "x", 6.0, false));
        assert!(audio.seconds() >= 5.9, "{}", kind.name());
        let looped = ambience::generate(kind, Mood::Dark, "x", 6.0, true);
        check(&looped);
    }
}

#[test]
fn every_style_and_mood_composes_at_its_loudness() {
    for &style in Style::value_variants() {
        for &mood in Mood::value_variants() {
            let options = Options {
                style,
                mood,
                bars: 4,
                ..Options::default()
            };
            music::compose(&options, "m").parse().unwrap();
        }
        let options = Options {
            style,
            bars: 24,
            ..Options::default()
        };
        let score = music::compose(&options, "x");
        let audio = check(&score);
        let target = score.loudness.unwrap();
        let got = loudness(&audio).unwrap();
        assert!(
            (got - target).abs() < 2.5,
            "{} {got} vs {target}",
            style.name()
        );
        assert_ne!(score, music::compose(&options, "y"));
        assert_eq!(score, music::compose(&options, "x"));
    }
}

#[test]
fn every_instrument_sounds_and_drums_too() {
    for name in instruments::all_names() {
        let json = format!(r#"{{"tracks":[{{"instrument":"{name}","notes":"C4 E2 C6:0.25"}}]}}"#);
        check(&Score::from_json(&json).unwrap());
    }
    for drum in [
        "kick", "snare", "hat", "clap", "tom", "cymbal", "rim", "shaker",
    ] {
        let json = format!(
            r#"{{"tracks":[{{"instrument":{{"wave":"drum","drum":"{drum}","decay":0.2}},"notes":"100hz"}}]}}"#
        );
        check(&Score::from_json(&json).unwrap());
    }
}

/// Fundamental from the autocorrelation peak, which harmonics do not fool.
fn pitch_of(instrument: &str, note: &str) -> f64 {
    let json =
        format!(r#"{{"bpm":60,"tracks":[{{"instrument":{instrument},"notes":"{note}:1"}}]}}"#);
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
