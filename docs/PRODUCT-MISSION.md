# PAD / OS — Product Engineering Mission

## 0. Your mission

Act as the founding engineer, software architect, product designer, and technical lead of PAD / OS.

Build a genuinely high-quality, extensible, local-first performance engine for programmable MIDI controllers, beginning with the Akai APC64.

This is not a disposable prototype, a Python script, a website that simulates hardware, or a generic MIDI visualizer.

It must become a real software product that musicians, developers, and live performers can install, configure, extend, and use reliably.

Treat this entire specification as your implementation goal. Maintain a persistent task plan, execute it systematically, test your work, identify weaknesses, and iterate.

Do not stop after scaffolding the repository, creating a mockup, or implementing a superficial proof of concept. Continue until the implemented scope meets its acceptance criteria or a genuine external blocker prevents further progress.

## 1. Product vision

PAD / OS is a programmable visual and performance runtime for MIDI hardware.

Think of it as a combination of:

- A native MIDI runtime.
- A creative coding engine.
- A programmable lighting system.
- A performance orchestration tool.
- A developer-friendly framework for MIDI hardware.
- A distribution format for shareable performances.

The initial use case is transforming an Akai APC64 into an expressive light-show instrument while simultaneously using its pads to trigger samples and musical performances in Ableton Live Lite.

The long-term architecture must accommodate additional controllers, integrations, effects, and performance workflows without requiring a rewrite.

The CLI and runtime are the product's foundation. The graphical interface is a complementary client.

## 2. Repository and ownership

Create a new private GitHub repository:

`0xHericles/pad-os`

Check whether it already exists before creating it. Use the authenticated GitHub CLI or available GitHub integration.

Initialize and maintain:

- A clean Git history with meaningful commits.
- GitHub Actions.
- Automated testing.
- Release workflows.
- Architecture decision records.
- Issue templates.
- Contribution guidelines.
- Comprehensive documentation.
- An AGENTS.md containing persistent engineering instructions.
- A roadmap with tracked milestones.
- A changelog and semantic versioning strategy.

Do not modify unrelated repositories.

Never commit credentials, personal information, device serial numbers, or unredacted hardware captures.

If repository creation is blocked by authentication or unavailable permissions, continue implementing locally and provide the exact publishing command.

## 3. Technology decisions

### Preferred stack

- Rust for the native runtime, MIDI abstraction, drivers, effects engine, CLI, and protocol implementation.
- Cargo workspaces for package management.
- Tokio or another justified async runtime where asynchronous behavior is necessary.
- Clap for CLI parsing.
- Serde for configuration and protocol serialization.
- Midir or an appropriate verified native MIDI abstraction.
- Axum or an equivalent lightweight local API server.
- Svelte with TypeScript for Studio.
- Vite for frontend development.
- JSON Schema for portable, validated configuration formats.
- GitHub Releases and Homebrew for distribution.

Use Python only where technically required, such as Ableton's MIDI Remote Script integration.

Do not create a Python-dependent runtime.

Verify current library versions, platform support, maintenance status, and compatibility before adopting dependencies.

If an alternative language or technology is materially better, document the tradeoffs in an architecture decision record. Do not change the architecture merely because an unrelated execution environment has limitations.

### Platform support

Prioritize:

1. macOS.
2. Windows.
3. Linux.

Build platform abstractions from the beginning, but do not claim compatibility with platforms that have not been tested.

The software should eventually install as a native executable without requiring users to install Rust, Node.js, Python, or other development tools.

## 4. Architecture

Use a modular, dependency-conscious architecture.

Suggested repository layout:

```text
pad-os/
├── Cargo.toml
├── Cargo.lock
├── crates/
│   ├── core/
│   ├── engine/
│   ├── effects/
│   ├── protocol/
│   ├── midi/
│   ├── device-sdk/
│   ├── device-apc64/
│   ├── runtime/
│   └── cli/
├── apps/
│   └── studio/
├── integrations/
│   └── ableton/
├── packs/
│   ├── starter/
│   └── showcase/
├── schemas/
├── tests/
│   ├── fixtures/
│   ├── integration/
│   └── hardware/
├── docs/
│   ├── architecture/
│   ├── protocols/
│   ├── adr/
│   └── guides/
├── packaging/
│   └── homebrew/
├── .github/
│   └── workflows/
├── AGENTS.md
├── CONTRIBUTING.md
├── CHANGELOG.md
└── README.md
```

Refine these boundaries where necessary. Avoid unnecessary packages, circular dependencies, premature abstractions, and excessive framework complexity.

The core architectural principles are:

- The effects engine must not depend on physical MIDI hardware.
- Hardware drivers must not depend on Studio.
- Studio must consume the public runtime protocol.
- Musical event routing must remain independent of animation rendering.
- Hardware-specific behavior must remain isolated inside device drivers.
- The runtime must have explicit ownership of MIDI devices.
- Every important component must be testable without physical hardware.
- Prefer composition over inheritance.
- Maintain a single source of truth for runtime state.

## 5. Research the Akai APC64 thoroughly

Before implementing the hardware driver, investigate the actual APC64 protocol.

Primary research references:

- Official Akai Professional APC64 documentation, user guide, and Project Editor.
- https://github.com/esazhin/apc64-control
- https://github.com/esazhin/apc64-control/blob/main/PROTOCOL-SPEC.md
- https://github.com/gluon/AbletonLive12_MIDIRemoteScripts/tree/main/APC64
- Ableton's official documentation on MIDI Remote Scripts, virtual MIDI ports, and MIDI routing.

Inspect the relevant implementation files, including:

- `midi.py`
- `elements.py`
- `colors.py`
- `firmware_mode.py`
- `mappings.py`
- `skin.py`
- `session.py`

Where possible, inspect the actual installed Ableton Live scripts and hardware firmware version.

Distinguish official documentation, community reverse engineering, hardware observations, decompiled scripts, and unverified assumptions.

Do not assume compatibility with APC Mini, APC40, Launchpad, Push, or any other controller.

Known APC64-specific research findings to independently verify:

- Akai manufacturer ID: `0x47`.
- APC64 product ID: `0x53`.
- DAW-mode grid pad identifiers: `0–63`.
- DAW-mode grid input commonly uses MIDI channel 7, or zero-based channel 6.
- Pad LED output uses Note On messages.
- LED velocity represents a palette index, not musical velocity or arbitrary RGB.
- LED MIDI channels encode brightness, pulse, and blink behavior.
- Zero-based channel 6 is used for full-brightness LED output.
- The device uses APC64-specific SysEx framing and mode negotiation.

Explicitly investigate the distinction between:

- Session mode.
- Note mode.
- Drum mode.
- Custom mode.
- DAW mode.
- Standalone mode.

Do not assume that all modes support arbitrary LED rendering, expressive velocity, or aftertouch simultaneously.

Document each capability, its source, confidence level, firmware dependency, and validation status.

Never present a reverse-engineered feature as officially supported unless there is evidence.

## 6. Device SDK

Create a reusable device-driver interface.

A device driver should expose capabilities such as:

- Device discovery.
- Identity verification.
- Firmware information.
- Grid dimensions.
- Input capabilities.
- Output capabilities.
- Supported color representation.
- LED brightness levels.
- Animation behavior.
- Device initialization.
- Device shutdown.
- Connection recovery.
- MIDI encoding and decoding.

Define device-independent events:

```text
PadPressed
PadReleased
PadPressureChanged
ButtonPressed
ButtonReleased
EncoderChanged
StripChanged
DeviceConnected
DeviceDisconnected
ModeChanged
```

Expose capability flags so the runtime does not assume every device supports every feature.

The APC64 driver is the first implementation, not the architectural center of the entire application.

Adding a second controller should primarily require implementing a new driver.

## 7. Hardware safety and ownership

Hardware access must be explicit and predictable.

Implement:

- Exclusive application-level device ownership.
- Device identity verification before mode-changing commands.
- Firmware compatibility reporting.
- Bounded outbound MIDI queues.
- Safe shutdown.
- Device disconnect handling.
- Reconnection handling.
- Graceful recovery from busy or unavailable MIDI ports.
- Rate limiting and message deduplication.
- A clear emergency blackout command.

Restrict outbound SysEx to verified, necessary commands.

Never write firmware, stored hardware projects, global settings, or other persistent hardware configuration as part of the normal performance workflow.

In particular, investigate and guard against APC64 project-write and global-write commands.

Never send experimental hardware commands automatically.

Restore device mode and release MIDI ports on normal shutdown, and attempt best-effort cleanup after interruptions.

Document the limits of recovery after crashes, forced termination, and physical disconnection.

## 8. Runtime design

The runtime is the main application.

It should own:

- Connected devices.
- Current performance.
- Effect instances.
- Animation clock.
- MIDI routing.
- Layer composition.
- Runtime configuration.
- Event dispatch.
- Local API connections.
- Logging and diagnostics.

A physical pad press should branch into two independent paths:

```text
Physical pad event
    |
    +--> Musical routing --> Ableton / MIDI destination
    |
    +--> Effects engine --> LED frame --> Hardware driver
```

Musical routing must not wait for animation calculation, browser updates, network requests, or UI rendering.

Closing Studio must not stop the performance.

Use bounded queues and prioritize musical events over visual updates.

Under load, dropping an obsolete animation frame is preferable to dropping a musical note or delaying a note-off.

Ensure held notes are properly released during orderly shutdown or routing changes.

## 9. Effects engine

Build a composable, deterministic animation engine.

Initial effects:

- Radial ripple.
- Cross ripple.
- Spiral.
- Spectrum.
- Pulse.
- Rain.
- Comet.
- Particle burst.
- Checkerboard.
- Breathing.
- Gradient sweep.
- Expanding square.
- Fireworks.
- Decaying trails.
- Reactive constellation.

Support multiple concurrent instances.

Every effect should support appropriate parameters:

- Duration.
- Speed.
- Origin.
- Radius.
- Direction.
- Color palette.
- Brightness.
- Easing.
- Intensity.
- Decay.
- Blend mode.
- Trigger.
- Random seed.

Support blending strategies such as:

- Replace.
- Additive.
- Maximum.
- Alpha.
- Screen.

Render internally into a device-independent color space and convert the final frame into the device's supported palette and brightness levels.

Implement palette approximation carefully. Never promise unrestricted RGB output on hardware that uses indexed colors.

Support frame differencing so unchanged LEDs do not receive unnecessary messages.

Provide software-based pulses and native hardware pulses where supported and appropriate.

Use deterministic clocks and random seeds in tests.

Target 30–60 FPS where the hardware and transport can sustain it. Measure actual performance and avoid saturating MIDI connections.

Include configurable brightness limits, reduced-motion options, and a mode that disables rapid flashing.

## 10. Timing and sequencing

Implement a proper timing subsystem.

Support:

- Internal BPM.
- External MIDI clock.
- MIDI start, stop, and continue.
- Beat and bar events.
- Quantized effect triggers.
- Scheduled sequences.
- Tempo changes.
- Configurable clock-loss behavior.
- Monotonic timestamps.
- Deterministic simulation.

Investigate MIDI clock synchronization, including its 24 pulses per quarter note convention.

Do not use browser timing as the authoritative performance clock.

Enable performances in which effects can be triggered by:

- Pad presses.
- Pad releases.
- Musical beats.
- Specific MIDI notes.
- Control changes.
- Scheduled cues.
- External API commands.
- Performance state transitions.

## 11. Declarative show format

Create a human-readable, versioned show specification.

Example:

```yaml
version: 1
name: aurora

device:
  driver: akai/apc64

clock:
  source: midi
  fallback_bpm: 120

routing:
  target: ableton
  channel: 1
  note_offset: 36

palettes:
  aurora:
    colors:
      - "#75E4C1"
      - "#8CBAEF"
      - "#A995E8"
      - "#F0AFC8"

layers:
  - id: ambient
    effect: spectrum
    trigger: always
    brightness: 0.15

  - id: reactive-wave
    effect: ripple
    trigger: pad.press
    palette: aurora
    duration: 650ms
    radius: 8
    blend: max

  - id: beat-pulse
    effect: pulse
    trigger: clock.beat
    duration: 200ms
    color: "#FFFFFF"
```

This is a starting point, not a rigid implementation requirement.

Develop a coherent schema with:

- Explicit versioning.
- Validation.
- Useful diagnostics.
- Documented defaults.
- Predictable behavior.
- Backward compatibility strategy.
- Stable effect identifiers.
- Reusable presets.
- Configurable mappings.
- Scenes and transitions.
- Device compatibility requirements.

Unknown or invalid configuration fields should produce understandable errors.

Validate note ranges and MIDI channels.

Document coordinate conventions, timing units, palette behavior, and trigger semantics.

Support hot-reloading only when it can be done without interrupting musical routing or leaving notes held.

## 12. Performance packs

Design a portable `.padpack` format.

A pack may contain:

- Show configurations.
- Effect presets.
- Color palettes.
- Pad mappings.
- Timelines.
- Metadata.
- Preview assets.
- Optional user-provided sample references.

Implement manifest validation, compatibility checks, format versioning, and safe archive extraction.

Treat packs as untrusted data.

Do not allow arbitrary executable code inside performance packs by default.

Protect against path traversal, oversized archives, malformed manifests, and unsafe file access.

Include starter packs:

- Aurora.
- Neon.
- Sunset.
- Ice.
- Arcade.
- Cinematic.
- Minimal.
- Festival.
- Rhythm.
- Space.

Each should demonstrate a genuinely different aesthetic or performance technique.

## 13. CLI experience

The CLI should feel like a polished modern developer tool.

Proposed commands:

```bash
pad devices
pad doctor
pad monitor
pad init my-show
pad validate my-show.yaml
pad simulate my-show.yaml
pad run my-show.yaml
pad studio
pad setup ableton
pad blackout
pad pack my-show
pad install-pack ./my-show.padpack
pad packs list
pad play aurora
```

Also provide:

```bash
pad --help
pad --version
```

Implement consistent subcommands, useful error messages, shell completion, machine-readable output where useful, and clear configuration discovery.

Provide both human-readable and JSON diagnostics.

Example user workflow:

```bash
brew install pad-os
pad doctor
pad devices
pad setup ableton
pad play aurora
```

The CLI should never require Studio to be running.

Commands controlling an existing runtime should communicate through the local runtime protocol.

Check for binary naming conflicts and document the installation strategy.

Do not advertise installation commands until the corresponding distribution mechanism actually exists.

## 14. Public runtime protocol

Design a versioned, documented protocol that allows other applications to interact with PAD / OS.

Use a lightweight local HTTP and WebSocket API, or an appropriately justified alternative.

Example event:

```json
{
  "version": 1,
  "event": "pad.press",
  "device": "akai/apc64",
  "position": [3, 5],
  "velocity": 127,
  "timestamp_us": 482190
}
```

Support capabilities such as:

- Runtime status.
- Device enumeration.
- Device capabilities.
- Show loading.
- Performance start and stop.
- Effect triggering.
- Parameter updates.
- Live LED frames.
- MIDI monitoring.
- Clock updates.
- Diagnostic events.
- Show validation.
- Blackout.

Specify request, response, error, and event formats.

Provide a protocol specification and machine-readable schemas.

The API must:

- Bind to loopback by default.
- Validate incoming requests.
- Have explicit security boundaries.
- Prevent unintended access from arbitrary websites.
- Enforce message size and rate limits.
- Avoid exposing sensitive configuration or arbitrary filesystem operations.

Provide example integrations in JavaScript and another appropriate language.

A third-party developer should be able to build their own PAD / OS client without reading the runtime's internal source code.

## 15. Ableton Live Lite integration

Ableton Live Lite is a first-class integration target.

Do not depend on Max for Live.

Implement four explicit operating modes.

### Simulator Mode

Everything works without hardware.

No physical MIDI output is required.

### Standalone Mode

The runtime owns the controller and renders light shows directly.

Ableton is not required.

### Performance Mode

The runtime owns the physical controller, forwards musical events to Ableton through a dedicated virtual MIDI connection, and independently controls its LEDs.

Support:

- Drum Rack mappings.
- Sample triggering.
- Note-on and note-off preservation.
- Configurable musical note offsets.
- Configurable MIDI channels.
- MIDI clock synchronization.
- MIDI Learn where feasible.
- Clear mapping diagnostics.

Ensure LED output cannot enter the sample-triggering MIDI path.

### Native Mode

Investigate preserving Ableton's native APC64 integration while layering custom animations over its LED state.

Evaluate two approaches:

1. A transparent bidirectional MIDI proxy.
2. A dedicated Ableton MIDI Remote Script adapter.

Investigate:

- Device identification.
- Ableton's automatic control surface discovery.
- Session View clip feedback.
- Faders and touch strips.
- Transport controls.
- Track selection.
- Native pad mode transitions.
- LED ownership.
- Existing Ableton LED state restoration.
- MIDI feedback loops.

Do not implement Native Mode by letting two independent applications fight over the same physical LEDs.

Prefer a single physical MIDI owner that can compose native feedback and custom visual layers.

Native Mode is experimental until validated with real hardware and a supported Ableton Live version.

If it proves technically impractical, document the exact limitation and deliver a reliable Performance Mode instead.

## 16. Studio product design

Studio is not the core product. It is a beautiful visual client for the runtime.

Use the supplied cardiac surgery website reference as the primary aesthetic direction.

The design should feel like an editorial, creative software instrument, not an enterprise SaaS dashboard.

### Visual identity

Use:

- Warm off-white or paper-like backgrounds.
- Flat surfaces.
- Thin borders.
- Restrained typography.
- Pastel accents.
- Stacked and overlapping sheets.
- Strong visual hierarchy.
- Thoughtful whitespace.
- Small technical annotations.
- Precise alignment.
- Playful but restrained motion.
- Carefully composed asymmetrical layouts.

Avoid:

- Generic Tailwind dashboard aesthetics.
- Glassmorphism.
- Excessive shadows.
- Neon gradients everywhere.
- Oversized rounded cards.
- Unnecessary sidebar navigation.
- Decorative analytics.
- Giant empty panels.
- Excessive labels and badges.
- Interfaces that look generated from a generic component library.

The APC64 grid should be the colorful centerpiece.

The surrounding interface should be quiet and sophisticated.

### Motion

Motion must communicate state and hierarchy.

Explore:

- Sliding effect sheets.
- Staggered panel transitions.
- Rearranging effect layers.
- Smooth expansion of inspector panels.
- Subtle animated device connection states.
- Live pad feedback.
- Meaningful transitions between performance and editing views.

Use animation purposefully.

Support reduced-motion preferences.

Never sacrifice input responsiveness for decorative motion.

### Studio information architecture

Implement these workspaces:

**Performance**

- Interactive 8×8 grid.
- Current show.
- Live effects.
- BPM.
- Device connection state.
- Performance controls.
- Minimal transport.

**Effects**

- Effect library.
- Stackable layers.
- Visual parameter controls.
- Live effect preview.
- Drag-to-reorder.
- Effect duplication and removal.
- Trigger configuration.

**Timeline**

- Musical timeline.
- Beat and bar positions.
- Scheduled effects.
- Quantization.
- Scene transitions.
- Preview playback.

**Mappings**

- Interactive pad assignment.
- MIDI note mapping.
- Sample routing.
- Per-pad labels.
- Per-pad trigger configuration.

**Packs**

- Installed performance packs.
- Preview and metadata.
- Import and export.
- Compatibility information.

**Diagnostics**

- MIDI message inspector.
- Device capabilities.
- Firmware information.
- Runtime status.
- Timing diagnostics.
- Connection errors.

All interactive functionality must work. Do not build decorative controls without corresponding behavior.

Studio must use the actual runtime API and shared effects engine. Do not implement a separate fake animation engine in JavaScript that behaves differently from hardware.

Create a responsive desktop-first design that remains usable on tablets and mobile screens.

## 17. Simulator

The simulator is a first-class device driver.

Implement a virtual APC64 with:

- A fully interactive 8×8 pad matrix.
- Configurable virtual velocity.
- Simulated note presses and releases.
- LED palette approximation.
- Virtual MIDI events.
- Clock simulation.
- Disconnect and reconnect simulation.
- Recorded performance playback.

Simulator output should be driven by the exact same runtime and effects engine as physical hardware.

Use it for automated tests, Studio development, documentation, demonstrations, and regression testing.

Clearly label simulated output and approximate hardware colors.

## 18. Developer experience and extensibility

Treat PAD / OS as a framework that developers can extend.

Create:

- Device-driver development guide.
- Effect development guide.
- Protocol client guide.
- Show format reference.
- Example custom effect.
- Example virtual device driver.
- Example external API client.
- Architecture diagrams.
- Integration testing guide.
- Hardware validation guide.

Define stable interfaces before promising a third-party plugin ecosystem.

Do not introduce dynamic native plugin loading or arbitrary scripting until its security, ABI compatibility, and lifecycle implications are understood.

Design toward future support for:

- Additional MIDI controllers.
- Custom effect modules.
- Open Sound Control.
- DMX and Art-Net lighting.
- Multiple devices.
- External lighting hardware.
- Audio-reactive effects.
- DAW-specific adapters.
- Hardware-independent performances.

These are architectural considerations, not excuses to delay the initial working APC64 implementation.

## 19. Testing strategy

Testing is mandatory, not an afterthought.

### Unit tests

Cover:

- MIDI encoding and decoding.
- APC64 protocol messages.
- Pad coordinate transformations.
- Palette conversion.
- Brightness encoding.
- Effect timing.
- Animation blending.
- Configuration validation.
- MIDI routing.
- Clock synchronization.
- SysEx restrictions.
- Pack security.

### Integration tests

Cover:

- Simulator lifecycle.
- Runtime startup and shutdown.
- API commands and event subscriptions.
- Complete pad-to-effect execution.
- Simultaneous musical and visual routing.
- Device disconnect and recovery.
- Duplicate note prevention.
- Note-off handling.
- Show switching.
- Configuration reload.
- Malformed MIDI messages.
- Invalid API requests.
- Backpressure behavior.

### Hardware tests

Create an explicitly enabled hardware test suite.

It must never acquire or modify physical hardware unexpectedly.

Validate on an actual APC64:

- Device discovery.
- Identity and firmware detection.
- DAW mode negotiation.
- Physical pad orientation.
- LED palette behavior.
- Brightness channels.
- Reactive animations.
- Sample triggering.
- Sustained performance.
- Safe shutdown.
- Native Ableton integration, when implemented.

Provide a human-readable checklist and a diagnostic capture tool.

Do not mark hardware tests as passed unless they actually ran successfully against physical hardware.

### Performance tests

Measure:

- MIDI routing latency.
- Effect rendering time.
- Frame throughput.
- Queue occupancy.
- CPU usage.
- Memory consumption.
- Behavior under rapid pad input.
- Long-running performance stability.

Target less than 5 ms additional musical routing latency where achievable.

Report measured results, measurement methodology, environment, and limitations.

Do not manufacture benchmark results.

## 20. Distribution and releases

Build toward:

- Native macOS Apple Silicon binaries.
- Native macOS Intel binaries.
- Windows binaries.
- Linux binaries.
- GitHub Releases.
- Checksums.
- Homebrew installation.
- Shell completions.
- Bundled Studio assets.

A production user should not need Node.js to launch Studio.

Investigate embedding frontend assets in the runtime executable or distributing them alongside it.

Create reproducible build and release workflows.

Document installation, upgrading, configuration locations, logs, and uninstallation.

Never publish secrets or make the repository public without authorization.

## 21. Implementation roadmap

Execute incrementally, producing a working and tested system at each stage.

### Milestone 0: Research and architecture

- Investigate APC64 documentation and protocols.
- Inspect Ableton integration behavior.
- Establish architecture decision records.
- Define repository structure.
- Define protocol boundaries.
- Identify verified and unverified hardware capabilities.

### Milestone 1: Native foundation

- Create the Rust workspace.
- Implement the CLI.
- Implement MIDI abstractions.
- Implement the device SDK.
- Implement APC64 protocol encoding and decoding.
- Implement the simulator.
- Add diagnostics and initial tests.

### Milestone 2: Performance engine

- Implement the animation clock.
- Implement layered effects.
- Implement color palettes and blending.
- Implement frame differencing.
- Implement MIDI routing.
- Implement declarative shows.
- Add starter performances.

### Milestone 3: Runtime and integration

- Implement runtime lifecycle.
- Implement the local API.
- Implement virtual MIDI routing.
- Implement Ableton Performance Mode.
- Implement clock synchronization.
- Implement hardware diagnostics.
- Investigate Native Mode.

### Milestone 4: Studio

- Establish the visual design system.
- Implement the performance canvas.
- Implement the effect editor.
- Implement the mapping editor.
- Implement the timeline.
- Implement pack management.
- Connect everything to the real runtime.

### Milestone 5: Productization

- Implement installation and packaging.
- Add CI and release automation.
- Complete documentation.
- Validate platform compatibility.
- Perform integration and performance testing.
- Review architecture.
- Resolve technical debt.
- Polish the entire user experience.

## 22. Quality loop

After each milestone:

1. Build the project.
2. Run formatting and linting.
3. Run automated tests.
4. Exercise the actual user workflow.
5. Review architectural boundaries.
6. Identify regressions and weak implementations.
7. Fix problems.
8. Update documentation.
9. Commit meaningful changes.
10. Continue to the next milestone.

For Studio specifically, use a browser to inspect the implemented interface.

Capture and review screenshots at representative desktop, tablet, and mobile sizes.

Inspect typography, spacing, overflow, interaction states, animation quality, keyboard accessibility, and responsiveness.

Compare the result against the provided visual reference.

Iterate instead of accepting the first generated layout.

For the runtime, prioritize correctness, observability, reliability, and musical responsiveness.

For every feature, distinguish:

- Implemented and tested.
- Implemented but not physically validated.
- Experimental.
- Planned.
- Blocked.

Do not disguise placeholders as completed features.

## 23. Definition of done

The initial product is ready when:

- A user can install a native executable.
- The CLI discovers supported MIDI devices.
- The runtime works without Studio.
- The simulator runs without hardware.
- Users can create, validate, and run declarative shows.
- Pad presses trigger smooth, layered visual effects.
- Musical events and LED output remain isolated.
- Ableton Live Lite can receive sample-triggering MIDI events.
- Device ownership is predictable.
- Shutdown and recovery behavior are documented and tested.
- Studio controls the actual runtime.
- The design feels intentional, distinctive, and professionally polished.
- Automated tests cover critical paths.
- Documentation enables another developer to extend the system.
- GitHub contains a coherent, maintainable repository.

Physical APC64 compatibility and native Ableton integration must be reported separately if hardware validation remains outstanding.

## 24. Autonomous working instructions

You are authorized to make ordinary engineering decisions, create the repository, implement code, install necessary development dependencies, run tests, improve architecture, and commit changes.

Do not repeatedly ask me to choose between minor implementation alternatives.

Make a sound default decision, document meaningful tradeoffs, and proceed.

Ask for input only when genuinely blocked by credentials, physical hardware, an irreversible action, or a consequential product decision.

If physical hardware is unavailable, complete the simulator, protocol implementation, tests, diagnostic tools, and hardware validation instructions. Do not stop the entire project.

Keep working toward the product goal rather than treating intermediate milestones as completion.

At the end, provide:

- Repository URL.
- Implemented functionality.
- Installation instructions.
- Example CLI commands.
- Studio screenshots.
- Architecture overview.
- Test results.
- Measured performance results, when available.
- Hardware validation status.
- Remaining limitations.
- Recommended next milestone.

Build something you would be comfortable releasing as a serious open-source creative software project.

Start by inspecting the environment, researching the APC64, establishing the architecture, and creating the repository. Then execute the implementation.
