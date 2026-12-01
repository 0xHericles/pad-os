//! Profile contract for bounded rectangular MIDI grids.
use crate::{Color, Frame, PadEvent, Position, Transport};
use std::{io, marker::PhantomData};

pub enum DriverInput {
    Pad(PadEvent),
    /// True when the runtime owns this grid for rendering and routing.
    GridActive(bool),
}

/// Cell identifiers must form a contiguous range starting at zero and map
/// bijectively to grid positions. A profile may translate wire identifiers
/// into a different internal order. Musical note offsets follow the cell IDs.
pub trait GridProfile {
    const WIDTH: u8;
    const HEIGHT: u8;
    fn position(cell: u8) -> Option<Position>;
    fn cell(position: Position) -> Option<u8>;
    fn decode(message: &[u8]) -> Option<DriverInput>;
    fn encode_led(cell: u8, color: Color) -> Option<[u8; 3]>;
}

pub(crate) fn cell_count<P: GridProfile>() -> usize {
    usize::from(P::WIDTH) * usize::from(P::HEIGHT)
}

pub(crate) fn validate<P: GridProfile>(base_note: u8) -> io::Result<()> {
    let count = cell_count::<P>();
    if count == 0 || usize::from(base_note) + count > 128 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "grid and base note must fit MIDI notes 0..127",
        ));
    }
    for id in 0..count as u8 {
        if !P::position(id)
            .is_some_and(|p| p.x < P::WIDTH && p.y < P::HEIGHT && P::cell(p) == Some(id))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "profile coordinates must map to unique in-grid cells",
            ));
        }
    }
    Ok(())
}

/// Cache encoded messages so two logical colors mapping to the same hardware
/// state cost no additional writes. Record a change only after a successful send.
pub(crate) struct Display<P: GridProfile> {
    last: Vec<Option<[u8; 3]>>,
    profile: PhantomData<P>,
}
impl<P: GridProfile> Display<P> {
    pub(crate) fn new() -> Self {
        Self {
            last: vec![None; cell_count::<P>()],
            profile: PhantomData,
        }
    }
    pub(crate) fn invalidate(&mut self) {
        self.last.fill(None);
    }
    pub(crate) fn paint(&mut self, frame: &Frame, io: &mut impl Transport) -> io::Result<()> {
        for (cell, last) in self.last.iter_mut().enumerate() {
            let cell =
                u8::try_from(cell).map_err(|_| io::Error::other("invalid profile cell ID"))?;
            let message = P::position(cell)
                .and_then(|pos| frame.get(pos))
                .and_then(|color| P::encode_led(cell, color))
                .ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        "profile could not encode a grid cell",
                    )
                })?;
            if *last != Some(message) {
                io.send_led(message)?;
                *last = Some(message);
            }
        }
        Ok(())
    }
}
