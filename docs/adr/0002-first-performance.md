# ADR 0002 — First native performance

**Status:** Implemented for the simulator. Physical performance remains a bench candidate.

A pad gesture has two independent outputs. The runtime tracks active notes per pad, deduplicates presses and releases a note on either supported MIDI release encoding. The visual engine uses caller-supplied monotonic time and logical RGB coordinates. The APC64 profile translates the resulting frame into indexed-color messages, caches the last frame and redraws on Session re-entry.

The macOS backend uses midir for CoreMIDI and ctrlc for termination. Hardware output requires explicit flags, exact physical endpoints, a separate existing IAC destination and verified identity before mode negotiation. An existing IAC bus lets the musician select a single known route in Live and test it independently. Creating and removing dynamic CoreMIDI endpoints remains a separate compatibility check.

The first show and pack formats use JSON and reject unknown fields. A pack embeds validated show data. The [format guide](../guides/SHOWS-AND-PACKS.md) documents its limits. Serde handles the wire format. The finite CLI command set uses a Rust argument parser internal to the binary. Revisit Clap when shell completions and the command surface expand.

The first Studio is a small embedded HTML/CSS/JavaScript client of a versioned loopback HTTP API served by tiny_http. It runs directly from the installed native binary. Polling is sufficient for validating state continuity and real engine frames. The complete Studio editor in the mission still calls for Svelte/TypeScript and a streaming protocol. The public API, driver SDK and show format are development interfaces until the roadmap's stability gates have passed.
