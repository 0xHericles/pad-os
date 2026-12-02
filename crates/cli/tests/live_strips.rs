use serde_json::Value;
use std::fs;
use std::process::{Command, Output};

fn strips(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_pad"))
        .current_dir(std::env::temp_dir())
        .args(["live", "strips"])
        .args(args)
        .output()
        .expect("run the offline CLI")
}

#[test]
fn native_listing_explains_all_eight_controls_without_live_or_python() {
    let result = Command::new(env!("CARGO_BIN_EXE_pad"))
        .env("PATH", "")
        .args(["live", "strips", "--json"])
        .output()
        .unwrap();
    assert!(result.status.success());
    let manifest: Value = serde_json::from_slice(&result.stdout).unwrap();
    let mappings = manifest["strips"].as_array().unwrap();
    assert_eq!(mappings.len(), 8);
    let text = strips(&[]);
    assert!(text.status.success());
    let text = String::from_utf8(text.stdout).unwrap();
    assert!(text.contains(manifest["rack"].as_str().unwrap()));
    for (index, mapping) in mappings.iter().enumerate() {
        assert_eq!(mapping["strip"], index + 1);
        assert_eq!(mapping["default"], if index == 7 { 127 } else { 0 });
        assert!(text.contains(mapping["name"].as_str().unwrap()));
        assert!(!mapping["description"].as_str().unwrap().is_empty());
    }
    assert_eq!(mappings[7]["name"], "Volume");
}

#[test]
fn invalid_builds_do_not_touch_the_destination() {
    let dir = std::env::temp_dir().join(format!("pad-strips-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let output = dir.join("my-performance.adg");
    let output_path = output.to_str().unwrap();
    let core = dir.to_str().unwrap();
    fs::write(&output, b"existing rack").unwrap();
    let exists = strips(&["build", output_path, "--core-library", core]);
    assert!(!exists.status.success());
    assert!(String::from_utf8_lossy(&exists.stderr).contains("already exists"));
    assert_eq!(fs::read(&output).unwrap(), b"existing rack");
    fs::remove_file(&output).unwrap();
    let missing_samples = strips(&["build", "--core-library", core, output_path]);
    assert!(!missing_samples.status.success());
    assert!(!output.exists());
    assert!(!strips(&["build", core]).status.success());
    assert!(!strips(&["build", "--core-library", core]).status.success());
    assert!(strips(&["build", "--help"]).status.success());
    assert!(fs::read_dir(&dir).unwrap().next().is_none());
    fs::remove_dir(&dir).unwrap();
}

#[test]
#[ignore = "requires an installed Live 12 Core Library; set PAD_OS_TEST_CORE_LIBRARY"]
fn generated_rack_starts_at_unity_and_maps_volume_from_silence_to_unity() {
    let core = std::env::var("PAD_OS_TEST_CORE_LIBRARY").expect("set PAD_OS_TEST_CORE_LIBRARY");
    let dir = std::env::temp_dir().join(format!("pad-strips-volume-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let rack = dir.join("Volume.adg");
    let result = strips(&["build", rack.to_str().unwrap(), "--core-library", &core]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let check = r#"
import gzip, sys, xml.etree.ElementTree as ET
with gzip.open(sys.argv[1]) as file:
    preset = ET.parse(file).getroot().find('GroupDevicePreset')
rack = preset.find('Device/AudioEffectGroupDevice')
defaults = [0]*7 + [127]
for i, value in enumerate(defaults):
    assert float(rack.find(f'MacroDefaults.{i}').get('Value')) == value
    assert float(rack.find(f'MacroControls.{i}/Manual').get('Value')) == value
assert rack.find('MacroDisplayNames.7').get('Value') == 'Volume'
volume = preset.find('.//DevicePresets/AbletonDevicePreset/Device/StereoGain')
assert volume.find('On/Manual').get('Value') == 'true'
assert volume.find('On/KeyMidi') is None
gain = volume.find('Gain')
assert float(gain.find('Manual').get('Value')) == 1
assert float(gain.find('MidiControllerRange/Min').get('Value')) == 0
assert float(gain.find('MidiControllerRange/Max').get('Value')) == 1
assignments = [key for key in preset.iter('KeyMidi')
               if key.find('NoteOrController').get('Value') == '7'
               and key.find('Channel').get('Value') == '16']
assert assignments == [gain.find('KeyMidi')]
"#;
    let checked = Command::new("python3")
        .args(["-I", "-c", check])
        .arg(&rack)
        .status()
        .unwrap();
    fs::remove_dir_all(dir).unwrap();
    assert!(checked.success());
}
