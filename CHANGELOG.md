# Changelog

## Unreleased

- Added `pad live strips` to list the APC64 touch controls and build an eight-macro Live performance rack from an installed Core Library.

- Added `pad live cues`, `preview`, `install` and `status` for the Flower Session and Note Mode lightshows. Session playback synchronizes the colored figures and moving shadows to Live's clip position.

- Published the PAD / OS engineering mission, milestone roadmap and APC64 Python reference prototype.
- Translated the repository, simulator and launchers into English.
- Added the native `pad` CLI, deterministic ripple simulator, versioned show and pack support, an embedded Studio view and an opt-in macOS CoreMIDI bench driver for APC64.
- Updated Studio with a keyboard-playable Performance grid, reduced-motion feedback and a runtime-backed note inspector. Added a [first-session guide](docs/guides/GETTING-STARTED.md) and [Studio screenshots](docs/images/).
- Added workspace tests and candidate packaging. Physical APC64 and Live Lite acceptance is pending.

## Versioning

The native packages start at 0.1.0 in development. Releases use semantic versioning: document incompatible changes under a new minor version during 0.x and a new major version after 1.0. Track show, pack and runtime protocol versions independently. A source version or CI artifact does not establish hardware support.
