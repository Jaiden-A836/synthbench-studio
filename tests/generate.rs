use clap::ValueEnum;
use synthbench_studio::{ambience, music, sfx, synth, wav, Audio, Score};

fn check(score: &Score) -> Audio {
    let audio = synth::render(score).unwrap_or_else(|e| panic!("{}: {e:#}", score.name));
    let top = audio
        .left
        .iter()
        .chain(&audio.right)
        .fold(0.0f32, |m, s| m.max(s.abs()));
    assert!(
        (top - score.peak as f32).abs() < 0.02,
        "{} peak {top}",
        score.name
    );
    assert_eq!(audio.left.last(), Some(&0.0));
    let again = Score::from_json(&score.to_json().unwrap()).unwrap();
    assert_eq!(&again, score);
    audio
}

#[test]
fn every_generator_gives_audible_repeatable_audio() {
    for &kind in sfx::Kind::value_variants() {
        for seed in ["0", "a", "b"] {
            let score = sfx::generate(kind, seed);
            assert_eq!(check(&score), check(&score));
        }
        assert_ne!(sfx::generate(kind, "a"), sfx::generate(kind, "b"));
    }
    for &kind in ambience::Kind::value_variants() {
        let audio = check(&ambience::generate(kind, "x", 3.0));
        assert!(audio.seconds() >= 2.9, "{}", kind.name());
    }
    for &style in music::Style::value_variants() {
        let score = music::compose(style, "x", 4, None, None);
        check(&score);
        assert_ne!(score, music::compose(style, "y", 4, None, None));
    }
}

#[test]
fn a_tone_has_the_requested_pitch() {
    let score = Score::from_json(r#"{"bpm":60,"tracks":[{"notes":"A4:1"}]}"#).unwrap();
    let audio = synth::render(&score).unwrap();
    let window = &audio.left[4410..39_690];
    let cycles = window
        .windows(2)
        .filter(|w| w[0] < 0.0 && w[1] >= 0.0)
        .count();
    assert!((351..=353).contains(&cycles), "{cycles}");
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
    wav::write(
        file,
        &synth::render(&sfx::generate(sfx::Kind::Click, "0")).unwrap(),
    )
    .unwrap();
    let (second, _) = wav::create_unique(&dir, "a").unwrap();
    assert_ne!(first, second);
    assert!(std::fs::metadata(first).unwrap().len() > 44);
}
