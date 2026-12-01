//! APC64 DAW/Session grid profile. Handshake and port ownership belong to
//! the native adapter. This module never emits SysEx.
use crate::{Color, Frame, PadEvent, Position, Transport};
use std::io;

pub const WIDTH: u8 = 8;
pub const HEIGHT: u8 = 8;
pub const PAD_COUNT: usize = 64;

pub fn position(pad: u8) -> Option<Position> {
    (pad < 64).then(|| Position {
        x: pad % WIDTH,
        y: HEIGHT - 1 - pad / WIDTH,
    })
}

pub fn pad_id(position: Position) -> Option<u8> {
    (position.x < WIDTH && position.y < HEIGHT)
        .then(|| (HEIGHT - 1 - position.y) * WIDTH + position.x)
}

pub enum Input {
    Pad(PadEvent),
    SessionView(bool),
}

pub fn decode(bytes: &[u8]) -> Option<Input> {
    match bytes {
        [0xf0, 0x47, 0, 0x53, 0x19, 0, 1, mode @ 0..=127, 0xf7] => {
            Some(Input::SessionView(*mode == 0))
        }
        [status @ (0x86 | 0x96), pad, velocity @ 0..=127] => {
            let position = position(*pad)?;
            Some(Input::Pad(if *status == 0x96 && *velocity > 0 {
                PadEvent::Pressed {
                    position,
                    velocity: *velocity,
                }
            } else {
                PadEvent::Released { position }
            }))
        }
        _ => None,
    }
}

/// Approximate a logical RGB value using a subset of documented palette
/// indices. Normalize hue separately so dark saturated colors retain hue.
pub fn encode_led(pad: u8, color: Color) -> Option<[u8; 3]> {
    position(pad)?;
    let peak = color.r.max(color.g).max(color.b);
    if peak < 4 {
        return Some([0x90, pad, 0]);
    }
    let scaled = |v| i32::from(v) * 255 / i32::from(peak);
    let palette = [
        (3, [255, 255, 255]),
        (5, [255, 0, 0]),
        (9, [255, 128, 0]),
        (13, [255, 255, 0]),
        (21, [0, 255, 0]),
        (45, [0, 0, 255]),
    ];
    let (index, _) = palette.iter().min_by_key(|(_, rgb)| {
        let delta = [
            scaled(color.r) - rgb[0],
            scaled(color.g) - rgb[1],
            scaled(color.b) - rgb[2],
        ];
        delta.iter().map(|v| v * v).sum::<i32>()
    })?;
    let channel = match peak {
        0..=47 => 0,
        48..=95 => 2,
        96..=175 => 4,
        _ => 6,
    };
    Some([0x90 | channel, pad, *index])
}

/// Cache encoded output, since two distinct logical colors can produce the
/// same physical palette index and brightness. Commit each successful send.
pub(crate) struct Display {
    last: [Option<[u8; 3]>; PAD_COUNT],
}

impl Display {
    pub(crate) fn new() -> Self {
        Self {
            last: [None; PAD_COUNT],
        }
    }
    pub(crate) fn invalidate(&mut self) {
        self.last.fill(None);
    }
    pub(crate) fn paint(&mut self, frame: &Frame, port: &mut impl Transport) -> io::Result<()> {
        for pad in 0..PAD_COUNT as u8 {
            let pos = position(pad).expect("valid grid index");
            let message = encode_led(pad, frame.get(pos).expect("APC64 grid dimensions"))
                .expect("valid grid index");
            let last = &mut self.last[usize::from(pad)];
            if *last != Some(message) {
                port.send_led(message)?;
                *last = Some(message);
            }
        }
        Ok(())
    }
}
