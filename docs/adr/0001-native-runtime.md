# ADR 0001 — Native runtime, drivers and clients

**Status:** Proposed. The [product mission](../PRODUCT-MISSION.md) sets the preferred technology stack. This decision records how to move from the Python prototype to the native runtime.

## Decision

Use Rust and a Cargo workspace for the runtime, CLI, effects engine and device SDK. Start with as few crates as possible while keeping hardware, rendering and UI dependencies separate. When choosing dependency versions and a MIDI backend, check support for virtual endpoints, maintenance, dependency licenses and device lifecycle on macOS. If a specific limitation justifies a change, record the alternatives and supporting evidence in a separate ADR.

The runtime will own the authoritative state. When the SDK emits a normalized event, route the musical note independently of rendering. Use bounded queues and preserve Note Off events when dropping obsolete animation frames. The driver will translate between logical coordinates and MIDI messages and quantize colors to the device palette. The simulator will share the effects engine. The CLI and Studio will use a versioned local protocol.

## Implications for the prototype

- Keep the Python code as an executable reference for events, colors and tests with simulated ports. Musicians should be able to run the distributed product without installing Python, Rust or Node.js.
- The prototype handles incoming notes and paints the grid in the same loop. Test the native musical route under rendering load and with Studio closed.
- The native driver must confirm device identity before sending any command that changes its mode. On a Mac, validate CoreMIDI, virtual port creation and removal, note release and restoration of the device mode.
- Use the prototype's HTTP server and control panel as references for the simulator. Design the public API with versioned events, errors and schemas, loopback access, origin validation and traffic limits.
- Validate Performance Mode on hardware before evaluating Native Mode with Live's clip feedback. Record results from mocks, the simulator and physical hardware separately.
