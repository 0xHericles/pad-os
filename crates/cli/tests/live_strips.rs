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
    let native_bank = [1, 2, 5, 6, 3, 4, 7, 8];
    for (index, mapping) in mappings.iter().enumerate() {
        assert_eq!(mapping["strip"], index + 1);
        assert_eq!(mapping["rack_macro"], native_bank[index]);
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
fn generated_rack_matches_the_physical_device_bank_and_starts_at_unity() {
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
# An eight-visible-macro DEVICE bank on the APC64 does not use sequential slots.
native_bank = (0, 1, 4, 5, 2, 3, 6, 7)
colors = (41, 41, 41, 55, 27, 27, 69, 69)
names = ('Bass Cut', 'Treble Cut', 'Pulse', 'Stutter', 'Dub Echo', 'Space', 'Grit', 'Volume')
targets = ('LowShelfGain', 'HighShelfGain', 'Modulation_Amount', 'Chance',
           'DryWet', 'MixDirect', 'DryWet', 'Gain')
devices = preset.findall('BranchPresets/AudioEffectBranchPreset/DevicePresets/AbletonDevicePreset/Device/*')
assert tuple(d.find('UserName').get('Value') for d in devices) == names
assert int(rack.find('NumVisibleMacroControls').get('Value')) == 8
for i, slot in enumerate(native_bank):
    default = 127 if i == 7 else 0
    assert rack.find(f'MacroDisplayNames.{slot}').get('Value') == names[i]
    assert int(rack.find(f'MacroColor.{slot}').get('Value')) == colors[i]
    assert float(rack.find(f'MacroDefaults.{slot}').get('Value')) == default
    assert float(rack.find(f'MacroControls.{slot}/Manual').get('Value')) == default
    key = devices[i].find(targets[i] + '/KeyMidi')
    assert key.find('NoteOrController').get('Value') == str(slot)
    assert key.find('Channel').get('Value') == '16'
    expected = [key]
    if i < 7:
        gate = devices[i].find('On/KeyMidi')
        assert gate.find('NoteOrController').get('Value') == str(slot)
        assert gate.find('Channel').get('Value') == '16'
        expected.append(gate)
    assert set(devices[i].iter('KeyMidi')) == set(expected)
volume = devices[-1]
assert volume.tag == 'StereoGain'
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
