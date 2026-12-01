use pad_runtime::{
    apc64, Color, Engine, Position, RecordingTransport, Session, Settings, Transport,
};
use std::io;

const LEAVE: [u8; 9] = [0xf0, 0x47, 0, 0x53, 0x19, 0, 1, 1, 0xf7];
const ENTER: [u8; 9] = [0xf0, 0x47, 0, 0x53, 0x19, 0, 1, 0, 0xf7];

#[test]
fn independent_note_and_visual_paths_reject_repeats() {
    let (mut s, mut io) = (Session::new(), RecordingTransport::default());
    s.process_midi(&[0x96, 0, 110], 0, &mut io).unwrap();
    s.process_midi(&[0x96, 0, 120], 1, &mut io).unwrap();
    assert_eq!(io.notes, [[0x90, 36, 110]]);
    assert!(io.leds.is_empty());
    assert_eq!(s.hit_count(), 1);
    s.tick(1, &mut io).unwrap();
    assert_eq!(io.leds.len(), 64);
    assert!(io.leds.iter().any(|m| m[1] == 0 && m[2] > 0));
    s.tick(1, &mut io).unwrap();
    assert_eq!(io.leds.len(), 64);
    s.tick(110, &mut io).unwrap();
    assert!(io.leds.len() > 64);
    s.process_midi(&[0x96, 0, 0], 125, &mut io).unwrap();
    s.process_midi(&[0x86, 0, 14], 126, &mut io).unwrap();
    assert_eq!(io.notes, [[0x90, 36, 110], [0x80, 36, 0]]);
}

#[test]
fn session_switch_releases_both_notes_and_invalidates_every_led() {
    let (mut s, mut io) = (Session::new(), RecordingTransport::default());
    for pad in [0, 63] {
        s.process_midi(&[0x96, pad, 127], 0, &mut io).unwrap();
    }
    s.tick(1, &mut io).unwrap();
    io.leds.clear();
    s.process_midi(&LEAVE, 2, &mut io).unwrap();
    s.process_midi(&[0x96, 2, 100], 3, &mut io).unwrap();
    s.tick(4, &mut io).unwrap();
    assert!(io.leds.is_empty());
    assert_eq!(
        io.notes,
        [
            [0x90, 36, 127],
            [0x90, 99, 127],
            [0x80, 36, 0],
            [0x80, 99, 0]
        ]
    );
    s.process_midi(&ENTER, 5, &mut io).unwrap();
    s.tick(5, &mut io).unwrap();
    assert_eq!(io.leds, (0..64).map(|i| [0x90, i, 0]).collect::<Vec<_>>());
}

#[test]
fn disconnect_releases_notes_without_contacting_missing_controller() {
    let (mut s, mut io) = (Session::new(), RecordingTransport::default());
    s.process_midi(&[0x96, 1, 102], 0, &mut io).unwrap();
    s.disconnect(&mut io).unwrap();
    s.tick(30, &mut io).unwrap();
    s.process_midi(&ENTER, 31, &mut io).unwrap();
    s.process_midi(&[0x96, 2, 100], 32, &mut io).unwrap();
    s.shutdown(&mut io).unwrap();
    assert_eq!(io.notes, [[0x90, 37, 102], [0x80, 37, 0]]);
    assert!(io.leds.is_empty());
}

#[test]
fn malformed_and_unrelated_input_never_routes() {
    let (mut s, mut io) = (Session::new(), RecordingTransport::default());
    for bytes in [
        &[0x96, 0][..],
        &[0x96, 0, 128],
        &[0x96, 64, 1],
        &[0x90, 0, 127],
        &[0xB6, 0, 127],
        &[0xf8],
        &[0xf0, 0x47, 0x14, 0xf7],
    ] {
        s.process_midi(bytes, 0, &mut io).unwrap();
    }
    assert!(io.notes.is_empty());
    assert_eq!(s.hit_count(), 0);
    assert!(s.frame(0).pixels().iter().all(|p| *p == Color::default()));
}

#[test]
fn independent_grid_engine_composes_waves_and_expires_deterministically() {
    let color = Color::new(255, 64, 8);
    let mut engine = Engine::new(4, 3, color, 600);
    engine.trigger(Position { x: 0, y: 0 }, 127, 100);
    engine.trigger(Position { x: 3, y: 2 }, 127, 100);
    let at_origin = engine.frame(100);
    assert_eq!(at_origin.width(), 4);
    assert_eq!(at_origin.height(), 3);
    assert_eq!(at_origin.get(Position { x: 0, y: 0 }), Some(color));
    assert_eq!(at_origin.get(Position { x: 3, y: 2 }), Some(color));
    let grown = engine.frame(260);
    assert_ne!(grown, at_origin);
    assert_eq!(grown, engine.frame(260));
    assert!(engine
        .frame(700)
        .pixels()
        .iter()
        .all(|p| *p == Color::default()));
    for pad in 0..64 {
        assert_eq!(apc64::pad_id(apc64::position(pad).unwrap()), Some(pad));
    }
    assert!(apc64::position(64).is_none());
}

#[test]
fn shutdown_continues_cleanup_on_error_and_is_retryable() {
    #[derive(Default)]
    struct Flaky {
        io: RecordingTransport,
        fail_note: bool,
    }
    impl Transport for Flaky {
        fn send_note(&mut self, m: [u8; 3]) -> io::Result<()> {
            if m[0] == 0x80 && std::mem::take(&mut self.fail_note) {
                return Err(io::ErrorKind::BrokenPipe.into());
            }
            self.io.send_note(m)
        }
        fn send_led(&mut self, m: [u8; 3]) -> io::Result<()> {
            self.io.send_led(m)
        }
    }
    let (mut s, mut io) = (Session::new(), Flaky::default());
    for pad in [3, 4] {
        s.process_midi(&[0x96, pad, 99], 0, &mut io).unwrap();
    }
    io.fail_note = true;
    assert!(s.shutdown(&mut io).is_err());
    assert_eq!(io.io.notes.last(), Some(&[0x80, 40, 0]));
    assert_eq!(io.io.leds.len(), 64);
    assert_eq!(s.active_notes(), 1);
    s.shutdown(&mut io).unwrap();
    s.shutdown(&mut io).unwrap();
    assert_eq!(io.io.notes.last(), Some(&[0x80, 39, 0]));
    assert_eq!(io.io.notes.len(), 4);
    assert_eq!(s.active_notes(), 0);
    assert_eq!(io.io.leds.len(), 64);
}

#[test]
fn valid_settings_map_upper_note_and_channel_without_overflow() {
    let cfg = Settings {
        base_note: 64,
        channel: 16,
        ..Settings::default()
    };
    let (mut s, mut io) = (
        Session::with_settings(cfg).unwrap(),
        RecordingTransport::default(),
    );
    s.process_midi(&[0x96, 63, 88], 0, &mut io).unwrap();
    s.shutdown(&mut io).unwrap();
    assert_eq!(io.notes, [[0x9f, 127, 88], [0x8f, 127, 0]]);
    assert!(Session::with_settings(Settings {
        base_note: 65,
        ..cfg
    })
    .is_err());
    assert!(Session::with_settings(Settings {
        duration_ms: 0,
        ..cfg
    })
    .is_err());
}

#[test]
fn failed_visual_write_is_retried_without_delaying_note_release() {
    struct BusyDisplay {
        writes: RecordingTransport,
        block: bool,
    }
    impl Transport for BusyDisplay {
        fn send_note(&mut self, message: [u8; 3]) -> io::Result<()> {
            self.writes.send_note(message)
        }
        fn send_led(&mut self, message: [u8; 3]) -> io::Result<()> {
            if self.block && message[1] == 11 {
                return Err(io::ErrorKind::WouldBlock.into());
            }
            self.writes.send_led(message)
        }
    }
    let mut io = BusyDisplay {
        writes: RecordingTransport::default(),
        block: true,
    };
    let mut session = Session::new();
    session.process_midi(&[0x96, 1, 100], 0, &mut io).unwrap();
    assert_eq!(
        session.tick(0, &mut io).unwrap_err().kind(),
        io::ErrorKind::WouldBlock
    );
    assert_eq!(io.writes.leds.len(), 11);
    session.process_midi(&[0x86, 1, 0], 1, &mut io).unwrap();
    assert_eq!(io.writes.notes, [[0x90, 37, 100], [0x80, 37, 0]]);
    io.block = false;
    session.tick(0, &mut io).unwrap();
    assert_eq!(io.writes.leds.len(), 64);
    assert_eq!(io.writes.leds[11][1], 11);
}

#[test]
fn rapid_input_releases_every_note_without_any_render_ticks() {
    let (mut session, mut io) = (Session::new(), RecordingTransport::default());
    for now in 0..4096_u64 {
        let pad = (now % 64) as u8;
        session
            .process_midi(&[0x96, pad, 100], now, &mut io)
            .unwrap();
        session
            .process_midi(&[0x96, pad, 100], now, &mut io)
            .unwrap();
        session.process_midi(&[0x96, pad, 0], now, &mut io).unwrap();
    }
    assert_eq!(session.active_notes(), 0);
    assert_eq!(session.hit_count(), 4096);
    assert_eq!(io.notes.len(), 8192);
    assert!(io.leds.is_empty());
    for pair in io.notes.as_chunks::<2>().0 {
        assert_eq!(pair[0][0], 0x90);
        assert_eq!(pair[1], [0x80, pair[0][1], 0]);
    }
}

#[test]
fn logical_frame_diff_handles_first_frame_no_change_and_resized_grids() {
    let color = Color::new(0, 255, 0);
    let mut engine = Engine::new(5, 2, color, 1000);
    let before = engine.frame(0);
    assert_eq!(before.changes(None).count(), 10);
    assert_eq!(before.changes(Some(&before)).count(), 0);
    let pos = Position { x: 2, y: 1 };
    engine.trigger(pos, 127, 0);
    let after = engine.frame(0);
    assert_eq!(
        after.changes(Some(&before)).collect::<Vec<_>>(),
        vec![(pos, color)]
    );
    let resized = Engine::new(3, 3, color, 100).frame(0);
    assert_eq!(after.changes(Some(&resized)).count(), 10);
}

#[test]
fn independent_visual_worker_accepts_latest_snapshot_after_skipped_mode_changes() {
    use pad_runtime::OutputGrid;
    let mut grid = OutputGrid::new();
    let (mut session, mut io) = (Session::new(), RecordingTransport::default());
    session.process_midi(&[0x96, 0, 110], 0, &mut io).unwrap();
    let first = session.visual_snapshot();
    grid.paint(&first, 0, &mut io).unwrap();
    assert_eq!(io.leds.len(), 64);
    assert!(io.leds[0][2] > 0);
    io.leds.clear();

    session.process_midi(&LEAVE, 5, &mut io).unwrap();
    let away = session.visual_snapshot();
    assert!(!away.owns_grid());
    grid.paint(&away, 6, &mut io).unwrap();
    assert!(io.leds.is_empty());
    session.process_midi(&ENTER, 10, &mut io).unwrap();
    session.process_midi(&LEAVE, 15, &mut io).unwrap();
    session.process_midi(&ENTER, 20, &mut io).unwrap();
    // Intermediate snapshots were dropped, including both transitions.
    grid.paint(&session.visual_snapshot(), 21, &mut io).unwrap();
    assert_eq!(io.leds, (0..64).map(|i| [0x90, i, 0]).collect::<Vec<_>>());
    assert_eq!(io.notes, [[0x90, 36, 110], [0x80, 36, 0]]);
}

#[test]
fn stalled_visual_output_can_never_hold_the_musical_session() {
    use pad_runtime::OutputGrid;
    use std::sync::mpsc;
    use std::time::Duration;

    struct Stalled {
        started: Option<mpsc::Sender<()>>,
        resume: mpsc::Receiver<()>,
    }
    impl Transport for Stalled {
        fn send_note(&mut self, _: [u8; 3]) -> io::Result<()> {
            panic!("visual worker must not route notes");
        }
        fn send_led(&mut self, _: [u8; 3]) -> io::Result<()> {
            if let Some(started) = self.started.take() {
                started.send(()).unwrap();
                self.resume.recv_timeout(Duration::from_secs(3)).unwrap();
            }
            Ok(())
        }
    }
    let (started_tx, started_rx) = mpsc::channel();
    let (resume_tx, resume_rx) = mpsc::channel();
    let (mut s, mut io) = (Session::new(), RecordingTransport::default());
    s.process_midi(&[0x96, 0, 110], 0, &mut io).unwrap();
    let visual = s.visual_snapshot();
    let worker = std::thread::spawn(move || {
        let mut port = Stalled {
            started: Some(started_tx),
            resume: resume_rx,
        };
        let mut grid = OutputGrid::new();
        grid.paint(&visual, 0, &mut port).unwrap();
        grid.blackout(&mut port).unwrap();
    });
    started_rx.recv_timeout(Duration::from_secs(3)).unwrap();
    s.process_midi(&[0x86, 0, 0], 10, &mut io).unwrap();
    assert_eq!(io.notes, [[0x90, 36, 110], [0x80, 36, 0]]);
    resume_tx.send(()).unwrap();
    worker.join().unwrap();
}
