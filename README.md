# PAD / OS

PAD / OS is a local performance runtime for programmable MIDI controllers. Its first use case pairs light waves on the Akai APC64 with sample playback in Ableton Live Lite. Musicians will be able to create and share shows, and developers will be able to add effects, device drivers and clients through documented interfaces.

The [product mission](docs/PRODUCT-MISSION.md) contains the full specification in sections 0–24. The [roadmap](docs/ROADMAP.md) tracks milestones M0–M5 for the `0xHericles/pad-os` repository.

## Install and run the native CLI

From the repository root, use a current stable Rust toolchain and install the CLI from source:

```sh
cargo install --locked --path crates/cli
pad doctor
pad simulate --pad 0 --velocity 102 --hold-ms 2000
pad play aurora
```

The simulation prints the ripple frame and the musical events for one gesture. With the default mapping, holding pad 0 sends Note On for note 36 on channel 1 and releasing it sends Note Off. The demo opens no MIDI ports. After installation the executable runs on its own, including the embedded Studio view.

```sh
pad init my-show.json
pad validate my-show.json
pad studio my-show.json
```

Open [Studio on loopback](http://127.0.0.1:8787/), tap a pad, close the tab and reopen it to see the same running session. Stop the server with Ctrl+C. The current view controls the simulator. The [Studio API](apps/studio/README.md) describes its endpoints, and the [show and pack guide](docs/guides/SHOWS-AND-PACKS.md) covers authoring and installation. Homebrew and public binary releases are still planned.

## Run the Python reference prototype

The [APC64 Python prototype](prototype/apc64-v1/README.md) lets you play a virtual 8×8 grid, switch palettes and trigger radial, cross and spiral waves. Its experimental hardware mode uses separate MIDI outputs for LEDs and musical notes. The 14 automated tests run in software with simulated MIDI ports.

From the repository root, run these commands with Python 3.10 or later:

```sh
cd prototype/apc64-v1
python3 -m unittest discover -s tests
python3 apc64_show.py
```

Open the [local simulator](http://127.0.0.1:8787/) and click a pad. Press Ctrl+C in the terminal to stop. The prototype preserves the original APC64 behavior for comparison with the Rust runtime.

## How the runtime will work

The native runtime will own the device and the performance clock. Each physical pad event will take two independent paths. The musical router will send notes to the DAW and prioritize note releases under load. The effects engine will combine the show's layers into a frame, which the driver will translate into the colors and LED behaviors its device supports. The simulator will use the same engine.

| Component | Planned behavior |
| --- | --- |
| CLI and runtime | Run shows with Studio closed. Use `pad` to diagnose the environment, discover devices, create, validate and run shows, or trigger a blackout. |
| Shows and packs | Define the clock, layers, triggers, scenes and mappings in a versioned show format. Share performances as `.padpack` archives with validated manifests. |
| Studio | Edit and monitor shows through the local HTTP/WebSocket API. The six planned workspaces are Performance, Effects, Timeline, Mappings, Packs and Diagnostics. The grid is the visual focus, with a paper-like background, thin borders and pastel accents. |
| Device SDK | The [grid profile guide](docs/guides/DRIVERS.md) shows how to implement coordinate mapping, event decoding and LED encoding for another grid. The APC64 is the first hardware target. Identity, firmware, modes and protocol behavior need evidence for each controller model. |
| Distribution | Rust and Cargo are the preferred foundation for the native runtime, with Svelte and TypeScript for Studio. The platform order is macOS, Windows, then Linux. Each platform must be tested before support is announced. |

## Ableton integration and hardware testing

The mission defines four modes. **Simulator** uses a virtual device. In **Standalone**, the runtime controls the physical device without a DAW. **Performance** sends musical notes to Live through a virtual port while controlling the LEDs through the physical output. **Native** is experimental. The proposed MIDI proxy and Remote Script approaches would preserve Live's clip controls, faders and feedback while giving one component ownership of the physical output.

The native Performance Mode backend targets macOS CoreMIDI and an existing dedicated IAC bus. It requires explicit hardware opt-in. Follow the [disposable Live Set bench guide](docs/guides/HARDWARE-BENCH.md) before opening physical ports. The Python prototype also requires disabling the APC64 control surface in Live. The first hardware test is to press and release one pad, see one wave, hear exactly one sample attack and verify its Note Off. Then restore native control and check for retriggers or stuck notes. The [APC64 capability matrix](docs/protocols/APC64.md) lists the hardware checks still outstanding. The [native runtime decision record](docs/adr/0001-native-runtime.md) explains the proposed architecture.

See the [software timing measurements](docs/guides/PERFORMANCE.md) for the scope of the routing and rendering benchmarks, and the [distribution guide](docs/guides/DISTRIBUTION.md) for source installs and candidate packages.
