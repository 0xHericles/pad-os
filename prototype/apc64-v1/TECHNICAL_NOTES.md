# APC64 and Ableton technical notes

## Protocol evidence

The Akai guide documents user-facing features. The Live script mirror describes one implementation. The independent hardware investigation distinguishes observations on firmware **1.2.1.6** from behavior inferred from code. The prototype has software tests. Physical validation by this project is pending.

| Property | Evidence | Prototype behavior |
| --- | --- | --- |
| Device identity | The Live script lists USB vendor `0x09E8` and product `0x0053`. The community protocol describes the MIDI identity reply. | Requires MIDI manufacturer `0x47` (Akai), product `0x53` and a recognized response before enabling DAW mode. |
| 8×8 DAW grid | The Live elements use reversed row order. The community capture confirms pad numbering 0–63 and records the bottom-left origin in Custom mode. The DAW-mode orientation still needs a physical check. | `pad_xy` and `xy_pad` model pad 0 in the bottom-left corner. |
| DAW pad input | Both the script and the community investigation describe Note On/Off on MIDI channel 7 (zero-based 6). | The bridge forwards grid pads only. Other channels, buttons, CC, SysEx, faders and transport messages do not enter the note path. |
| Grid LED output | The Live MIDI and color definitions and the community investigation describe Note On with the pad in the note field, the palette index in velocity and the behavior in the channel. | The renderer sends only changed pad states to the physical output. |
| LED brightness and timing | The community hardware test observed full brightness on behavior channel 6 (zero-based). Other brightness levels, pulse and blink assignments are documented from code. | The engine uses brightness channels in the 0–6 range and channel 10 for the native background pulse. Channel 14 is a blink behavior. Verify the levels and timing on the device. |
| Palette indices | The Live color definitions include red 5, amber 9, yellow 13, green 21, blue 45 and white 3. | The preview approximates the colors in hexadecimal RGB. |
| Akai SysEx | The community specification gives the framing `F0 47 00 53 cmd len_hi len_lo data... F7`, DAW command `0x1C` and pad-mode command `0x19`. | The allowlist contains `0x19`, `0x1B` and `0x1C`. The prototype also sends the universal identity request (`0x7E`). |
| Custom Mode | The Akai guide (§ 5.7) and FAQ describe the Project Editor’s pad color and note settings. | Users can configure static pad colors in the editor. Reactive waves use the Session grid. |
| Stock Live integration | The mirrored Live 12 APC64 script uses `ableton.v3` and maps pads to clip launching. | The prototype leaves the stock script installed and does not redistribute it. |
| Third-party Remote Scripts | Ableton documents Python 3 for scripts in Live 11 and later and the user’s Remote Scripts directory in the User Library. | A future adapter would need validation against the specific Live version and a way to keep clip feedback in sync. |

## Native Live integration

The stock APC64 script manages Session, Overview, Note, Drum, Step and Custom modes, automatic track arming, selection, pad feedback, faders and the display. Replacing the script affects more than the grid. A native integration must handle bank and mode transitions and restore current clip colors when a visual overlay ends.

The prototype keeps one owner for the physical DAW port and provides a separate virtual output for sample notes. Users can return to the stock surface after stopping the application. In this mode they configure sample or clip mappings explicitly. Native faders and clip launching require separate validation. A future integration could use a bidirectional MIDI proxy or a Remote Script adapter to compose Live’s feedback and the show before updating the physical grid.

## Messages used by the prototype

The first byte in the examples below is hexadecimal. Pad, velocity and palette values in the three-byte note examples are decimal.

| Direction | Bytes | Meaning |
| --- | --- | --- |
| DAW input | `0x96, pad, velocity` | Pad 0–63 pressed on channel 7, velocity 1–127. |
| DAW input | `0x86, pad, velocity` or `0x96, pad, 0` | Pad released. |
| DAW output | `0x96, pad, 45` | Full-brightness blue from palette index 45. |
| DAW output | `0x9A, pad, 5` | Native red pulse from palette index 5. |
| DAW output | `0x90, pad, 0` | Grid LED off. |
| SysEx output (hex) | `F0 7E 7F 06 01 F7` | Request device identity. |
| SysEx output (hex) | `F0 47 00 53 1C 00 01 01 F7` | Enter DAW mode. |
| SysEx output (hex) | `F0 47 00 53 1C 00 01 00 F7` | Exit DAW mode. |
| SysEx output (hex) | `F0 47 00 53 19 00 01 00 F7` | Select Session View. |

Behavior channels 0, 6 and 10 in code correspond to MIDI channels 1, 7 and 11. The channel on the physical LED output selects a lighting behavior. The configurable channel on the virtual note output determines where Live receives musical notes.

## Hardware lifecycle

- With `--hardware`, the prototype clears the drum flag and requests Session View **before** checking identity. It verifies the reply and firmware before issuing the DAW-on command. A production driver must verify identity before any mode change.
- The performance code has no commands for writing projects (`0x14`) or global settings (`0x18`). It does not access audio, plug-ins or personal files.
- The renderer writes only the 64 grid LEDs. On a reported switch away from Session, it suspends rendering and releases held notes.
- Normal shutdown attempts to release notes, clear the grid and exit DAW mode. Abrupt process termination or a disconnected cable can prevent cleanup. If the device remains in DAW mode, close the show and Live, reconnect USB and restore the native surface in Live.

## Sources

- Hardware features, setup and Project Editor. [Akai APC64 User Guide v1.0](https://cdn.inmusicbrands.com/akai/APC64/APC64%20-%20User%20Guide%20-%20v1.0.pdf) · [Akai Pro APC64 FAQ](https://support.akaipro.com/en/support/solutions/articles/69000844959-akai-pro-apc-64-frequently-asked-questions)
- APC64 script implementation in an unofficial Live 12 mirror. [APC64 directory](https://github.com/gluon/AbletonLive12_MIDIRemoteScripts/tree/main/APC64) · [MIDI definitions](https://github.com/gluon/AbletonLive12_MIDIRemoteScripts/blob/main/APC64/midi.py) · [Control elements](https://github.com/gluon/AbletonLive12_MIDIRemoteScripts/blob/main/APC64/elements.py) · [Palette](https://github.com/gluon/AbletonLive12_MIDIRemoteScripts/blob/main/APC64/colors.py) · [Mappings](https://github.com/gluon/AbletonLive12_MIDIRemoteScripts/blob/main/APC64/mappings.py)
- Hardware observations and protocol notes. [esazhin’s APC64 investigation, firmware 1.2.1.6](https://github.com/esazhin/apc64-control/blob/main/PROTOCOL-SPEC.md)
- Remote Script installation and compatibility. [Ableton’s installation guide](https://help.ableton.com/hc/en-us/articles/209072009-Installing-third-party-remote-scripts)
