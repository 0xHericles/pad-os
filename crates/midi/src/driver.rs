//! The physical session state machine also runs against fake transports in tests.
use pad_runtime::{Session, Transport, VisualSnapshot};
use std::io;
use std::time::{Duration, Instant};

pub(super) const IDENTITY: &[u8] = &[0xf0, 0x7e, 0x7f, 6, 1, 0xf7];
const DAW_ON: &[u8] = &[0xf0, 0x47, 0, 0x53, 0x1c, 0, 1, 1, 0xf7];
const SET_SESSION: &[u8] = &[0xf0, 0x47, 0, 0x53, 0x19, 0, 1, 0, 0xf7];
const DAW_OFF: &[u8] = &[0xf0, 0x47, 0, 0x53, 0x1c, 0, 1, 0, 0xf7];

pub(super) trait Hardware: Transport {
    fn device_message(&mut self, message: &'static [u8]) -> io::Result<()>;
    fn publish(&mut self, snapshot: VisualSnapshot, origin: Instant);
    fn stop_visuals(&mut self) -> io::Result<()>;
    fn receive(&mut self, timeout: Duration) -> io::Result<Option<Vec<u8>>>;
}

pub(super) fn check_routes(input: &str, output: &str, destination: &str) -> Result<(), String> {
    for endpoint in [input, output] {
        let n = endpoint.to_ascii_lowercase().replace("apc 64", "apc64");
        let tokens: Vec<_> = n.split(|c: char| !c.is_ascii_alphanumeric()).collect();
        if !tokens.contains(&"apc64")
            || !(n == "apc64" || tokens.contains(&"daw"))
            || ["notes", "midi", "custom", "iac"]
                .iter()
                .any(|t| tokens.contains(t))
        {
            return Err(format!("Expected an exact APC64 DAW endpoint, found {endpoint:?}. Use pad devices to list names."));
        }
    }
    if output == destination
        || input == destination
        || !destination.starts_with("IAC ")
        || destination.to_ascii_lowercase().contains("apc64")
    {
        return Err("Select a separate IAC bus for notes (for example IAC Driver PAD OS).".into());
    }
    Ok(())
}

fn firmware(message: &[u8]) -> Option<[u8; 4]> {
    if message.len() < 14
        || message[0..2] != [0xf0, 0x7e]
        || message[3..9] != [0x06, 0x02, 0x47, 0x53, 0x00, 0x19]
        || message.last() != Some(&0xf7)
        || message[1..message.len() - 1].iter().any(|b| *b > 127)
    {
        return None;
    }
    Some([message[9], message[10], message[11], message[12]])
}

fn identify(host: &mut impl Hardware, stop: &impl Fn() -> bool) -> io::Result<bool> {
    let deadline = Instant::now() + Duration::from_millis(2500);
    host.device_message(IDENTITY)?;
    while !stop() && Instant::now() < deadline {
        if let Some(msg) = host.receive(Duration::from_millis(25))? {
            match firmware(&msg) {
                Some([1, 2, 1, 6]) => return Ok(true),
                Some([a, b, c, d]) => {
                    return Err(io::Error::other(format!(
                        "Unverified APC64 firmware {a}.{b}.{c}.{d}; no mode change sent."
                    )))
                }
                None => {}
            }
        }
    }
    if stop() {
        Ok(false)
    } else {
        Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "No verified APC64 identity reply. Check both DAW endpoints; no mode change sent.",
        ))
    }
}

fn perform(
    host: &mut impl Hardware,
    session: &mut Session,
    stop: &impl Fn() -> bool,
) -> io::Result<()> {
    let start = Instant::now();
    host.publish(session.visual_snapshot(), start);
    while !stop() {
        if let Some(msg) = host.receive(Duration::from_millis(20))? {
            session.process_midi(&msg, start.elapsed().as_millis() as u64, host)?;
            host.publish(session.visual_snapshot(), start);
        }
    }
    Ok(())
}

pub(super) fn run(
    host: &mut impl Hardware,
    mut session: Session,
    stop: impl Fn() -> bool,
) -> io::Result<()> {
    if stop() || !identify(host, &stop)? || stop() {
        return Ok(());
    }
    // All cleanup paths below follow successful identity verification. An OS error
    // during the first send may occur after the bytes have already left the host.
    if let Err(error) = host
        .device_message(DAW_ON)
        .and_then(|_| host.device_message(SET_SESSION))
    {
        // Grid ownership was never established. Only try to leave DAW mode.
        return match host.device_message(DAW_OFF) {
            Ok(()) => Err(error),
            Err(restore) => Err(io::Error::other(format!(
                "{error}; restoring DAW mode also failed: {restore}"
            ))),
        };
    }
    let result = perform(host, &mut session, &stop);
    // Release instruments before waiting for a pending CoreMIDI LED send.
    let release = session.disconnect(host);
    let retry = if release.is_err() {
        session.disconnect(host)
    } else {
        Ok(())
    };
    let shutdown = host.stop_visuals();
    let restore = host.device_message(DAW_OFF);
    result.and(release).and(retry).and(shutdown).and(restore)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::collections::VecDeque;
    use std::rc::Rc;

    #[derive(Default)]
    struct Fake {
        input: VecDeque<Vec<u8>>,
        control: Vec<Vec<u8>>,
        notes: Vec<[u8; 3]>,
        stopped: Rc<Cell<bool>>,
        fail_session: bool,
        led_messages: usize,
    }
    impl Transport for Fake {
        fn send_note(&mut self, note: [u8; 3]) -> io::Result<()> {
            self.notes.push(note);
            Ok(())
        }
        fn send_led(&mut self, _: [u8; 3]) -> io::Result<()> {
            self.led_messages += 1;
            Ok(())
        }
    }
    impl Hardware for Fake {
        fn publish(&mut self, _: VisualSnapshot, _: Instant) {}
        fn stop_visuals(&mut self) -> io::Result<()> {
            Ok(())
        }
        fn device_message(&mut self, data: &'static [u8]) -> io::Result<()> {
            self.control.push(data.to_vec());
            if self.fail_session && data == SET_SESSION {
                return Err(io::Error::other("disconnected"));
            }
            Ok(())
        }
        fn receive(&mut self, _: Duration) -> io::Result<Option<Vec<u8>>> {
            if self.input.is_empty() {
                self.stopped.set(true);
            }
            Ok(self.input.pop_front())
        }
    }
    fn reply(fw: [u8; 4]) -> Vec<u8> {
        let mut msg = vec![0xf0, 0x7e, 0, 6, 2, 0x47, 0x53, 0, 0x19];
        msg.extend(fw);
        msg.push(0xf7);
        msg
    }
    fn run_fake(host: &mut Fake) -> io::Result<()> {
        let stop = Rc::clone(&host.stopped);
        run(host, Session::new(), move || stop.get())
    }

    #[test]
    fn firmware_must_match_before_any_mode_command() {
        let mut host = Fake::default();
        host.input.push_back(reply([1, 2, 3, 4]));
        assert!(run_fake(&mut host).is_err());
        assert_eq!(host.control, [IDENTITY]);
        let mut wrong = reply([1, 2, 1, 6]);
        wrong[6] = 0x54;
        assert!(firmware(&wrong).is_none());
        assert!(firmware(&[0xf0, 0xf7]).is_none());
    }
    #[test]
    fn verifies_before_entering_and_releases_held_notes_on_exit() {
        let mut host = Fake::default();
        host.input.extend([reply([1, 2, 1, 6]), vec![0x96, 0, 85]]);
        run_fake(&mut host).unwrap();
        assert_eq!(host.control, [IDENTITY, DAW_ON, SET_SESSION, DAW_OFF]);
        assert_eq!(host.notes, [[0x90, 36, 85], [0x80, 36, 0]]);
    }
    #[test]
    fn rolls_back_partial_start() {
        let mut host = Fake {
            fail_session: true,
            ..Default::default()
        };
        host.input.push_back(reply([1, 2, 1, 6]));
        assert!(run_fake(&mut host).is_err());
        assert_eq!(host.control.last().unwrap(), DAW_OFF);
        assert_eq!(host.led_messages, 0);
    }
    #[test]
    fn restricts_physical_and_virtual_routes() {
        assert!(check_routes("APC64 DAW", "APC64 DAW", "IAC Driver PAD OS").is_ok());
        assert!(check_routes("APC64 Notes", "APC64 DAW", "IAC Driver PAD OS").is_err());
        assert!(check_routes("APC64 DAW", "APC64 DAW", "APC64 DAW").is_err());
        assert!(check_routes("APC64 DAW", "APC64 DAW", "Other Controller").is_err());
    }
}
