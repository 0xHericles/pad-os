//! APC64 DAW/Session grid profile. Handshake and port ownership belong to
//! the native adapter. This module never emits SysEx.
use crate::{Color, DriverInput, GridProfile, PadEvent, Position};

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

pub type Input = DriverInput;

pub fn decode(bytes: &[u8]) -> Option<Input> {
    match bytes {
        [0xf0, 0x47, 0, 0x53, 0x19, 0, 1, mode @ 0..=127, 0xf7] => {
            Some(Input::GridActive(*mode == 0))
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

/// APC64 profile used by the default session and physical adapter.
#[derive(Clone, Copy)]
pub struct Apc64;
impl GridProfile for Apc64 {
    const WIDTH: u8 = WIDTH;
    const HEIGHT: u8 = HEIGHT;
    fn position(cell: u8) -> Option<Position> {
        position(cell)
    }
    fn cell(pos: Position) -> Option<u8> {
        pad_id(pos)
    }
    fn decode(msg: &[u8]) -> Option<DriverInput> {
        decode(msg)
    }
    fn encode_led(cell: u8, color: Color) -> Option<[u8; 3]> {
        encode_led(cell, color)
    }
}
