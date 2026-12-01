# Installation and candidate packages

## Source builds

Use a current stable Rust toolchain and run `cargo install --locked --path crates/cli` from the checkout. Cargo installs the `pad` binary into its bin directory. Add that directory to PATH if needed. `pad --version`, `pad doctor` and `pad play aurora` exercise the installed executable. The Studio assets and Aurora starter are embedded in the binary.

To update from a reviewed revision, reinstall with `cargo install --locked --force --path crates/cli`. To remove the Cargo-installed binary, use `cargo uninstall pad-cli`. Shows and installed packs live at the paths selected by the musician. The CLI prints diagnostics to the terminal.

## Build verification

`Test PAD / OS` exercises the Rust workspace, the installed CLI and the reference Python tests on Linux and macOS. `Build candidate packages` is a manual workflow that produces an executable ZIP and a SHA-256 checksum for each configured target. Its macOS ARM64 runner can cross-build the Intel candidate. Cross-building alone does not verify that an Intel Mac runs it.

Download the artifact for the intended target from a successful run, extract the outer Actions artifact, then verify the inner executable ZIP against its checksum before unpacking it. On macOS, run `shasum -a 256 -c pad-<target>.zip.sha256` in that directory. On Linux, use `sha256sum -c`; on Windows, compare `Get-FileHash -Algorithm SHA256` with the recorded digest. On Unix, place the extracted executable in a directory on PATH and grant execute permission if the extraction tool dropped it.

Candidate packages are unsigned development artifacts. Promotion to a release requires target-platform installation and removal checks, hardware evidence for advertised physical modes, and a signed or otherwise documented distribution process. Homebrew installation is a future release task.
