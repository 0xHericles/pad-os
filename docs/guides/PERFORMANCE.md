# Measuring software routing and rendering

Run the dependency-free timing example from the workspace root.

```sh
cargo run --release -p pad-runtime --example timing
```

The example drives the same Rust session as the CLI. It opens no MIDI ports. For each row it discards 256 warm-up iterations, retains 2,000 elapsed-time samples, sorts them, and reports nearest-rank p50 and p95. The runner uses a single thread and a monotonic clock. The timing includes clock-read overhead and any host preemption. It measures elapsed time around CPU work, without sampling CPU utilization or subtracting a timer baseline.

## Recorded run

Linux x86_64, Debian GNU/Linux 13, kernel 6.18.64, AMD EPYC 9V74, rustc 1.100.1 with LLVM 23.1.5, Cargo's default optimized release profile. The hosted process had no dedicated core or controlled CPU frequency.

| Measurement | p50 | p95 |
| --- | ---: | ---: |
| Raw pad press to entry into the in-process DAW Note On sink | 0.020 µs | 0.030 µs |
| Raw pad release to entry into the in-process DAW Note Off sink | 0.020 µs | 0.030 µs |
| One logical 8×8 RGB frame with eight active ripples | 9.003 µs | 13.751 µs |
| One back-to-back burst of 384 input messages | 1.913 µs | 1.923 µs |

- **Individual note dispatch.** Alternate press and release while rotating across all 64 pads. Start the timer before supplying a complete raw APC64 message and read it on entry into the mock DAW sink. Check that all notes reached the sink and that none remain held. At this scale the timer and compiler influence the result.
- **Rendering.** The simulation clock advances 33 ms per frame. Every third frame, a press and release starts a 900 ms ripple, cycling through eight positions. Once warmed up, all eight waves overlap. The timed region includes logical frame allocation and RGB rendering. It ends before frame destruction and excludes input generation, hardware palette conversion, and LED writes.
- **Rapid input.** Supply 128 consecutive press / duplicate press / velocity-zero release triplets to a discard transport, across 64 pads. Time the entire burst without render ticks. Check the hit count and the absence of held notes at the end. This measures direct dispatch under burst input. Queue occupancy requires a separate transport test.

These measurements cover one synthetic run on a shared Linux host. To assess the additional musical routing latency target of less than 5 ms, measure the complete input-to-DAW path on macOS with CoreMIDI, the physical APC64, the selected virtual port, and Live Lite under sustained visual load. Record hardware, software versions, test duration, sample count, and the latency distribution. GPU rendering, MIDI serialization, audio buffering, USB transit, peak CPU, memory growth, and long-running stability were outside this run.
