use serde_json::Value;
use std::process::{Command, Output};

fn pad(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_pad"))
        .current_dir(std::env::temp_dir())
        .arg("live")
        .args(args)
        .output()
        .expect("run the CLI outside its checkout")
}

fn json(args: &[&str]) -> Value {
    let result = pad(args);
    assert!(
        result.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    serde_json::from_slice(&result.stdout).expect("one JSON document")
}

#[test]
fn every_bundled_cue_has_a_playable_duration_and_true_shadows() {
    let catalog = json(&["cues", "--json"]);
    let cues = catalog.as_array().unwrap();
    assert_eq!(cues.len(), 13);
    for cue in cues {
        let id = cue["id"].as_str().unwrap();
        let duration = cue["duration_beats"].as_f64().unwrap();
        let beat = duration * 0.4;
        let frame = json(&["preview", id, "--beat", &beat.to_string(), "--json"]);
        let pads = frame["pads"].as_array().unwrap();
        assert_eq!(pads.len(), 64, "{id}");
        assert!((frame["beat"].as_f64().unwrap() - beat).abs() < 1e-10);
        assert_eq!(frame["playing"], true, "{id}");
        assert!(pads.iter().any(|cell| cell["state"] == "light"), "{id}");
        assert!(pads.iter().any(|cell| cell["state"] == "off"), "{id}");
        for (pad, cell) in pads.iter().enumerate() {
            assert_eq!(cell["pad"], pad);
            match cell["state"].as_str().unwrap() {
                "native" => assert!(cell["midi"].is_null()),
                "off" => assert_eq!(cell["midi"], serde_json::json!([0x90, pad, 0])),
                "light" | "source" => assert_eq!(cell["midi"][1], pad),
                state => panic!("unknown pad state: {state}"),
            }
        }
        let visible = cue["scene"].as_u64().unwrap() <= 8;
        assert_eq!(
            pads.iter().filter(|cell| cell["state"] == "source").count(),
            usize::from(visible)
        );
        assert_eq!(frame["source_pad"].is_number(), visible);
    }
}

#[test]
fn preview_supports_aliases_tempo_and_restoring_the_idle_frame() {
    let id = json(&["preview", "a2", "--beat", "3.5", "--bpm", "120", "--json"]);
    let title = json(&["preview", "Arpejo longo", "--beat", "3.5", "--json"]);
    assert_eq!(id["pads"], title["pads"]);
    assert_eq!(id["cue"], "A2");
    assert_eq!(id["source_pad"], 34);
    assert_eq!(id["elapsed_seconds"], 1.75);
    let idle = json(&["preview", "A2 · Arpejo longo", "--beat", "7", "--json"]);
    assert_eq!(idle["playing"], false);
    assert!(idle["pads"]
        .as_array()
        .unwrap()
        .iter()
        .all(|pad| pad["state"] == "native" && pad["midi"].is_null()));

    let output = pad(&["preview", "A2"]);
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success());
    assert!(text.contains("0.00 / 7 beats"));
    assert!(!text.contains('\u{1b}'));
}

#[test]
fn bad_preview_arguments_exit_with_errors() {
    for args in [
        vec!["preview"],
        vec!["preview", "not-a-cue"],
        vec!["preview", "A2", "--beat", "7.01"],
        vec!["preview", "A2", "--beat", "-1"],
        vec!["preview", "A2", "--bpm", "0"],
        vec!["preview", "A2", "--bpm", "NaN"],
        vec!["preview", "A2", "--json", "--json"],
        vec!["cues", "V"],
    ] {
        assert!(!pad(&args).status.success(), "{args:?}");
    }
}
