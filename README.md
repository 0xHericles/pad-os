# PAD / OS

Play a pad and watch a wave travel across an 8×8 grid. Studio and the `pad` CLI run the same effects engine. The default Aurora show pairs a mint ripple with a musical note. You can try the whole gesture on your computer before connecting a controller.

## Play your first pad

Install [Git](https://git-scm.com/downloads/) and [stable Rust with Cargo](https://rust-lang.org/tools/install/). Then run these commands in a terminal.

```sh
git clone https://github.com/0xHericles/pad-os.git
cd pad-os
cargo run --locked -- studio
```

Open **[http://127.0.0.1:8787/](http://127.0.0.1:8787/)** and tap a pad near the center. A ripple spreads from your tap, and **Last hit** shows the pad, routed note, velocity and channel. Lower **Tap velocity** and tap again to see the difference. Studio runs in simulation with a virtual MIDI destination. Closing the tab leaves the session running. Press **Ctrl+C** in the terminal to stop it.

[Getting Started](docs/guides/GETTING-STARTED.md) walks through the first build, local installation, physical setup and troubleshooting.

![Aurora's mint ripple spreading from a pad in the running Studio simulator](docs/images/studio-ripple.png)

*Pad 27 sends simulated note 63 on channel 1. The wave continues after the note is released.* [Idle desktop grid](docs/images/studio-idle.png) · [Playable grid on a narrow screen](docs/images/studio-mobile.png)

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

The APC64 is the first physical driver for this multi-controller project. Its macOS Performance mode is **bench-only**. Physical testing with an APC64 and Live Lite is pending.

Use a disposable Live Set, an existing dedicated IAC bus and the CLI's explicit hardware opt-in. PAD / OS owns the APC64 LEDs while Live receives musical notes through the IAC input. The first acceptance test is one pad press, one wave, exactly one sample attack and a matching release, followed by restoration of Live's native controls. The guide covers **Track** for a sample instrument and **Remote** for a mapped clip. Simultaneous use of Live's native control surface remains experimental. [Step-by-step hardware setup](docs/guides/GETTING-STARTED.md#4-optional-hardware-bench-on-macos) · [Bench checklist and recovery](docs/guides/HARDWARE-BENCH.md) · [APC64 capability matrix](docs/protocols/APC64.md)

## Project guide

| Area | Where to start |
| --- | --- |
| Product and milestones | The [product mission](docs/PRODUCT-MISSION.md) and [M0–M5 roadmap](docs/ROADMAP.md) cover the multi-controller runtime, shows, packs, editors and distribution. |
| Runtime | The [architecture decision](docs/adr/0001-native-runtime.md) and [performance design](docs/adr/0002-first-performance.md) describe how the effects engine, device drivers, MIDI transport and DAW note router work together. |
| Studio and drivers | Drive the simulator through the [Studio API](apps/studio/README.md) or implement a device profile using the [driver guide](docs/guides/DRIVERS.md). |
| Python reference | Run the [original APC64 prototype](prototype/apc64-v1/README.md) and its software tests to compare behavior with the native runtime. |
| Timing and releases | See the [software benchmarks](docs/guides/PERFORMANCE.md), [distribution guide](docs/guides/DISTRIBUTION.md) and [changelog](CHANGELOG.md). |
