# PAD / OS

Play a pad and watch a wave travel across an 8×8 grid. Studio and the `pad` CLI run the same effects engine. The default Aurora show pairs a mint ripple with a musical note. You can try the whole gesture on your computer before connecting a controller.

[Run Studio locally](#play-your-first-pad) · [Studio screenshots](#studio-screenshots) · [APC64 and Ableton setup](#try-an-apc64-with-ableton-live-lite)

[![A mint ripple expanding across the virtual APC64. Last hit shows pad 27, note 63, velocity 127 and channel 1.](docs/images/studio-ripple.png)](docs/images/studio-ripple.png)

*Aurora after one tap. The ring keeps moving after the note is released. The inspector shows one hit and zero held notes.*

## Play your first pad

Install [Git](https://git-scm.com/downloads/) and [stable Rust with Cargo](https://rust-lang.org/tools/install/). Then run these commands in a terminal.

```sh
git clone https://github.com/0xHericles/pad-os.git
cd pad-os
cargo run --locked -- studio
```

Open **[http://127.0.0.1:8787/](http://127.0.0.1:8787/)** and tap the bottom-left pad. A ripple spreads from pad **0**. **Last hit** shows MIDI note **36** on channel **1**, and **Held notes** returns to **0**. You can also Tab into the grid, move with the arrow keys and trigger with Enter or Space. Lower **Tap velocity** and tap again to see the difference. Studio runs in simulation with a virtual MIDI destination. Closing the tab leaves the session running. Press **Ctrl+C** in the terminal to stop it.

[Getting Started](docs/guides/GETTING-STARTED.md) walks through the first build, local installation, physical setup and troubleshooting.

## Studio screenshots

| Desktop before the first tap | Studio on a phone-width screen |
| --- | --- |
| <a href="docs/images/studio-idle.png"><img src="docs/images/studio-idle.png" width="590" alt="Idle desktop Studio with 64 pads, the Simulator online indicator and a prompt to tap a pad"></a> | <a href="docs/images/studio-mobile.png"><img src="docs/images/studio-mobile.png" width="200" alt="Aurora on a narrow screen, with a ripple on the grid and the last hit below it"></a> |
| The grid is ready when **Simulator online** appears. | At 390 pixels wide, the grid sits above the note and velocity controls. |

## Install the CLI

From the checkout, install the executable and try a held note. Studio's assets ship inside the binary.

```sh
cargo install --locked --path crates/cli
pad doctor
pad simulate --pad 0 --velocity 100 --hold-ms 1000
pad studio
```

With the default mapping, pad 0 sends Note On for note 36 on channel 1 and a matching Note Off on release. The simulator prints those events and opens no physical MIDI ports. To change the mapping or ripple, use `pad init my-show.json`, edit the file, then run `pad validate my-show.json` and `pad studio my-show.json`. [Shows and packs](docs/guides/SHOWS-AND-PACKS.md) · [Source installation and distribution](docs/guides/DISTRIBUTION.md)

## Try an APC64 with Ableton Live Lite

For the **Flower in a Hurricane** set, the CLI includes a Live integration that follows Session clips and keeps the APC64’s native transport, tempo and scene controls. Try the commands from any directory.

```sh
pad live cues
pad live preview A2
pad live preview V --beat 12 --json
pad live status
pad live strips
```

Run `pad live install` once on the Mac that runs Live. The CLI installs the Session and Note Mode lightshows. After setup, opening the set starts the integration. [Setup, preview and status](docs/guides/LIVE-LIGHTSHOWS.md)

The CLI also has a direct CoreMIDI driver. Its macOS Performance mode is **bench-only**.

Use a disposable Live Set, an existing dedicated IAC bus and the CLI's explicit hardware opt-in. PAD / OS owns the APC64 LEDs while Live receives musical notes through the IAC input. The first acceptance test is one pad press, one wave, exactly one sample attack and a matching release, followed by restoration of Live's native controls. The guide covers **Track** for a sample instrument and **Remote** for a mapped clip. Simultaneous use of Live's native control surface remains experimental. [Step-by-step hardware setup](docs/guides/GETTING-STARTED.md#4-optional-hardware-bench-on-macos) · [Bench checklist and recovery](docs/guides/HARDWARE-BENCH.md) · [APC64 capability matrix](docs/protocols/APC64.md)

## What has been verified

| Check | Result |
| --- | --- |
| Clean Linux checkout | Built and launched Studio, installed `pad` from source, and ran the installed executable. One simulated press and release produced one wave, one Note On, one Note Off and zero held notes. |
| Studio in Chromium | Played the grid at desktop, tablet and phone widths. Checked keyboard repeat suppression, reduced-motion feedback, reconnection and closing and reopening the tab. |
| Regression tests | 35 Rust tests and all 14 tests in the Python reference passed for the [Studio milestone](https://github.com/0xHericles/pad-os/commit/d5f5bc07c298a2139b180cc2bdf60211d5ad1bee). Rust formatting and Clippy passed. |

## Desktop app options

Today, `pad` is a native Rust executable with Studio embedded. It serves the interface to a local browser. A proposed desktop version would open that same interface in its own window. Tauri is one option for bundling the existing HTML, CSS and JavaScript with a Rust application on macOS, Windows and Linux. [Tauri overview](https://v2.tauri.app/start/)

The first milestone would be a double-clickable macOS simulator that works without a terminal. Closing and reopening its window should preserve the running session, and **Quit** should stop the runtime cleanly. A Windows simulator could follow using the same interface. The physical MIDI backend currently targets macOS only. A Windows performance release would also need a Windows MIDI backend and a tested route into the DAW. Signed desktop installers are a later distribution milestone. [Distribution guide](docs/guides/DISTRIBUTION.md)

## Project guide

| Area | Where to start |
| --- | --- |
| Product and milestones | The [product mission](docs/PRODUCT-MISSION.md) and [M0–M5 roadmap](docs/ROADMAP.md) cover the multi-controller runtime, shows, packs, editors and distribution. |
| Runtime | The [architecture decision](docs/adr/0001-native-runtime.md) and [performance design](docs/adr/0002-first-performance.md) describe how the effects engine, device drivers, MIDI transport and DAW note router work together. |
| Studio and drivers | Drive the simulator through the [Studio API](apps/studio/README.md) or implement a device profile using the [driver guide](docs/guides/DRIVERS.md). |
| Python reference | Run the [original APC64 prototype](prototype/apc64-v1/README.md) and its software tests to compare behavior with the native runtime. |
| Timing and releases | See the [software benchmarks](docs/guides/PERFORMANCE.md), [distribution guide](docs/guides/DISTRIBUTION.md) and [changelog](CHANGELOG.md). |
