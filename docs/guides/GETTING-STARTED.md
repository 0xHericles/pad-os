# Your first PAD / OS performance

Start with the virtual APC64. One command builds the native runtime and starts Studio on your computer. You can play the grid without an APC64, Ableton, Python or Node.js. The physical-controller section below is a separate, opt-in macOS bench test.

## 1. Get a clean checkout

Install Git and the current stable Rust toolchain, which includes Cargo. On macOS, install Apple's Command Line Tools if the build reports a missing compiler or linker. Open a new terminal after installing Rust. [Git downloads](https://git-scm.com/downloads/) · [Install Rust](https://rust-lang.org/tools/install/) · [Apple Command Line Tools](https://developer.apple.com/documentation/xcode/installing-the-command-line-tools/)

```sh
git --version
rustc --version
cargo --version
```

Clone the repository and open the project directory. Run the remaining commands from this directory.

```sh
git clone https://github.com/0xHericles/pad-os.git
cd pad-os
```

## 2. Start Studio and tap a pad

```sh
cargo run --locked -- studio
```

The first build downloads dependencies. Leave the terminal running. When it prints `Studio listening at http://127.0.0.1:8787/ (simulator only)`, open [Studio on this computer](http://127.0.0.1:8787/).

![The first Studio session, showing Simulator online and the idle 8×8 grid](../images/studio-idle.png)

When Studio shows **Simulator online**, click the bottom-left pad (pad 0). A wave spreads from that corner. **Last hit** shows the pad, mapped note, velocity and channel. The default show maps pad 0 to note 36 on channel 1. Each tap simulates a press and release, so one tap registers one hit and leaves zero held notes. To play from the keyboard, focus the grid, choose a pad with the arrow keys and press Enter or Space. Studio produces visual feedback without opening physical MIDI ports.

See the [active ripple](../images/studio-ripple.png) and [phone layout](../../README.md#studio-screenshots) for comparison. Closing the tab leaves the runtime active. Reopen the same URL to see your hit count. Press **Ctrl+C in the terminal** to stop the server.

## 3. Install the CLI locally

To run `pad` from any directory, install the binary from the checkout. Studio's files are built into the executable. [Cargo installation paths](https://doc.rust-lang.org/cargo/commands/cargo-install.html)

```sh
cargo install --locked --path crates/cli
pad --version
pad doctor
pad simulate --pad 0 --velocity 100 --hold-ms 1000
```

The last command prints the default show's wave and the two musical events for the simulated gesture: note 36 on channel 1 at the press, followed by its release. Run `pad studio` to reopen the interactive grid. You can also create your own show and change its mapping. [Shows and packs](SHOWS-AND-PACKS.md)

## 4. Optional hardware bench on macOS

**Physical validation is pending.** The native driver targets an APC64 with firmware **1.2.1.6**, CoreMIDI, and a dedicated IAC bus. It requires exclusive application-level ownership of the physical grid. Studio currently controls the simulator. Record the controller's firmware, macOS and Live Lite versions before the bench. [Protocol evidence](../protocols/APC64.md)

1. **Set up the note bus.** Reuse a dedicated IAC bus if you already have one. To add one, in Audio MIDI Setup choose **Window → Show MIDI Studio**. Open **IAC Driver**, enable **Device is online**, add a dedicated bus such as **PAD OS** and apply the change. Connect the APC64 over USB. Run `pad devices` and note three exact display names: the APC64 DAW **input**, its DAW **output**, and the **IAC output** that Live will receive. The IAC name must begin with `IAC `. [Apple’s IAC guide](https://support.apple.com/guide/audio-midi-setup/transfer-midi-information-between-apps-ams1013/mac)
2. **Give the grid to PAD / OS.** Use a disposable Live Lite set and record the original port settings. In **Link, Tempo & MIDI**, select the APC64's physical input and output and set its **Control Surface** to **None**. Disable Track, Sync and Remote on the APC64's physical ports. Close other software using its LEDs.
3. **Route exactly one sample.** For Drum Rack or Simpler, turn **Track On** and **Remote Off** for the IAC **input**. On one MIDI track, choose that input instead of All Ins. Use **Monitor In**, or **Auto** with the track armed. Assign one sample to **note 36 on channel 1**. Leave Live's IAC output disabled to prevent feedback. **Remote** is needed for a separate test in which you MIDI-map a clip to that note. Keep the instrument track out of the clip test. [Live’s MIDI port settings](https://help.ableton.com/hc/en-us/articles/209774205-Live-s-MIDI-Settings)
4. **Start the performance.** Replace each example below with the exact name from `pad devices`. Use the APC64 DAW endpoint, which may display as just `APC64`. The Notes, MIDI and Custom ports have different roles.

   ```sh
   pad run --hardware --ack-live-surface-off \
     --in-port "APC64 DAW" --out-port "APC64 DAW" \
     --midi-to "IAC Driver PAD OS"
   ```

5. **Press, hold, release and restore.** Press the bottom-left pad once, hold it for a second and release it. Look for one wave on the physical grid, exactly one sample attack and one matching Note Off. A one-shot sample may continue after release, so use a gated instrument or inspect the duration of the recorded MIDI note. Press Ctrl+C, restore the original APC64 surface and ports in Live, and check native clip and LED feedback. The [hardware bench checklist](HARDWARE-BENCH.md) also covers ending the session with a pad held and reconnecting after USB loss.

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| `cargo` or `pad` is missing | Open a new terminal and check the Rust installation. Cargo normally installs binaries in `~/.cargo/bin` on macOS and Linux. Use the `cargo run` command above from the checkout while you fix your PATH. |
| Studio reports an occupied port | Start it on a free port with `cargo run --locked -- studio --port 8788` and open [the alternate local URL](http://127.0.0.1:8788/). |
| The virtual grid works but Live is silent | Studio uses simulated MIDI. For a physical test, use `pad run` on macOS and check the IAC input, Track switch, selected track input, monitoring and sample mapping under **Route exactly one sample**. |
| Identity fails or firmware is unknown | Confirm the model, firmware and exact DAW input/output pair. Startup stops before changing modes if it cannot confirm identity and firmware. |
| One press triggers two attacks | Check for a second armed track, All Ins alongside IAC, physical Track input, or a clip assigned to the same note through Remote. Isolate a single destination and repeat the hold-and-release test. |
| Notes stick or the controller remains in DAW mode | Stop PAD / OS and Live playback. Release sounding notes with the DAW's panic/stop control. Reconnect USB if needed, run `pad devices` again and restore the saved Live settings before checking native operation. |
