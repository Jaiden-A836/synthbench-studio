//! Exercise the public CLI through the final quantized, stereo files.
use std::fs;
use std::path::Path;
use std::process::Command;

use synthbench_studio::RATE;

fn generate(args: &[&str]) -> Vec<Vec<i16>> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("loops-{}", std::process::id()));
    let result = Command::new(env!("CARGO_BIN_EXE_synthbench-studio"))
        .args(args)
        .args(if args[0] == "render" {
            &[][..]
        } else {
            &["--seed", "switch"][..]
        })
        .args(["--quality", "medium", "--loop-set", "3", "--dir"])
        .arg(&dir)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let stdout = String::from_utf8(result.stdout).unwrap();
    let folder = Path::new(stdout.trim().split_once("loops to ").unwrap().1);
    assert!(folder.starts_with(&dir));
    assert_eq!(fs::read_dir(folder).unwrap().count(), 3);
    (1..=3)
        .map(|index| {
            let reader =
                hound::WavReader::open(folder.join(format!("loop-{index:02}.wav"))).unwrap();
            assert_eq!(reader.spec().sample_rate, RATE);
            assert_eq!(reader.spec().channels, 2);
            reader
                .into_samples::<i16>()
                .collect::<Result<_, _>>()
                .unwrap()
        })
        .collect()
}

fn verify(clips: &[Vec<i16>]) {
    let n = clips[0].len();
    for (a, end) in clips.iter().enumerate() {
        assert_eq!(end.len(), n);
        assert!(end.iter().any(|v| v.unsigned_abs() > 500));
        for (b, start) in clips.iter().enumerate() {
            if a != b {
                let changed = end
                    .iter()
                    .zip(start)
                    .filter(|(l, r)| l.abs_diff(**r) > 32)
                    .count();
                assert!(changed > n / 100, "{a} and {b} have identical interiors");
            }
            // Every ordered join, including repeats, carries the same stereo
            // waveform through the transition, to the last dithered bit.
            assert_eq!(&end[n - 64..], &clips[0][n - 64..]);
            assert_eq!(&start[..64], &clips[0][..64]);
            for ch in 0..2 {
                let step = end[n - 2 + ch].abs_diff(start[ch]);
                let max_step = end.windows(3).map(|s| s[0].abs_diff(s[2])).max().unwrap();
                assert!(step <= max_step, "outlier at join {a} -> {b}: {step}");
            }
        }
    }
}

#[test]
fn scene_keeps_exact_duration_and_repeats_by_seed() {
    let args = ["ambience", "rain", "--seconds", "1.25"];
    let clips = generate(&args);
    verify(&clips);
    assert_eq!(clips[0].len(), RATE as usize * 5 / 4 * 2);
    assert!(clips[0][..512].iter().any(|v| v.unsigned_abs() > 64));
    assert_eq!(generate(&args), clips);
}

#[test]
fn music_wraps_tails_at_the_written_bar() {
    let clips = generate(&["music", "lofi", "--bars", "1", "--bpm", "120"]);
    verify(&clips);
    assert_eq!(clips[0].len(), RATE as usize * 2 * 2);
}

#[test]
fn effects_share_a_cycle_and_attack() {
    verify(&generate(&["sfx", "coin"]));
}

#[test]
fn edited_score_counts_repeats_and_reserves_the_overlap() {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("loop-score.json");
    fs::write(
        &path,
        r#"{"bpm":120,"loop_fade":0.25,"tracks":[{"notes":"C4:1 E4:1","repeat":2}]}"#,
    )
    .unwrap();
    let clips = generate(&["render", path.to_str().unwrap()]);
    verify(&clips);
    assert_eq!(clips[0].len(), RATE as usize * 7 / 4 * 2);
}

#[test]
fn rejects_invalid_counts_and_single_file_options() {
    for args in [
        vec!["--loop-set", "1"],
        vec!["--loop-set", "33"],
        vec!["--loop-set", "2", "--out", "bad.wav"],
        vec!["--loop-set", "2", "--count", "2"],
    ] {
        let result = Command::new(env!("CARGO_BIN_EXE_synthbench-studio"))
            .args(["sfx", "coin"])
            .args(args)
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(2));
    }
}
