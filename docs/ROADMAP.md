# PAD / OS roadmap

PAD / OS is a local performance runtime for programmable MIDI controllers. In the first live performance workflow, a single APC64 pad press should produce an animation and trigger exactly one sample in Ableton Live Lite. The product includes a native executable, the `pad` CLI, extensible drivers, declarative shows, portable packs, a public protocol, and Studio. The [engineering mission](PRODUCT-MISSION.md) contains the full requirements and original examples.

## Starting point

The [APC64 Python proof of concept](../prototype/apc64-v1/README.md) preserves the initial experiment. Its 14 software tests cover parts of the protocol, effects, and note bridge. A pad tap through the web interface has been tested in simulation. The prototype provides a behavioral reference for the native driver and its tests. Its grid, color indices, and parts of its routing still depend on the APC64. Its handshake sends configuration commands before identifying the device. The native driver must reverse that order.

Hardware testing is pending. In its experimental hardware mode, the prototype owns the LEDs, requires the APC64 control surface to be disabled in Live, and sends notes through a dedicated virtual port. Restoring Live's control surface after a show and preserving its native controls *during* a show require separate tests. Each milestone below still has open acceptance criteria.

## Native implementation status

| Area | Current evidence | Open gate |
| --- | --- | --- |
| Foundations | Cargo workspace, source-installable CLI, device-independent frames, separate musical and LED outputs, mock and CoreMIDI transports. Hardware writes require opt-in. | Mac runtime and physical port validation. |
| Effects and shows | Deterministic radial ripples, simultaneous pad origins, palette approximation and frame differencing. Version 1 shows and data-only packs support mappings, duration and color. Aurora is the first playable pack. | Additional effects, blending strategies, scenes, clock sync and starter packs. |
| Ableton | The CLI previews cues, installs the Flower Live surfaces and checks their installed contents. On macOS, Live Lite 12.4.16 identified the APC64 and sent dark and colored pads through two complete musical clips. The quantization buttons were also exercised on the controller. [Workflow and evidence](guides/LIVE-LIGHTSHOWS.md) | Verify the remaining physical controls and Note Mode sample attacks under load. The separate direct CoreMIDI bench still needs its hardware acceptance run. |
| Studio | The [playable Performance view](../apps/studio/README.md) shows the runtime’s frames, show settings and last routed note. It supports pointer and keyboard input, narrow screens and a static reduced-motion view. Closing Studio leaves the simulator running. | A physical performance client, event subscriptions and the editing workspaces. |
| Distribution | Local Cargo installation, CI checks and a manual workflow to build candidate archives and checksums. | Install/upgrade/removal on each target, signed releases and Homebrew. |

The CLI can also build an eight-strip Main rack covering seven performance effects and mix volume. Live's native Device bank can stay locked to the rack across Session and Note. The musician can switch to the native Volume, Pan or Send banks during playback.

## Priorities

1. **Reliable musical input.** Give the runtime exclusive ownership of the physical port and prioritize Note On and Note Off over disposable animation frames. A slow animation or client must never delay a note release.
2. **A reproducible performance workflow.** Begin with the simulator and native CLI on macOS. Use the same engine, events, and protocol for simulation, hardware, and Studio. Verify the APC64 model and firmware on the bench before declaring hardware support.
3. **Performances others can extend.** Deliver portable shows and packs, guides for effect, driver, and client authors, and a verifiable installation procedure. Leave room for multiple devices, OSC, DMX/Art-Net, and audio-reactive effects. These extensions follow the first usable performance workflow.

## Milestones and acceptance criteria

| Milestone | Deliverables | Acceptance checks |
| --- | --- | --- |
| **M0 · Research and architecture** | Source inventory, capability matrix by mode and firmware, and architecture decision records (ADRs) for the stack, MIDI ownership, protocol, and component boundaries. Project structure for the `0xHericles/pad-os` repository. | Record the source, confidence, and test status for each capability. Distinguish official documentation, community observation, decompiled scripts, and first-hand tests. Map Session, Note, Drum, Custom, DAW, and Standalone modes. Evaluate dependency versions and compatibility. |
| **M1 · Native foundation** | Cargo workspace, `pad` CLI, MIDI abstraction, driver SDK, APC64 codec, diagnostics, and an 8×8 simulator. Rust is the mission's preferred language. Document any alternative in an ADR. | Build and run the CLI without Studio. Test discovery, coordinates, codecs, and rejection of SysEx commands outside the allowlist. Simulate pad presses, releases, velocity, clock, and disconnects. Verify identity before changing a physical device's mode. Run the default suite without hardware. |
| **M2 · Performance engine** | Deterministic clock, layered effects, palettes and blending, frame differencing, independent musical routing, and versioned shows with scenes, mappings, and starter performances. | Create, validate, and simulate a show. The same clock and seed must produce the same frames. Trigger simultaneous effects and verify that every Note On/Off pair survives under load. Check brightness, reduced motion, rapid-flash suppression, and configuration errors. |
| **M3 · Runtime and Ableton** | Runtime lifecycle, exclusive device ownership, a virtual CoreMIDI port, external MIDI clock, versioned local HTTP/WebSocket protocol, monitoring, diagnostics, and blackout. Simulator, Standalone, and Performance modes. Research into Native Mode. | Control the runtime from an external client using the documented API. Check limits, local access, failures, and recovery. On a Mac, press and release one pad. Verify one visible wave, exactly one sample attack, and a matching release in Live Lite. Test a held note, blackout, shutdown, reopening, and restoration of native controls. Record versions and results. |
| **M4 · Studio** | Svelte/TypeScript client of the public protocol, with Performance, Effects, Timeline, Mappings, Packs, and Diagnostics workspaces. Follow the flat editorial style of the cardiac surgery reference, with the grid as the focal point. | Import a pack, edit layers and mappings, trigger scenes, and observe frames from the engine used by the CLI. Close Studio mid-performance and verify that notes and the show continue. Review interaction, keyboard access, reduced motion, and screenshots from desktop, tablet, and phone layouts. |
| **M5 · Distribution** | Native binaries, bundled Studio, CI, reproducible releases with checksums, Homebrew distribution, shell completions, changelog, and installation, diagnostics, and extension guides. | Test installation, upgrade, use, and removal on each advertised platform. Prioritize macOS on Apple Silicon and Intel, followed by Windows and Linux. Measure latency, rendering time, throughput, queue occupancy, CPU, memory, and stability under load. Record method and environment. Publish installation instructions once the distribution exists. |

## Requirements across milestones

- **Devices and modes.** The SDK exposes identity, firmware, dimensions, inputs, colors, brightness levels, pulse behaviors, and lifecycle operations. The driver translates events and frames. For Native Mode, evaluate a bidirectional MIDI proxy and a Remote Script adapter, each with a single owner of the physical device. Test Session View, clip feedback, touch strips, faders, transport, mode changes, LED restoration, and prevention of feedback loops. Native integration remains experimental until independently validated.
- **Shows and packs.** The show format declares its version, clock, triggers, layers, scenes, palettes, mappings, and device requirements. A `.padpack` has a manifest, version, and compatibility information. Validate paths and size limits during extraction and support optional references to the musician's own samples. The ten planned packs are Aurora, Neon, Sunset, Ice, Arcade, Cinematic, Minimal, Festival, Rhythm, and Space.
- **Effects and timing.** The initial catalog calls for 15 effects, from radial ripple to reactive constellation. Blend in a device-independent color space and convert the result in the driver. Support internal BPM, MIDI clock, start/stop/continue, beats, bars, cues, quantization, and a clock-loss policy. The targets of 30–60 FPS and less than 5 ms of additional musical routing latency require measurements in a documented environment.
- **CLI and protocol.** The planned commands cover devices, diagnostics, monitoring, show creation and validation, simulation, live execution, Studio, Ableton setup, blackout, pack creation and installation, and playback. Provide help, version information, text and JSON diagnostics, and sample clients in JavaScript and a second language. Specify messages, errors, events, versioning, origin restrictions, and message size and rate limits.
- **Quality and evidence.** At the end of each milestone, build, format, lint, test, and exercise the user workflow. Document the outcome and any failures before committing. Track each capability as planned, experimental, implemented and tested, implemented with physical validation pending, or blocked. Require explicit opt-in for hardware tests. Report software tests, hardware tests, and measurements separately.

## Definition of done for the initial product

- [ ] A musician can install a native executable and use the CLI to discover devices and create, validate, simulate, and run a show. The runtime works without Studio and the simulator works without hardware.
- [ ] The same engine generates smooth, layered effects while LED output and musical events follow independent paths. Live Lite receives each sample-triggering note and its corresponding release.
- [ ] Port ownership, blackout, shutdown, and recovery are predictable, tested, and documented. The capability matrix reports physical APC64 compatibility and Native Mode status separately.
- [ ] Studio controls the real runtime and has passed visual and functional review against the reference. Critical paths have automated tests with reproducible results.
- [ ] A developer can implement an effect, driver, or client using the guides, examples, and schemas. The GitHub repository contains the project history, ADRs, CI, contribution guidelines, changelog, and release process.

## Delivery order and hardware gates

| Order | Dependency | Evidence required to close the gate | Equipment |
| --- | --- | --- | --- |
| 1. Prove one musical gesture | Reviewed APC64 and DAW message fixtures | One physical-style press generates one wave and one Note On. Holding, duplicate input and either release encoding produce exactly one Note Off. Two pads remain independent. Session re-entry redraws the grid and shutdown releases held notes. | Deterministic simulator and mock ports |
| 2. Install the native slice | Gate 1 | Install the CLI locally, run diagnostics and the deterministic demo, and confirm that starting the simulator opens zero physical ports. Reject ambiguous endpoints and hardware writes without opt-in. | Build host |
| 3. Validate Performance Mode | Gate 2 | On macOS identify the device before mode changes. Press, hold, release, interrupt, reconnect and restore native control. Record the MIDI trace and sample attack count in a disposable Live Set. | **Mac + APC64 + Live Lite** |
| 4. Author and replay a show | Gate 1 | Validate a versioned show and pack, reject invalid formats and unsafe inputs, then replay the same show twice with identical frames and notes. | Simulator |
| 5. Observe and control the runtime | Gates 2 and 4 | Drive real runtime events through a loopback client and verify continuity when the view closes. Expand editing, clock synchronization and per-mode diagnostics behind repeatable tests. | Simulator first; hardware evidence for physical timing |
| 6. Qualify a distribution | Gates 2, 4 and 5 | Build, install and remove a checked artifact for each claimed platform. Record checksums and measured timing under load. Exercise an actual instrument workflow before announcing hardware support. | Target OS; **APC64 for physical claims** |
| 7. Investigate Native Mode | Gate 3 | Compare a proxy with a Remote Script adapter. Verify clip feedback, faders, transport, mode changes and restoration with one owner of the physical MIDI output. | **Mac + APC64 + supported Live version** |

Gate 3 can proceed alongside show, pack and Studio work. Record hardware observations separately from software regression results.
