# APC64 Lightshow · Lumen Lab v1

This Python prototype turns pad presses into ripples of indexed color on the Akai APC64. It can also forward musical notes over a dedicated MIDI connection so Ableton Live Lite plays samples while the prototype controls the lights.

**Validation status.** The engine, browser simulator and MIDI bridge have software tests. Physical MIDI output and sample playback still need a test with an APC64 and Live Lite. The protocol implementation draws on APC64-specific Live scripts and an independent investigation using firmware 1.2.1.6. Other controllers need their own drivers.

## Try the simulator

From the repository root, run the following commands with Python 3.10 or later.

```sh
cd prototype/apc64-v1
python3 apc64_show.py
```

Open [the local simulator](http://127.0.0.1:8787) and tap a pad. Try the Ripple, Cross and Spiral effects, change the BPM and switch palettes. Press Ctrl+C to stop. The simulator uses the Python standard library and runs without a MIDI device or Live. On desktop systems, [start-simulator.sh](start-simulator.sh) and [start-simulator.bat](start-simulator.bat) start the same preview.

## MIDI routing

| Connection | What it carries |
| --- | --- |
| APC64 DAW input → prototype | Pad Note On/Off on MIDI channel 7, notes 0–63. The hardware adapter also listens for identity and pad-mode messages. |
| Prototype → APC64 DAW output | Grid LED updates, identity requests and mode commands. LED messages encode the pad in the note field, the palette index in velocity and the lighting behavior in the channel. |
| Prototype → Live virtual input | Only Note On/Off events from physical pads. Grid updates, SysEx, faders, transport, CC and clock stay out of the sample path. |
| Live → audio output | Drum Rack or Simpler plays the mapped sample through Live's configured audio output. |

In hardware mode the prototype needs sole control of the physical grid LEDs. Disable the stock APC64 control surface in Live while running it. The prototype handles pad notes and lights. Native Session View feedback, clip launching and fader mappings require the stock control surface or an independently validated integration. Set up the sample notes or map clips manually in the test set.

## Test an APC64 with Ableton Live Lite

Use a disposable Live set. The following steps describe a hardware acceptance test that still needs to be run.

1. **Configure the physical ports.** Connect the APC64 over USB and confirm that Live recognizes it. In Live’s Link, Tempo & MIDI settings, change the APC64 control surface to **None**. Disable Track, Sync and Remote on the physical APC64 inputs and outputs. Leave MPE off. This gives the lights one owner and each sample one input path.
2. **List ports.** In this prototype directory on the computer connected to the APC64, install the hardware dependencies and list the endpoints.

   ```sh
   python3 -m pip install -r requirements-hardware.txt
   python3 apc64_show.py --list-ports
   ```

   Find the first USB MIDI endpoint, the DAW port, in **both** lists. Select its exact names. Ports labeled Notes, MIDI, Custom or Port 2/3/4 serve other functions. Names vary by operating system. The prototype checks for an APC64 name and requires a matching identity reply before enabling DAW mode.
3. **Set up a dedicated note destination.** On macOS or Linux, `--midi-to virtual` asks the backend to create **APC64 Lightshow to Live**. On Windows, first create a virtual output with loopMIDI. Use a name such as **Lightshow to Live**. The prototype rejects manually selected destinations containing `APC64` to prevent routing notes back to the controller.
4. **Start hardware mode.** Replace both physical port names in these examples with the names from step 2. The `--ack-live-surface-off` flag confirms that you have disabled the native surface. The prototype queries identity before entering DAW mode, but it sends the drum flag and Session View commands before that query. See the [technical notes](TECHNICAL_NOTES.md).

   **macOS or Linux**

   ```sh
   python3 apc64_show.py --hardware \
     --in-port 'APC64 DAW' --out-port 'APC64 DAW' \
     --midi-to virtual --ack-live-surface-off
   ```

   **Windows PowerShell**

   ```powershell
   python apc64_show.py --hardware `
     --in-port "APC64" --out-port "APC64" `
     --midi-to "Lightshow to Live" --ack-live-surface-off
   ```

5. **Route the virtual input in Live.** Turn on **Track** for the virtual input and leave Remote and MPE off. Restart Live with the prototype running if the new port is missing. Set a MIDI track’s input to the dedicated virtual port. Choose **Monitor In**, or choose **Auto** and arm the track. Load Drum Rack or Simpler. Map one sample to MIDI note 36 on channel 1. With the default settings, the 64 pads map to notes 36–99. [Full pad map](pad-map.csv)
6. **Check one physical pad.** Press, hold and release the bottom-left pad. Look for one wave on the APC64, one event in the preview, one sample attack in Live and a corresponding Note Off. Confirm that holding the pad causes no retrigger. Then try four widely spaced pads and hold two at once. Press Ctrl+C and verify that held notes release and the grid clears. Re-enable the APC64 control surface with the correct physical input and output, and check native clip and LED feedback.

### Existing sample mappings

The default mapping sends pad 0 as note 36 and pad 63 as note 99, both on MIDI channel 1. Use `--raw-notes` to preserve physical notes 0–63 on channel 7. To change the mapping for a Drum Rack, specify a base note and channel, for example `--base-note 24 --note-channel 2`. Release held notes before changing the routing.

### Firmware and recovery

The independent hardware investigation used APC64 firmware **1.2.1.6**. The prototype rejects other firmware by default. Its `--allow-unknown-firmware` option enables experimental testing after an independent compatibility check. Consult Akai for firmware information.

On normal shutdown, the prototype attempts to release notes, clear the grid and exit DAW mode. If the controller remains in DAW mode after an abrupt exit, close the show and Live, reconnect the USB cable and then restore the native surface in Live. The prototype only uses transient hardware commands. Its SysEx allowlist excludes project writes (`0x14`) and global settings writes (`0x18`). It does not edit Live sets, install instruments, change the firmware or configure the audio interface.

### Current limits

- BPM is manual. The controller determines the cadence of the native background pulse, which uses behavior channel 10 (zero-based).
- The browser approximates the LED colors. Physical grid output uses palette indices 0–127, and individual hues depend on the device palette and firmware.
- The prototype routes pads in Session View in DAW mode. A reported switch away from Session suspends grid rendering and releases held notes. Note, Custom and Step use different routing or grid ownership.
- Virtual MIDI output on macOS or Linux depends on the local CoreMIDI or ALSA backend. Windows needs an existing virtual endpoint.
- Combining native Live feedback and reactive lights needs a separate integration that coordinates physical LED ownership. That workflow remains experimental.

## Automated tests

From this directory, run

```sh
python3 -m unittest discover -s tests -v
```

The suite checks the software model of grid orientation, channels, LED frames, identity, allowed SysEx commands, waves and note routing. The MIDI tests use simulated ports.

## Source files

| File | Purpose |
| --- | --- |
| `apc64_show.py` | Prototype CLI entry point |
| `lightshow/engine.py` | Reactive effects, palettes and pulses |
| `lightshow/protocol.py` | APC64 wire format and SysEx allowlist |
| `lightshow/midi_io.py` | Physical device and virtual MIDI output |
| `lightshow/bridge.py` | Note On/Off filter and held-note tracking |
| `lightshow/server.py` | Loopback preview server and API |
| `web/index.html` | Interactive visual preview |
| [pad-map.csv](pad-map.csv) | Default mappings for the 8×8 grid |
| `tests/` | Automated tests |
| [Technical notes](TECHNICAL_NOTES.md) | Protocol evidence, compatibility and design decisions |

## Sources

- Official hardware setup and configuration. [Akai APC64 User Guide v1.0, §§ 2.0, 5.6 and 5.7](https://cdn.inmusicbrands.com/akai/APC64/APC64%20-%20User%20Guide%20-%20v1.0.pdf) · [Akai Pro APC64 FAQ](https://support.akaipro.com/en/support/solutions/articles/69000844959-akai-pro-apc-64-frequently-asked-questions)
- Ableton’s guidance on installing scripts. [Third-party Remote Scripts](https://help.ableton.com/hc/en-us/articles/209072009-Installing-third-party-remote-scripts)
- APC64 mappings in an unofficial mirror and an independent protocol investigation. [Live 12 APC64 scripts](https://github.com/gluon/AbletonLive12_MIDIRemoteScripts/tree/main/APC64) · [APC64 protocol observations on firmware 1.2.1.6](https://github.com/esazhin/apc64-control/blob/main/PROTOCOL-SPEC.md)

Independent project, unaffiliated with Akai or Ableton. Prototype documentation reviewed December 1, 2026.
