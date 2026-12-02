"""Build an original eight-macro performance rack using the installed Live 12 Core Library."""

import argparse
from copy import deepcopy
import gzip
import json
import os
from pathlib import Path
import sys
import tempfile
import xml.etree.ElementTree as ET


# Each strip gets its own serial insert. The seven effects bypass at zero.
# The final output gain remains active down to silence at the bottom.
# Ranges are Live's native XML units (channel gains are linear amplitude).
EFFECTS = (
    ("Channel EQ/Low Cut", "ChannelEq", "LowShelfGain", 1, 0.18,
     {"HighpassOn": "false", "MidGain": 1, "HighShelfGain": 1, "Gain": 1}),
    ("Channel EQ/Low Cut", "ChannelEq", "HighShelfGain", 1, 0.18,
     {"HighpassOn": "false", "MidGain": 1, "LowShelfGain": 1, "Gain": 1}),
    ("Auto Pan-Tremolo/Trem Soft Eights", "AutoPan2", "Modulation_Amount", 0, 0.90,
     {"Mode": 1, "HarmonicMode": "false", "Modulation_TimeMode": 5,
      "Modulation_Sixteenth": 2, "Modulation_Phase": 0, "Modulation_Waveform": 0}),
    ("Beat Repeat/Repeight", "BeatRepeat", "Chance", 0, 1,
     {"MixType": 1, "GridChance": 0, "InstantRepeat": "false", "FilterOn": "false", "WetLevel": 1}),
    ("Delay/Clean Delay/16th Dub", "Delay", "DryWet", 0, 0.40,
     {"DelayLine_SyncL": "true", "DelayLine_SyncR": "true", "Feedback": 0.42, "Freeze": "false"}),
    ("Reverb/Hall/Medium Hall", "Reverb", "MixDirect", 0, 0.48,
     {"DecayTime": 2600, "FreezeOn": "false"}),
    ("Redux/Some Dust", "Redux2", "DryWet", 0, 0.55,
     {"BitDepth": 8, "SampleRate": 11500, "Jitter": 0.08, "QuantizerDcShift": "false"}),
    ("Utility/Wide Stereo", "StereoGain", "Gain", 0, 1,
     {"StereoWidth": 1, "Balance": 0, "BassMono": "false", "Mono": "false",
      "PhaseInvertL": "false", "PhaseInvertR": "false", "Mute": "false", "DcFilter": "false"}),
)
SCHEMA_PRESET = "Racks/Audio Effect Racks/Performance & DJ/DJ Master Channel.adg"


def require(parent, path):
    node = parent.find(path)
    if node is None:
        raise ValueError(f"Unsupported Live preset layout: missing {path} in {parent.tag}")
    return node


def set_value(parent, path, value):
    require(parent, path).set("Value", str(value))


def read_preset(core_library, relative):
    path = core_library / relative
    if not path.is_file():
        raise ValueError(f"Required Live 12 Core Library preset is missing: {path}")
    return ET.fromstring(gzip.decompress(path.read_bytes()))


def remove_assignments(device):
    for node in device.iter():
        for key in node.findall("KeyMidi"):
            node.remove(key)


def preset_reference(device_class, relative_directory):
    reference = ET.Element("AbletonDefaultPresetRef", Id="0")
    file_ref = ET.SubElement(reference, "FileRef")
    for tag, value in (
        ("RelativePathType", 5), ("RelativePath", relative_directory), ("Path", ""),
        ("Type", 2), ("LivePackName", "Core Library"), ("LivePackId", "www.ableton.com/0"),
        ("OriginalFileSize", 0), ("OriginalCrc", 0), ("SourceHint", ""),
    ):
        ET.SubElement(file_ref, tag, Value=str(value))
    ET.SubElement(reference, "DeviceId", Name=device_class)
    return reference


def fresh_reference(device, preset, device_class, relative_directory):
    # Do not inherit a designer's workstation paths or donor preset identity.
    reference = preset_reference(device_class, relative_directory)
    for node in (require(device, "LastPresetRef/Value"), require(preset, "PresetRef")):
        node.clear()
        node.append(deepcopy(reference))
    require(device, "SourceContext/Value").clear()
    set_value(device, "Annotation", "")


def map_parameter(param, macro, template, limits, low, high):
    key = deepcopy(template)
    set_value(key, "NoteOrController", macro)
    param.insert(list(param).index(require(param, "Manual")), key)
    set_value(param, limits + "/Min", low)
    set_value(param, limits + "/Max", high)


def make_device(core, serial_index, strip, key_template, schema):
    path, device_class, target, start, end, settings = EFFECTS[serial_index]
    macro_index = strip["rack_macro"] - 1
    device = read_preset(core, "Devices/Audio Effects/" + path + ".adv").find(device_class)
    if device is None:
        raise ValueError(f"Expected {device_class} in {path}.adv")
    # ADV stores a bare device; ADG stores each as an independently indexed preset.
    device.set("Id", "0")
    preset = ET.Element("AbletonDevicePreset", Id=str(serial_index))
    preset.append(deepcopy(require(schema, "OverwriteProtectionNumber")))
    ET.SubElement(preset, "Device").append(device)
    ET.SubElement(preset, "PresetRef")
    fresh_reference(device, preset, device_class, "Devices/Audio Effects/" + path.split("/")[0])
    remove_assignments(device)
    set_value(device, "UserName", strip["name"])
    for param, value in settings.items():
        set_value(device, param + "/Manual", value)
    is_output = device_class == "StereoGain"
    set_value(device, target + "/Manual", end if is_output else start)
    set_value(device, "On/Manual", "true" if is_output else "false")
    map_parameter(require(device, target), macro_index, key_template, "MidiControllerRange", start, end)
    if not is_output:
        map_parameter(require(device, "On"), macro_index, key_template, "MidiCCOnOffThresholds", 1, 127)
    return preset


def make_rack(core_library, manifest):
    strips = manifest["strips"]
    if ([s["strip"] for s in strips] != list(range(1, 9)) or
            sorted(s["rack_macro"] for s in strips) != list(range(1, 9)) or
            [s["default"] for s in strips] != [0] * 7 + [127] or
            len({s["name"] for s in strips}) != 8 or
            not all(s["name"].strip() and s["description"].strip() for s in strips) or
            not manifest["rack"].strip()):
        raise ValueError("Expected eight distinct rack macros assigned to the eight named strips")
    root = read_preset(core_library, SCHEMA_PRESET)
    group = require(root, "GroupDevicePreset")
    rack = require(group, "Device/AudioEffectGroupDevice")
    branches = require(group, "BranchPresets")
    chain = require(branches, "AudioEffectBranchPreset")
    schema = require(chain, "DevicePresets/AbletonDevicePreset")
    key_template = deepcopy(require(rack, "ChainSelector/KeyMidi"))
    if require(key_template, "Channel").get("Value") != "16":
        raise ValueError("Unsupported Live macro assignment channel")

    # Start a fresh user rack: reuse Live's serialization layout, discard every
    # original device, mapping, reference, variation, chain and selector range.
    remove_assignments(rack)
    set_value(rack, "UserName", manifest["rack"])
    set_value(rack, "ChainSelector/Manual", 0)
    set_value(rack, "LockId", 0)
    set_value(rack, "LockSeal", 0)
    set_value(rack, "NumVisibleMacroControls", 8)
    set_value(rack, "AreMacroControlsVisible", "true")
    require(rack, "MacroVariations/MacroSnapshots").clear()
    fresh_reference(rack, group, rack.tag, "Racks/Audio Effect Racks/Audio Effect Rack")
    # Live's APC64 DEVICE bank addresses an eight-macro rack in two groups
    # of four. The physical strip order and the rack's macro slots differ.
    for strip in strips:
        macro_index = strip["rack_macro"] - 1
        set_value(rack, f"MacroDisplayNames.{macro_index}", strip["name"])
        set_value(rack, f"MacroColor.{macro_index}", strip["live_color"])
        set_value(rack, f"MacroControls.{macro_index}/Manual", strip["default"])
        set_value(rack, f"MacroDefaults.{macro_index}", strip["default"])
        set_value(rack, f"MacroAnnotations.{macro_index}", strip["description"])
    branches.clear()
    branches.append(chain)
    chain.set("Id", "0")
    set_value(chain, "Name", "Performance FX")
    for tag, value in (("Min", 0), ("Max", 127), ("CrossfadeMin", 0), ("CrossfadeMax", 127)):
        set_value(chain, "BranchSelectorRange/" + tag, value)
    mixer_preset = require(chain, "MixerPreset/AbletonDevicePreset")
    mixer = require(mixer_preset, "Device/AudioBranchMixerDevice")
    fresh_reference(mixer, mixer_preset, mixer.tag, "")
    remove_assignments(mixer)
    set_value(mixer, "Volume/Manual", 1)
    set_value(mixer, "Panorama/Manual", 0)
    set_value(mixer, "Speaker/Manual", "true")

    devices = require(chain, "DevicePresets")
    devices.clear()
    for index, strip in enumerate(strips):
        devices.append(make_device(core_library, index, strip, key_template, schema))
    return root


def build(core_library, output, manifest):
    if output.suffix.lower() != ".adg":
        raise ValueError("Rack output must end in .adg")
    root = make_rack(core_library, manifest)
    data = gzip.compress(ET.tostring(root, encoding="utf-8", xml_declaration=True), mtime=0)
    with tempfile.NamedTemporaryFile(dir=output.parent, prefix=".pad-strips-", delete=False) as tmp:
        staged = Path(tmp.name)
        try:
            tmp.write(data)
            tmp.flush()
            os.fsync(tmp.fileno())
            # Publish the complete sibling file exclusively, even under simultaneous builds.
            os.link(staged, output)
        finally:
            staged.unlink(missing_ok=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    build_command = commands.add_parser("build")
    build_command.add_argument("output", type=Path)
    build_command.add_argument("--core-library", type=Path, required=True)
    args = parser.parse_args()
    try:
        build(args.core_library, args.output, json.load(sys.stdin))
    except (OSError, KeyError, TypeError, ValueError, ET.ParseError) as error:
        parser.exit(1, f"Cannot build performance rack: {error}\n")


if __name__ == "__main__":
    main()
