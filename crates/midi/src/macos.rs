use super::driver::{check_routes, run, Hardware};
use super::{visual::Writer, Ports};
use midir::{
    MidiIO, MidiInput, MidiInputConnection, MidiInputPort, MidiOutput, MidiOutputConnection,
    MidiOutputPort,
};
use pad_runtime::{Session, Transport, VisualSnapshot};
use std::fs::OpenOptions;
use std::io;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc::{self, Receiver, RecvTimeoutError},
    Arc, OnceLock,
};
use std::time::{Duration, Instant};

fn names<T: MidiIO>(midi: &T) -> Result<Vec<String>, String> {
    midi.ports()
        .iter()
        .map(|p| midi.port_name(p).map_err(|e| e.to_string()))
        .collect()
}

fn exact<T: MidiIO>(midi: &T, name: &str) -> Result<T::Port, String> {
    let mut matches = Vec::new();
    for p in midi.ports() {
        if midi.port_name(&p).map_err(|e| e.to_string())? == name {
            matches.push(p);
        }
    }
    match matches.len() {
        1 => Ok(matches.pop().unwrap()),
        0 => Err(format!(
            "No endpoint with the exact name {name:?}. Run pad devices."
        )),
        _ => Err(format!(
            "Multiple endpoints have the name {name:?}. Make the names unique in Audio MIDI Setup."
        )),
    }
}
fn input_client() -> Result<MidiInput, String> {
    MidiInput::new("PAD OS input").map_err(|e| e.to_string())
}
fn output_client() -> Result<MidiOutput, String> {
    MidiOutput::new("PAD OS output").map_err(|e| e.to_string())
}
pub fn ports() -> Result<Ports, String> {
    Ok(Ports {
        inputs: names(&input_client()?)?,
        outputs: names(&output_client()?)?,
    })
}

struct Native {
    rx: Receiver<Vec<u8>>,
    overflow: Arc<AtomicBool>,
    _input: MidiInputConnection<()>,
    physical: Writer,
    music: MidiOutputConnection,
    sources: MidiInput,
    destinations: MidiOutput,
    input_id: MidiInputPort,
    physical_id: MidiOutputPort,
    music_id: MidiOutputPort,
    check_due: Instant,
}

impl Transport for Native {
    fn send_note(&mut self, msg: [u8; 3]) -> io::Result<()> {
        self.music.send(&msg).map_err(io::Error::other)
    }
    fn send_led(&mut self, _: [u8; 3]) -> io::Result<()> {
        Err(io::Error::other(
            "LED message reached the musical dispatch thread",
        ))
    }
}

impl Hardware for Native {
    fn publish(&mut self, snapshot: VisualSnapshot, origin: Instant) {
        self.physical.publish(snapshot, origin)
    }
    fn stop_visuals(&mut self) -> io::Result<()> {
        self.physical.stop()
    }
    fn device_message(&mut self, msg: &'static [u8]) -> io::Result<()> {
        self.physical.control(msg)
    }
    fn receive(&mut self, wait: Duration) -> io::Result<Option<Vec<u8>>> {
        self.physical.check()?;
        if self.overflow.load(Ordering::Relaxed) {
            return Err(io::Error::other(
                "MIDI input queue overflow. Stopping and releasing held notes.",
            ));
        }
        if Instant::now() >= self.check_due {
            let destinations = self.destinations.ports();
            if !self.sources.ports().contains(&self.input_id)
                || !destinations.contains(&self.physical_id)
                || !destinations.contains(&self.music_id)
            {
                return Err(io::Error::new(io::ErrorKind::NotConnected,
                    "MIDI endpoint disconnected. Reconnect, list endpoints and restart the performance."));
            }
            self.check_due = Instant::now() + Duration::from_millis(500);
        }
        match self.rx.recv_timeout(wait) {
            Ok(packet) => Ok(Some(packet)),
            Err(RecvTimeoutError::Timeout) => Ok(None),
            Err(RecvTimeoutError::Disconnected) => Err(io::Error::new(
                io::ErrorKind::NotConnected,
                "MIDI input closed",
            )),
        }
    }
}

static STOP: AtomicBool = AtomicBool::new(false);
static SIGNALS: OnceLock<Result<(), String>> = OnceLock::new();

pub fn run_apc64(
    input: &str,
    output: &str,
    destination: &str,
    session: Session,
) -> Result<(), String> {
    check_routes(input, output, destination)?;
    // The advisory lock survives a stale filename, and the kernel releases it
    // on process death. CoreMIDI ports alone do not exclude another reader.
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(std::env::temp_dir().join("pad-os-apc64.lock"))
        .map_err(|e| e.to_string())?;
    lock.try_lock()
        .map_err(|e| format!("Cannot acquire the PAD / OS APC64 session lock: {e}"))?;
    STOP.store(false, Ordering::Relaxed);
    SIGNALS
        .get_or_init(|| {
            ctrlc::set_handler(|| STOP.store(true, Ordering::Relaxed)).map_err(|e| e.to_string())
        })
        .clone()?;

    let sources = input_client()?;
    let destinations = output_client()?;
    let input_id = exact(&sources, input)?;
    let physical_id = exact(&destinations, output)?;
    let music_id = exact(&destinations, destination)?;
    if physical_id == music_id {
        return Err("Physical MIDI and music outputs resolve to the same endpoint.".into());
    }

    let music = output_client()?
        .connect(&music_id, "PAD OS to Live")
        .map_err(|e| e.to_string())?;
    let mut physical = output_client()?
        .connect(&physical_id, "PAD OS to APC64")
        .map_err(|e| e.to_string())?;
    let (tx, rx) = mpsc::sync_channel(512);
    let overflow = Arc::new(AtomicBool::new(false));
    let overrun = Arc::clone(&overflow);
    let connection = input_client()?
        .connect(
            &input_id,
            "PAD OS from APC64",
            move |_, packet, _| {
                // Filter at ingress so clocks, Active Sensing and unrelated MIDI never
                // occupy musical queue slots. Discard unrelated SysEx (including dumps).
                match packet {
                    [0x96 | 0x86, 0..=63, 0..=127] | [0xf0, 0x47, 0, 0x53, 0x19, 0, 1, _, 0xf7] => {
                    }
                    [0xf0, 0x7e, _, 6, 2, .., 0xf7] if packet.len() <= 128 => {}
                    _ => return,
                }
                if tx.try_send(packet.to_vec()).is_err() {
                    overrun.store(true, Ordering::Relaxed);
                }
            },
            (),
        )
        .map_err(|e| e.to_string())?;
    let physical = Writer::new(move |bytes| {
        // Retain the session lock until the sole physical writer actually exits.
        let _keep_lock = &lock;
        physical.send(bytes).map_err(io::Error::other)
    })
    .map_err(|e| e.to_string())?;
    let mut native = Native {
        rx,
        overflow,
        _input: connection,
        physical,
        music,
        sources,
        destinations,
        input_id,
        physical_id,
        music_id,
        check_due: Instant::now(),
    };
    run(&mut native, session, || STOP.load(Ordering::Relaxed)).map_err(|e| e.to_string())
}
