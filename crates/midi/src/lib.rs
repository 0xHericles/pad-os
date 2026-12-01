//! Physical MIDI transport for the macOS hardware bench.

#[cfg(any(target_os = "macos", test))]
mod driver;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(any(target_os = "macos", test))]
mod visual;
#[cfg(target_os = "macos")]
pub use macos::{ports, run_apc64};

#[derive(Debug)]
pub struct Ports {
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
}

/// Indicates that this build contains a hardware backend, regardless of attached devices.
pub const HARDWARE_AVAILABLE: bool = cfg!(target_os = "macos");
#[cfg(target_os = "macos")]
pub const BACKEND: &str = "CoreMIDI (midir)";
#[cfg(not(target_os = "macos"))]
pub const BACKEND: &str = "No hardware backend on this platform";

#[cfg(not(target_os = "macos"))]
pub fn ports() -> Result<Ports, String> {
    Err(BACKEND.to_owned())
}

#[cfg(not(target_os = "macos"))]
pub fn run_apc64(_: &str, _: &str, _: &str, _: pad_runtime::Session) -> Result<(), String> {
    Err(BACKEND.to_owned())
}
