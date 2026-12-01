//! The physical port is owned by one worker. Its render loop reads the
//! newest logical snapshot; the music path never locks around render or I/O.
use pad_runtime::{OutputGrid, Transport, VisualSnapshot};
use std::io;
use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    mpsc::{self, RecvTimeoutError, SyncSender},
    Arc, Mutex,
};
use std::time::{Duration, Instant};

type Latest = Mutex<Option<(VisualSnapshot, Instant, usize)>>;
enum Operation {
    Control(&'static [u8]),
    Stop { blackout: bool },
}
struct Request {
    operation: Operation,
    reply: SyncSender<io::Result<()>>,
}
pub(super) struct Writer {
    requests: SyncSender<Request>,
    latest: Arc<Latest>,
    revision: Arc<AtomicUsize>,
    failed: Arc<AtomicBool>,
    owns_grid: bool,
}

struct Physical<'a, F> {
    output: &'a mut F,
    revision: &'a AtomicUsize,
    expected: usize,
}
impl<F: FnMut(&[u8]) -> io::Result<()>> Transport for Physical<'_, F> {
    fn send_led(&mut self, message: [u8; 3]) -> io::Result<()> {
        if self.revision.load(Ordering::Acquire) != self.expected {
            return Err(io::ErrorKind::Interrupted.into());
        }
        (self.output)(&message)
    }
    fn send_note(&mut self, _: [u8; 3]) -> io::Result<()> {
        Err(io::Error::other(
            "A musical note reached the physical LED sink",
        ))
    }
}

impl Writer {
    pub(super) fn new(
        mut output: impl FnMut(&[u8]) -> io::Result<()> + Send + 'static,
    ) -> io::Result<Self> {
        let (requests, rx) = mpsc::sync_channel::<Request>(4);
        let latest = Arc::new(Latest::new(None));
        let shared = Arc::clone(&latest);
        let failed = Arc::new(AtomicBool::new(false));
        let send_failed = Arc::clone(&failed);
        let revision = Arc::new(AtomicUsize::new(0));
        let generation = Arc::clone(&revision);
        std::thread::Builder::new()
            .name("pad-physical-output".into())
            .spawn(move || {
                let mut grid = OutputGrid::new();
                let mut current = None;
                loop {
                    match rx.recv_timeout(Duration::from_millis(33)) {
                        Ok(Request { operation, reply }) => {
                            let result = match operation {
                                Operation::Control(msg) => output(msg),
                                Operation::Stop { blackout } => {
                                    current = None;
                                    shared.lock().expect("snapshot lock").take();
                                    if blackout {
                                        let mut port = Physical {
                                            output: &mut output,
                                            revision: &generation,
                                            expected: generation.load(Ordering::Acquire),
                                        };
                                        grid.blackout(&mut port)
                                    } else {
                                        Ok(())
                                    }
                                }
                            };
                            let _ = reply.send(result);
                        }
                        Err(RecvTimeoutError::Disconnected) => break,
                        Err(RecvTimeoutError::Timeout) => {
                            if let Some(update) = shared.lock().expect("snapshot lock").take() {
                                current = Some(update);
                            }
                            let Some((snapshot, origin, expected)) = &current else {
                                continue;
                            };
                            if send_failed.load(Ordering::Relaxed) || !snapshot.owns_grid() {
                                continue;
                            }
                            let mut port = Physical {
                                output: &mut output,
                                revision: &generation,
                                expected: *expected,
                            };
                            if let Err(error) =
                                grid.paint(snapshot, origin.elapsed().as_millis() as u64, &mut port)
                            {
                                if error.kind() != io::ErrorKind::Interrupted {
                                    send_failed.store(true, Ordering::Release);
                                }
                            }
                        }
                    }
                }
            })?;
        Ok(Self {
            requests,
            latest,
            revision,
            failed,
            owns_grid: false,
        })
    }
    pub(super) fn check(&self) -> io::Result<()> {
        if self.failed.load(Ordering::Acquire) {
            Err(io::Error::other(
                "Physical LED output failed; stopping the performance.",
            ))
        } else {
            Ok(())
        }
    }
    pub(super) fn publish(&mut self, snapshot: VisualSnapshot, origin: Instant) {
        if self.owns_grid != snapshot.owns_grid() {
            self.owns_grid = snapshot.owns_grid();
            self.revision.fetch_add(1, Ordering::AcqRel);
        }
        let revision = self.revision.load(Ordering::Acquire);
        *self.latest.lock().expect("snapshot lock") = Some((snapshot, origin, revision));
    }
    fn request(&self, operation: Operation) -> io::Result<()> {
        let (reply, rx) = mpsc::sync_channel(1);
        self.requests
            .try_send(Request { operation, reply })
            .map_err(|_| io::Error::other("Physical output worker unavailable"))?;
        rx.recv_timeout(Duration::from_secs(2)).map_err(|e| {
            io::Error::other(format!("Physical MIDI operation did not complete: {e}"))
        })?
    }
    pub(super) fn control(&self, message: &'static [u8]) -> io::Result<()> {
        self.request(Operation::Control(message))
    }
    pub(super) fn stop(&mut self) -> io::Result<()> {
        self.revision.fetch_add(1, Ordering::AcqRel);
        self.request(Operation::Stop {
            blackout: self.owns_grid,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::driver::{run, Hardware};
    use pad_runtime::Session;
    use std::collections::VecDeque;
    use std::sync::atomic::AtomicBool;

    // The physical send deliberately waits for the virtual Note Off. A
    // single-thread render-and-route loop would fail this test by timing out.
    struct Bench {
        writer: Writer,
        receive_count: u8,
        led_started: mpsc::Receiver<()>,
        release_led: SyncSender<()>,
        stop: Arc<AtomicBool>,
        notes: VecDeque<[u8; 3]>,
    }
    impl Transport for Bench {
        fn send_note(&mut self, note: [u8; 3]) -> io::Result<()> {
            self.notes.push_back(note);
            if note[0] == 0x80 {
                self.release_led.try_send(()).map_err(io::Error::other)?;
            }
            Ok(())
        }
        fn send_led(&mut self, _: [u8; 3]) -> io::Result<()> {
            panic!("LED on note dispatch thread")
        }
    }
    impl Hardware for Bench {
        fn device_message(&mut self, msg: &'static [u8]) -> io::Result<()> {
            self.writer.control(msg)
        }
        fn publish(&mut self, snapshot: VisualSnapshot, origin: Instant) {
            self.writer.publish(snapshot, origin)
        }
        fn stop_visuals(&mut self) -> io::Result<()> {
            self.writer.stop()
        }
        fn receive(&mut self, _: Duration) -> io::Result<Option<Vec<u8>>> {
            self.writer.check()?;
            self.receive_count += 1;
            match self.receive_count {
                1 => Ok(Some(vec![
                    0xf0, 0x7e, 0, 6, 2, 0x47, 0x53, 0, 0x19, 1, 2, 1, 6, 0xf7,
                ])),
                2 => Ok(Some(vec![0x96, 0, 90])),
                3 => {
                    self.led_started
                        .recv_timeout(Duration::from_secs(2))
                        .map_err(io::Error::other)?;
                    Ok(Some(vec![0x86, 0, 0]))
                }
                _ => {
                    self.stop.store(true, Ordering::SeqCst);
                    Ok(None)
                }
            }
        }
    }

    #[test]
    fn physical_send_waiting_on_music_cannot_delay_release() {
        let (began, led_started) = mpsc::sync_channel(1);
        let (release_led, waiting) = mpsc::sync_channel(1);
        let mut first = true;
        let writer = Writer::new(move |bytes| {
            if first && bytes.len() == 3 {
                first = false;
                began.try_send(()).unwrap();
                waiting
                    .recv_timeout(Duration::from_secs(2))
                    .map_err(io::Error::other)?;
            }
            Ok(())
        })
        .unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let mut bench = Bench {
            writer,
            receive_count: 0,
            led_started,
            release_led,
            stop: Arc::clone(&stop),
            notes: VecDeque::new(),
        };
        run(&mut bench, Session::new(), || stop.load(Ordering::SeqCst)).unwrap();
        assert_eq!(
            bench.notes.into_iter().collect::<Vec<_>>(),
            [[0x90, 36, 90], [0x80, 36, 0]]
        );
    }
}
