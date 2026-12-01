# Contributing to PAD / OS

The [product mission](docs/PRODUCT-MISSION.md) defines the product and the [roadmap](docs/ROADMAP.md) lists the acceptance gates. Describe changes in English. Include a way to reproduce the behavior with the simulator or a small fixture.

From the repository root, use the stable Rust toolchain with Cargo, rustfmt and Clippy:

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
(cd prototype/apc64-v1 && python3 -m unittest discover -s tests)
```

Controllers and DAWs are optional for the default suite. Hardware test reports should state the controller model, firmware, OS and DAW version, routing, expected behavior and observed result. Remove device serials, personal port names, identifying paths, samples and Live Sets before sharing.

Keep driver-specific messages in the driver and protect musical Note Off events under visual load. For a new driver or protocol change, include fixtures, source evidence and a clear distinction between the firmware you tested and the capabilities you inferred. Record significant architecture changes in `docs/adr/`. Update the changelog and roadmap when observable behavior changes.
