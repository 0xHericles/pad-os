# PAD / OS engineering guidelines

Use the [product mission](docs/PRODUCT-MISSION.md) for scope and the [roadmap](docs/ROADMAP.md) for progress. Update the relevant milestone when implementation or new evidence changes its status. Report simulator results and physical hardware tests separately.

- Use English for repository documentation, filenames and user-facing text.
- Keep the engine independent of physical MIDI hardware. The CLI and Studio are runtime clients. Note releases take priority over rendering.
- Implement each model's capabilities and protocol in its driver. The native driver must verify device identity before sending mode-changing commands. Tests require explicit opt-in to acquire physical hardware.
- Keep the Python prototype in `prototype/apc64-v1/` as a reference. Run `python3 -m unittest discover -s tests` from that directory and exercise the workflow affected by your change.
- For each native milestone, build, format, lint, run the tests and exercise the musician's workflow. Record the environment and methodology for measurements. Validate installation and hardware compatibility before claiming support.
- The authorized publication target is the private `0xHericles/pad-os` repository. Exclude credentials, serial numbers, unredacted captures, personal files, third-party material used without permission and proprietary Live scripts.
