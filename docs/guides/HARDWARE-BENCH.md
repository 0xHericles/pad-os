# APC64 hardware bench · macOS and Ableton Live Lite

This is an opt-in test of the native driver with firmware **1.2.1.6**. The simulator tests use fake ports. Physical discovery, pad orientation, live latency, firmware responses and clip/sample behavior still require a bench run. Record the macOS, Live Lite and firmware versions with the result. Omit device serials and personal sets. [APC64 protocol evidence](../protocols/APC64.md)

## Set up a single input path

1. In Audio MIDI Setup, open MIDI Studio, bring the IAC Driver online and add a dedicated bus, for example **PAD OS**. Run `pad doctor` and `pad devices` to see which backend and exact endpoint names the current binary exposes. The current macOS driver accepts an existing destination whose display name begins with `IAC `. It expects physical names identifying APC64 and its DAW port (or just `APC64`).
2. In a disposable Live set, record the existing APC64 surface and physical port settings so you can restore them. Set the APC64 control surface to **None**, leaving its physical input and output selected to suppress automatic connection. Turn off Track, Sync and Remote for its physical ports. Close other applications that may draw the grid. The PAD / OS session lock serializes native PAD / OS instances in the same macOS account. CoreMIDI also permits other clients to connect.
3. For a **Drum Rack or Simpler sample**, set **Track On** on the IAC input in Live. On the track, choose that input only and use Monitor In, or Monitor Auto with arm enabled. Leave Remote off for this test. Map one sample to note 36 on channel 1 (the default show mapping). Use an instrument that audibly releases on Note Off, or inspect the recorded note duration. For a **MIDI-mapped clip** in a separate test, enable Remote on the IAC input and assign the clip with Live’s MIDI Map mode. Keep the instrument track disarmed or its input disabled when isolating the clip test. Leave the IAC output disabled in Live to prevent feedback. [Ableton’s MIDI settings guide](https://help.ableton.com/hc/en-us/articles/209774205-Live-s-MIDI-Settings)

## Press, hold, release and restore

Start from a built CLI. Replace each illustrative name with the exact endpoint from `pad devices`.

```sh
pad run --hardware --ack-live-surface-off \
  --in-port "APC64 DAW" --out-port "APC64 DAW" \
  --midi-to "IAC Driver PAD OS"
```

- Startup issues a universal identity request. The driver admits only the supported APC64 identity and firmware before sending DAW-on and requesting Session View. An absent or unknown identity stops the run. Record that outcome if the controller cannot answer identity first. The community firmware-1.2.1.6 capture shows two mode-related commands before identity. The native driver deliberately tests a stricter order.
- Press, hold and release the bottom-left pad. Look for **one wave on the hardware, exactly one sample attack, and one matching Note Off**. Try a second pad and then hold both. Confirm that other LED updates produce no additional musical events. A one-shot sample can play to its end after a valid Note Off. The community Session View capture recorded velocity 127 on both soft and hard presses and no aftertouch. Record velocity and pressure separately by view; Note/Chord on the Notes port showed different behavior. [Firmware 1.2.1.6 DAW-mode bench notes](https://github.com/esazhin/apc64-control/blob/main/NOTES-daw-mode.md)
- Repeat, holding a pad while pressing Ctrl+C. Check that Live releases the note, the grid clears, and another run can acquire the ports. The driver also requests orderly shutdown on SIGTERM.
- In a separate run, unplug the APC64 while a pad is held. Verify that the virtual musical output releases the note and that the session stops. Reconnect, list the ports and restart explicitly. A replacement connection must pass identity again. A power loss, SIGKILL or lost MIDI output can prevent cleanup. Stop Live playback, use the DAW's stop/panic recovery if notes persist, and reconnect USB if the device remains in DAW mode.
- Stop PAD / OS before re-enabling the original APC64 control surface and ports. Restore Live’s original settings and check native clip feedback, faders and LEDs. This verifies return to native control. Simultaneous Native Mode overlays require their own implementation and hardware validation.

Before reporting live readiness, record delivery and cleanup under rapid input and extended operation. Musical dispatch and physical LED output run on separate threads. A single pending logical snapshot replaces outdated visual state. A mode change invalidates queued grid updates; a MIDI send already in progress may finish. On shutdown, held musical notes are released before waiting for the physical writer. A blocked driver can prevent the final blackout or mode-restoration command from completing. Real instrument latency, routing jitter and rendering throughput have not been measured.
