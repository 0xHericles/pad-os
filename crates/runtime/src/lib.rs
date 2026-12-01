//! Native, clock-driven session for the simulator or an already identified
//! APC64. Creating a session performs no I/O. The caller owns port handles,
//! hardware mode negotiation and orderly cleanup before releasing those ports.

pub mod apc64;
mod engine;
mod profile;
pub use engine::{Color, Engine, Frame, PadEvent, Position};
use profile::Display;
pub use profile::{DriverInput, GridProfile};
use std::io;
use std::marker::PhantomData;

pub trait Transport {
    fn send_note(&mut self, note: [u8; 3]) -> io::Result<()>;
    fn send_led(&mut self, led: [u8; 3]) -> io::Result<()>;
}

/// Intended for bounded tests and CLI demonstrations.
#[derive(Default, Debug)]
pub struct RecordingTransport {
    pub notes: Vec<[u8; 3]>,
    pub leds: Vec<[u8; 3]>,
}
impl Transport for RecordingTransport {
    fn send_note(&mut self, note: [u8; 3]) -> io::Result<()> {
        self.notes.push(note);
        Ok(())
    }
    fn send_led(&mut self, led: [u8; 3]) -> io::Result<()> {
        self.leds.push(led);
        Ok(())
    }
}

/// Sink for long-running simulations that consume logical frames directly.
#[derive(Default)]
pub struct DiscardTransport;
impl Transport for DiscardTransport {
    fn send_note(&mut self, _: [u8; 3]) -> io::Result<()> {
        Ok(())
    }
    fn send_led(&mut self, _: [u8; 3]) -> io::Result<()> {
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub base_note: u8,
    /// Musical output channel, numbered 1 to 16.
    pub channel: u8,
    pub color: Color,
    pub duration_ms: u64,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            base_note: 36,
            channel: 1,
            color: Color::new(50, 90, 255),
            duration_ms: 900,
        }
    }
}

/// Default aliases for the first supported grid profile.
pub type Session = DeviceSession<apc64::Apc64>;
pub type OutputGrid = DeviceOutputGrid<apc64::Apc64>;
pub type VisualSnapshot = DeviceVisualSnapshot<apc64::Apc64>;

/// A bounded copy of logical wave state and grid ownership. A visual worker
/// can render this at its own clock time without accessing the musical route.
#[derive(Clone)]
pub struct DeviceVisualSnapshot<P: GridProfile> {
    profile: PhantomData<P>,
    engine: Engine,
    owns_grid: bool,
    generation: u64,
}

impl<P: GridProfile> DeviceVisualSnapshot<P> {
    pub fn owns_grid(&self) -> bool {
        self.owns_grid
    }
}

/// Physical display cache owned by a visual worker. A consumer may discard
/// intermediate snapshots; a mode change still forces a complete repaint.
pub struct DeviceOutputGrid<P: GridProfile> {
    display: Display<P>,
    generation: Option<u64>,
}

impl<P: GridProfile> Default for DeviceOutputGrid<P> {
    fn default() -> Self {
        Self::new()
    }
}
impl<P: GridProfile> DeviceOutputGrid<P> {
    pub fn new() -> Self {
        Self {
            display: Display::new(),
            generation: None,
        }
    }

    pub fn paint(
        &mut self,
        state: &DeviceVisualSnapshot<P>,
        now_ms: u64,
        io: &mut impl Transport,
    ) -> io::Result<()> {
        if !state.owns_grid {
            return Ok(());
        }
        if self.generation != Some(state.generation) {
            self.display.invalidate();
            self.generation = Some(state.generation);
        }
        self.display.paint(&state.engine.frame(now_ms), io)
    }

    /// Clear the grid while the caller still owns it. Do not call after the
    /// physical view has changed or the device has disconnected.
    pub fn blackout(&mut self, io: &mut impl Transport) -> io::Result<()> {
        self.display.paint(&Frame::black(P::WIDTH, P::HEIGHT), io)
    }
}

pub struct DeviceSession<P: GridProfile> {
    settings: Settings,
    engine: Engine,
    display: Display<P>,
    held: Vec<bool>,
    session_view: bool,
    generation: u64,
    stopped: bool,
    hits: u64,
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}
impl Session {
    /// Construct a Session grid. Hardware callers must have already identified
    /// the device and selected the grid on the physical controller.
    pub fn new() -> Self {
        Self::with_settings(Settings::default()).expect("valid default settings")
    }
}
impl<P: GridProfile> DeviceSession<P> {
    pub fn with_settings(settings: Settings) -> io::Result<Self> {
        profile::validate::<P>(settings.base_note)?;
        if !(1..=16).contains(&settings.channel) || !(1..=60_000).contains(&settings.duration_ms) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "expected MIDI channel 1..16, and ripple duration 1..60000 ms",
            ));
        }
        Ok(Self {
            engine: Engine::new(P::WIDTH, P::HEIGHT, settings.color, settings.duration_ms),
            display: Display::new(),
            held: vec![false; profile::cell_count::<P>()],
            session_view: true,
            generation: 0,
            stopped: false,
            hits: 0,
            settings,
        })
    }
    pub fn settings(&self) -> Settings {
        self.settings
    }

    pub fn visual_snapshot(&self) -> DeviceVisualSnapshot<P> {
        DeviceVisualSnapshot {
            profile: PhantomData,
            engine: self.engine.clone(),
            owns_grid: self.session_view && !self.stopped,
            generation: self.generation,
        }
    }

    pub fn frame(&self, now_ms: u64) -> Frame {
        self.engine.frame(now_ms)
    }
    pub fn hit_count(&self) -> u64 {
        self.hits
    }
    pub fn active_notes(&self) -> usize {
        self.held.iter().filter(|h| **h).count()
    }

    /// Pass exactly one complete raw MIDI message including framing bytes.
    /// Input routing never waits for a render tick.
    pub fn process_midi(
        &mut self,
        bytes: &[u8],
        now_ms: u64,
        io: &mut impl Transport,
    ) -> io::Result<()> {
        if self.stopped {
            return Ok(());
        }
        match P::decode(bytes) {
            Some(DriverInput::GridActive(false)) => {
                self.session_view = false;
                self.engine.clear();
                self.release_all(io)
            }
            Some(DriverInput::GridActive(true)) if !self.session_view => {
                self.release_all(io)?;
                self.display.invalidate();
                self.generation = self.generation.wrapping_add(1);
                self.session_view = true;
                Ok(())
            }
            Some(DriverInput::Pad(event)) if self.session_view => {
                self.process_pad(event, now_ms, io)
            }
            _ => Ok(()),
        }
    }

    /// Route a normalized pad event from a device or simulator. Positions
    /// outside this session's grid are ignored.
    pub fn process_pad(
        &mut self,
        event: PadEvent,
        now_ms: u64,
        io: &mut impl Transport,
    ) -> io::Result<()> {
        if self.stopped || !self.session_view {
            return Ok(());
        }
        let (position, velocity) = match event {
            PadEvent::Pressed { position, velocity } if velocity <= 127 => (position, velocity),
            PadEvent::Released { position } => (position, 0),
            _ => return Ok(()),
        };
        let Some(pad) = P::cell(position)
            .filter(|id| usize::from(*id) < self.held.len() && P::position(*id) == Some(position))
        else {
            return Ok(());
        };
        if velocity == 0 {
            return self.release_one(pad, io);
        }
        if self.held[usize::from(pad)] {
            return Ok(());
        }
        // A failed write may have partially reached the device. Mark it before
        // sending, so cleanup can always issue the matching release.
        self.held[usize::from(pad)] = true;
        io.send_note([
            0x90 + (self.settings.channel - 1),
            self.settings.base_note + pad,
            velocity,
        ])?;
        self.hits = self.hits.saturating_add(1);
        self.engine.trigger(position, velocity, now_ms);
        Ok(())
    }

    pub fn tick(&mut self, now_ms: u64, io: &mut impl Transport) -> io::Result<()> {
        if self.session_view && !self.stopped {
            self.display.paint(&self.engine.frame(now_ms), io)?;
        }
        Ok(())
    }

    fn release_one(&mut self, pad: u8, io: &mut impl Transport) -> io::Result<()> {
        if self.held[usize::from(pad)] {
            io.send_note([
                0x80 + (self.settings.channel - 1),
                self.settings.base_note + pad,
                0,
            ])?;
            self.held[usize::from(pad)] = false;
        }
        Ok(())
    }

    fn release_all(&mut self, io: &mut impl Transport) -> io::Result<()> {
        let mut error = None;
        for pad in 0..self.held.len() as u8 {
            if let Err(e) = self.release_one(pad, io) {
                error.get_or_insert(e);
            }
        }
        error.map_or(Ok(()), Err)
    }

    /// Stop animation and send pending releases, even if the physical device
    /// is already gone. A new physical connection requires a new session.
    pub fn disconnect(&mut self, io: &mut impl Transport) -> io::Result<()> {
        self.stopped = true;
        self.session_view = false;
        self.engine.clear();
        self.release_all(io)
    }

    /// Release notes before clearing the owned LED grid. Both operations are
    /// attempted on failure. Repeated calls retry pending writes.
    pub fn shutdown(&mut self, io: &mut impl Transport) -> io::Result<()> {
        self.stopped = true;
        self.engine.clear();
        let notes = self.release_all(io);
        let leds = if self.session_view {
            self.display.paint(&self.engine.frame(0), io)
        } else {
            Ok(())
        };
        notes.and(leds)
    }
}
