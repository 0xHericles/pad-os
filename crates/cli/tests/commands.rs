use std::process::{Command, Output};

fn pad(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_pad"))
        .args(args)
        .output()
        .expect("start pad")
}

fn successful(args: &[&str]) -> String {
    let out = pad(args);
    assert!(
        out.status.success(),
        "{:?}: {}",
        args,
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn simulator_routes_one_press_and_release_deterministically() {
    let args = [
        "simulate",
        "--pad",
        "2",
        "--hold-ms",
        "1800",
        "--velocity",
        "75",
    ];
    let text = successful(&args);
    assert_eq!(successful(&args), text);
    assert!(
        text.contains("DAW note_on channel=1 note=38 velocity=75"),
        "{text}"
    );
    assert!(
        text.contains("DAW note_off channel=1 note=38 velocity=0"),
        "{text}"
    );
    assert_eq!(
        text.lines().filter(|line| line.starts_with("DAW ")).count(),
        2
    );
    assert!(text.contains("Waves triggered: 1"));
    assert!(text.contains("held notes: 0"));
    assert_eq!(
        text.lines()
            .filter(|line| line.len() == 8 && line.chars().all(|ch| ".:+*#".contains(ch)))
            .count(),
        8
    );
    assert!(text
        .lines()
        .any(|line| line.len() == 8 && line.contains([':', '+', '*', '#'])));
}

#[test]
fn hardware_opt_in_is_checked_before_opening_ports() {
    for (args, missing) in [
        (vec!["run"], "--hardware"),
        (vec!["run", "--hardware"], "--ack-live-surface-off"),
        (
            vec!["run", "--hardware", "--ack-live-surface-off"],
            "--in-port",
        ),
    ] {
        let result = pad(&args);
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains(missing));
    }
}

#[test]
fn invalid_or_duplicate_flags_fail() {
    for args in [
        vec!["simulate", "--pad", "64"],
        vec!["simulate", "--pad", "0", "--pad", "1"],
        vec!["simulate", "--velocity", "0"],
        vec!["simulate", "--hold-ms", "abc"],
        vec!["simulate", "--pad"],
        vec!["simulate", "--unknown"],
        vec!["run", "--hardware=false"],
    ] {
        assert!(!pad(&args).status.success(), "{args:?}");
    }
}

#[test]
fn doctor_and_builtin_pack_work_without_hardware() {
    assert!(successful(&["doctor", "--json"]).contains(r#""hardware_validation":"pending""#));
    let demo = successful(&["play", "aurora"]);
    assert!(demo.contains("no physical MIDI or audio"));
    assert!(demo.contains("Waves triggered: 1"));
}

#[test]
fn doctor_reports_all_modes_without_probing_hardware() {
    let json = successful(&["doctor", "--json"]);
    let text = successful(&["doctor"]);
    assert!(json.contains(r#""ports_probed":false"#));
    assert!(json.contains(r#""simulator":"available","standalone":"unavailable""#));
    assert!(text.contains("Simulator: available"));
    assert!(text.contains("Standalone: unavailable"));
    assert!(text.contains("doctor did not probe devices"));
    if cfg!(target_os = "macos") {
        assert!(json.contains(r#""native":"live_hosted""#));
        assert!(text.contains("pad live status"));
        assert!(json.contains(r#""performance":"bench_only""#));
        assert!(json.contains(r#""port_enumeration":"available_via_pad_ports""#));
        assert!(text.contains("Performance: macOS bench only"));
    } else {
        assert!(json.contains(r#""native":"unavailable""#));
        assert!(text.contains("Native: unavailable"));
        assert!(json.contains(r#""performance":"unsupported_platform""#));
        assert!(json.contains(r#""port_enumeration":"unsupported_platform""#));
        assert!(text.contains("Performance: unsupported"));
    }
}

#[test]
fn create_validate_and_install_a_performance() {
    let dir = std::env::temp_dir().join(format!("pad-cli-workflow-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let show = dir.join("show.json");
    let pack = dir.join("export.padpack");
    let lib = dir.join("library");
    let (file, archive, library) = (
        show.to_str().unwrap(),
        pack.to_str().unwrap(),
        lib.to_str().unwrap(),
    );
    successful(&["init", file]);
    assert!(!pad(&["init", file]).status.success());
    successful(&["validate", file]);
    successful(&["simulate", file]);
    successful(&["pack", "create", file, archive]);
    successful(&["pack", "validate", archive]);
    successful(&["install-pack", archive, "--directory", library]);
    assert_eq!(std::fs::read_dir(&lib).unwrap().count(), 1);
    successful(&["play", archive]);
    std::fs::remove_dir_all(dir).unwrap();
}
