//! Run with cargo run --release -p pad-runtime --example timing.
use pad_runtime::{DiscardTransport, Session, Transport};
use std::hint::black_box;
use std::io;
use std::time::{Duration, Instant};

const WARMUP: usize = 256;
const SAMPLES: usize = 2_000;
const BURST_PRESSES: usize = 128;
const ORIGINS: [u8; 8] = [0, 63, 7, 56, 18, 45, 21, 42];

#[derive(Default)]
struct NoteProbe {
    arrival: Option<Instant>,
    sent: usize,
}

impl Transport for NoteProbe {
    fn send_note(&mut self, message: [u8; 3]) -> io::Result<()> {
        self.arrival = Some(Instant::now());
        black_box(message);
        self.sent += 1;
        Ok(())
    }

    fn send_led(&mut self, _: [u8; 3]) -> io::Result<()> {
        panic!("input routing unexpectedly rendered a frame");
    }
}

fn report(label: &str, mut samples: Vec<Duration>) {
    samples.sort_unstable();
    let percentile = |p: usize| {
        let rank = (samples.len() * p).div_ceil(100);
        samples[rank - 1].as_secs_f64() * 1_000_000.0
    };
    println!(
        "{label}: p50 {:.3} us, p95 {:.3} us",
        percentile(50),
        percentile(95)
    );
}

fn route_latency() -> io::Result<()> {
    let mut session = Session::new();
    let mut probe = NoteProbe::default();
    let mut timings = [Vec::with_capacity(SAMPLES), Vec::with_capacity(SAMPLES)];
    for i in 0..WARMUP + SAMPLES {
        let pad = (i % 64) as u8;
        for (messages, bytes) in timings.iter_mut().zip([[0x96, pad, 105], [0x86, pad, 0]]) {
            let start = Instant::now();
            session.process_midi(black_box(&bytes), i as u64, &mut probe)?;
            let elapsed = probe.arrival.take().expect("note reached probe") - start;
            if i >= WARMUP {
                messages.push(elapsed);
            }
        }
    }
    assert_eq!(probe.sent, 2 * (WARMUP + SAMPLES));
    assert_eq!(session.active_notes(), 0);
    let [press, release] = timings;
    report("input to Note On sink", press);
    report("input to Note Off sink", release);
    Ok(())
}

fn render() -> io::Result<()> {
    let mut session = Session::new();
    let mut sink = DiscardTransport;
    let mut timings = Vec::with_capacity(SAMPLES);
    // The default 900 ms ripple is retriggered every 792 ms at each origin.
    // After warm-up there are always eight ripples at different ages.
    for i in 0..WARMUP + SAMPLES {
        let now_ms = i as u64 * 33;
        if i % 3 == 0 {
            let pad = ORIGINS[i / 3 % ORIGINS.len()];
            session.process_midi(&[0x96, pad, 105], now_ms, &mut sink)?;
            session.process_midi(&[0x86, pad, 0], now_ms, &mut sink)?;
        }
        let start = Instant::now();
        let frame = session.frame(black_box(now_ms));
        black_box(frame.pixels());
        let elapsed = start.elapsed();
        if i >= WARMUP {
            timings.push(elapsed);
        }
    }
    report("logical 8x8 frame, eight ripples", timings);
    Ok(())
}

fn rapid_input() -> io::Result<()> {
    let mut session = Session::new();
    let mut sink = DiscardTransport;
    let mut timings = Vec::with_capacity(SAMPLES);
    for i in 0..WARMUP + SAMPLES {
        let start = Instant::now();
        for j in 0..BURST_PRESSES {
            let pad = (j % 64) as u8;
            let now_ms = (i * BURST_PRESSES + j) as u64;
            session.process_midi(black_box(&[0x96, pad, 105]), now_ms, &mut sink)?;
            session.process_midi(black_box(&[0x96, pad, 105]), now_ms, &mut sink)?;
            session.process_midi(black_box(&[0x96, pad, 0]), now_ms, &mut sink)?;
        }
        let elapsed = start.elapsed();
        if i >= WARMUP {
            timings.push(elapsed);
        }
    }
    assert_eq!(
        session.hit_count(),
        ((WARMUP + SAMPLES) * BURST_PRESSES) as u64
    );
    assert_eq!(session.active_notes(), 0);
    report("384-message input burst", timings);
    Ok(())
}

fn main() -> io::Result<()> {
    println!("{WARMUP} warm-up iterations, {SAMPLES} measured samples per row");
    route_latency()?;
    render()?;
    rapid_input()
}
