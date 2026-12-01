//! A synthetic 3x2 row-major device; all transport traffic stays in memory.
use pad_runtime::{
    Color, DeviceOutputGrid, DeviceSession, DriverInput, GridProfile, PadEvent, Position,
    RecordingTransport, Settings,
};

struct VirtualGrid;
impl GridProfile for VirtualGrid {
    const WIDTH: u8 = 3;
    const HEIGHT: u8 = 2;

    fn position(cell: u8) -> Option<Position> {
        (cell < 6).then_some(Position {
            x: cell % 3,
            y: cell / 3,
        })
    }
    fn cell(pos: Position) -> Option<u8> {
        (pos.x < 3 && pos.y < 2).then(|| pos.y * 3 + pos.x)
    }
    fn decode(msg: &[u8]) -> Option<DriverInput> {
        match msg {
            [0x91, key @ 60..=65, velocity @ 0..=127] => {
                let position = Self::position(key - 60)?;
                Some(DriverInput::Pad(if *velocity == 0 {
                    PadEvent::Released { position }
                } else {
                    PadEvent::Pressed {
                        position,
                        velocity: *velocity,
                    }
                }))
            }
            _ => None,
        }
    }
    fn encode_led(cell: u8, rgb: Color) -> Option<[u8; 3]> {
        Self::position(cell)?;
        Some([0xb2, 20 + cell, rgb.r.max(rgb.g).max(rgb.b) / 2])
    }
}

#[test]
fn second_profile_drives_music_and_visual_output_with_its_own_geometry_and_codec() {
    let settings = Settings {
        base_note: 120,
        ..Settings::default()
    };
    let mut session = DeviceSession::<VirtualGrid>::with_settings(settings).unwrap();
    let mut music = RecordingTransport::default();
    let mut display = RecordingTransport::default();
    session
        .process_midi(&[0x96, 0, 127], 0, &mut music)
        .unwrap(); // irrelevant to this profile
    session
        .process_midi(&[0x91, 65, 127], 0, &mut music)
        .unwrap();
    let frame = session.frame(0);
    assert_eq!((frame.width(), frame.height()), (3, 2));
    assert_eq!(frame.get(Position { x: 2, y: 1 }), Some(settings.color));
    let mut grid = DeviceOutputGrid::<VirtualGrid>::new();
    grid.paint(&session.visual_snapshot(), 0, &mut display)
        .unwrap();
    grid.paint(&session.visual_snapshot(), 0, &mut display)
        .unwrap();
    assert_eq!(display.leds.len(), 6);
    assert_eq!(display.leds[5], [0xb2, 25, 127]);
    session.process_midi(&[0x91, 65, 0], 1, &mut music).unwrap();
    assert_eq!(music.notes, [[0x90, 125, 127], [0x80, 125, 0]]);
    assert!(music.leds.is_empty() && display.notes.is_empty());
    assert!(DeviceSession::<VirtualGrid>::with_settings(Settings {
        base_note: 123,
        ..settings
    })
    .is_err());
}
