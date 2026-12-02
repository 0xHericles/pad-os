# Clip lightshows from the CLI

`pad live` ships with the Flower choreography. You can audition its 13 Session cues in the terminal, install the APC64 surfaces on a Mac, and check which copies Ableton will load. The set and its audio belong to the musician.

## Preview a cue

```sh
pad live cues
pad live preview A2
pad live preview V --beat 12 --json
```

In an interactive terminal the preview follows the cue at the Flower set's default 126 BPM. Use `--bpm` to change the preview tempo or `--beat` to inspect a single position. Redirection and `--json` produce a single frame. Preview uses Python 3 from your PATH and runs the same choreography code as the Live adapter. You can use it with Live closed and the APC64 unplugged.

Each cue combines a colored figure with moving areas of darkness. The arpeggio runs a dark stripe beside its rising diagonals. The fill rotates dark gaps between the spiral arms. An extinguished pad still launches its clip. If clips overlap, colored figures take priority over shadows. Queued launches and recording indicators keep their native feedback.

## Install on the performance Mac

```sh
pad live install
pad live status
```

The installer uses Live's configured User Library. To select a different existing library, pass `--user-library "/path/to/User Library"` to either command. Installation is repeatable. When a surface changes, the installer backs up the previous copy. Status compares the installed files with the embedded versions and returns a nonzero exit code for a missing or modified surface. Use `pad live status --json` in scripts.

After the first install or an update, save the set and restart Live. In **Settings → Tempo & MIDI**, configure the following surfaces once.

| Control surface | Input | Output |
| --- | --- | --- |
| `Flower_APC64` | APC64 DAW | APC64 DAW |
| `Flower_IAC` | None | IAC Driver (PAD OS) |

Use the existing APC64 surface slot for `Flower_APC64`. For Note Mode, enable Track on the input of the dedicated **PAD OS** IAC bus and select this input on the **Note Grid** track, channel 1. In MIDI Ports, leave Track, Remote and Sync disabled on the IAC output. The `Flower_IAC` control surface uses its assigned output directly.

Open the Flower set. Press **Session View** and launch **A2 · Arpejo longo** (fourth row from the top, third column) or **V · Virada + impacto** (same row, sixth column). The lightshow starts on the quantized launch, follows the actual clip position and restores Live's latest pad colors when playback stops. For the 64 individual cuts, arm and select **Note Grid**, then press **Note Mode**. The included profile recognizes the **Flower · Aurora 8×8** Drum Rack on that track.

You can close the terminal throughout the performance. Live owns the APC64 ports. The separate `pad run --hardware` bench acquires those ports directly and should be stopped before using this integration.

## Play the eight touch strips

```sh
pad live strips
pad live strips build "PAD OS Performance FX.adg"
```

The CLI builds a Live 12 Audio Effect Rack from native effects in your local Core Library. Use `--core-library DIR` to select the library explicitly. Drop the rack on **Main** to process both Session clips and Note Grid cuts. Right-click its title bar and enable **Lock to Control Surface (Flower APC64)**. Select **Note Grid** again and press **DEVICE** on the controller. The rack can stay locked while you change tracks and switch pad pages. The lock can be checked in the same menu whenever you reopen the set.

| APC64 strip | Live macro slot | Control | How to play it |
| --- | --- | --- | --- |
| 1 | 1 | Bass Cut | Pull bass out of the build, then bring it back on the downbeat. |
| 2 | 2 | Treble Cut | Soften the top end before opening the mix back up. |
| 3 | 5 | Pulse | Introduce eighth-note tremolo. |
| 4 | 6 | Stutter | Increase the chance of a tempo-synced repeat during a fill. |
| 5 | 3 | Dub Echo | Add synchronized delay taps. The wet signal tops out at 40%. |
| 6 | 4 | Space | Open a 2.6-second reverb tail. |
| 7 | 7 | Grit | Blend in an 8-bit, downsampled texture. |
| 8 | 8 | Volume | Slide up to increase the full mix. The bottom is silent and the top is unity gain (0 dB). |

The first seven strips start at zero and Volume starts at the top. **VOLUME** and **PAN** still address the tracks in the current bank. In the prepared Flower set, **SEND** cycles between the Atmosfera reverb and Dub Echo delay, and **CHANNEL STRIP** groups level, pan and sends for the selected track. **OFF** disables the strips. Hardware **CUSTOM** uses its own saved layout.

## Verification

The CLI workflow can be exercised against a temporary User Library. The host regression suite covers overlapping cues, quantized launches, explicit LED-off messages, restoration, Note Mode routing and gates.

With an APC64 connected to Live Lite 12.4.16 on macOS, the peak number of previously lit pads held dark in a frame was 16 during A2 and 21 during V. Both cues reached the end of playback and sent native color restoration messages. The controller's Shift + Track Select quantization shortcuts were also confirmed in Live.
