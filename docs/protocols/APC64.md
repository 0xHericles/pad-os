# APC64 driver capabilities and validation

The first PAD / OS hardware test uses the APC64 grid in Session View while the controller is in DAW mode. The prototype models this configuration and tests it with simulated ports. Physical compatibility with macOS, CoreMIDI, and Ableton Live Lite still requires a bench test.

## Hardware modes

Akai's v1.0.0 manual describes the controller's musical behavior and how to use the Project Editor. The protocol specification maintained by esazhin distinguishes observations on a unit running firmware **1.2.1.6** from deductions based on source code. The hardware observations below apply to that firmware. Each row identifies the evidence for the capability. [Akai manual, §§ 5.1–5.8](https://cdn.inmusicbrands.com/akai/APC64/APC64%20-%20User%20Guide%20-%20v1.0.pdf) · [Community research, §§ 4–8](https://github.com/esazhin/apc64-control/blob/main/PROTOCOL-SPEC.md)

| Hardware context | Capability and evidence | Prototype coverage and remaining checks |
| --- | --- | --- |
| DAW | Community researchers observed the Akai/APC64 identity reply and entry into and exit from DAW mode. | The prototype recognizes manufacturer `0x47`, product `0x53`, and firmware. Verify identity, port selection, and return to native operation on a Mac. |
| Session | Akai describes clip launching. In the community capture, pads 0–63 sent input on MIDI channel 7. A dedicated dynamics test recorded fixed velocity 127 and no aftertouch. LED output uses Note On with a palette index and a channel that selects the LED behavior. | The prototype forwards incoming velocity and updates only LEDs that change. Verify the four corners, velocity variation, colors, and brightness levels. The community orientation test identified the bottom-left corner in Custom mode and left DAW orientation open. |
| Note / Chord | The manual describes note and chord entry. The community capture showed variable velocity and polyphonic aftertouch on the Notes port. The report describes the device as controlling the grid. | The prototype suspends grid rendering when it receives a change away from Session. Test that held notes are released and rendering resumes on return. |
| Drum | The manual describes a 4×4 grid when a drum track is selected in Note Mode. The community report identifies Drum as mode 5 based on the code the author studied. | The prototype's Drum Rack receives notes over the virtual port while the APC64 is in Session. Native Drum behavior requires its own test. |
| Step / Project | The manual describes sequencing and project management. Community researchers observed notifications when switching to these screens. | The native runtime must suspend grid rendering and preserve the musician's stored data. |
| Custom | The Project Editor configures mappings and colors. Community researchers observed events on the Custom port with velocity and aftertouch determined by the project. | The prototype has no project-editing driver. Verify which capabilities are read-only during performance. |
| Hardware Standalone | The manual describes sequencing and MIDI/CV output without Live. | The bench test must distinguish the controller's standalone operation from PAD / OS Standalone Mode, in which the runtime controls the device without Live. |

The community report observed full brightness on zero-based channel 6 and tested only part of the palette. The full table of pulse and blink channels came from third-party code. Simulator colors are approximate. The native driver profile should record each capability by mode and firmware. [Message-level evidence, § 6](https://github.com/esazhin/apc64-control/blob/main/PROTOCOL-SPEC.md)

## Initialization order

The prototype sends the drum flag (`0x1B`) and view-selection (`0x19`) commands before requesting identity. It checks the reply before entering DAW mode (`0x1C`). The unknown-firmware test verifies rejection before DAW entry. The native driver must request identity first, verify the model and firmware, and only then send commands that change device state. Test missing and mismatched identity replies on simulated ports. On hardware, check the response to an identity request sent on its own. Keep project-write and global-write commands (`0x14` and `0x18`) out of the performance output path. [Prototype initialization](../../prototype/apc64-v1/lightshow/midi_io.py) · [Prototype tests](../../prototype/apc64-v1/tests/test_hardware_mock.py)

## First hardware acceptance test

1. Record the firmware, macOS, and Live Lite versions. Use a disposable set with one sample on note 36, channel 1.
2. Confirm identity and port names. Disable the APC64 control surface in Live. Select the dedicated virtual port as the track's only input from this controller and enable Track for that port. Ableton documents control surface configuration and per-port note input separately. [Live's MIDI settings](https://help.ableton.com/hc/en-us/articles/209774205-Live-s-MIDI-Settings)
3. Press the bottom-left pad once, hold it, then release it. Verify **one wave on the physical grid, exactly one sample attack, and one matching Note Off**. Record the position, velocity, and Note On/Off pair.
4. Repeat, shutting down while holding the pad. Verify that the note is released and the ports are closed. Restore the original control surface and check clip controls and LED feedback. Record disconnection and reconnection in a separate test.

The proposed Native Mode needs a separate bench test comparing the bidirectional MIDI proxy and Remote Script adapter. Each approach must give a single process ownership of physical LED output. Report the Performance Mode result separately. Keep identifying data and raw captures out of the repository.
