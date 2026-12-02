mod live;
mod live_preview;
mod live_python;
mod live_strips;

use pad_runtime::{RecordingTransport, Session};
use pad_shows::Show;
use std::collections::BTreeMap;
use std::env;
use std::io;
use std::path::Path;
use std::process::ExitCode;

const HELP: &str = "\
PAD / OS — programmable MIDI performance runtime

Usage: pad <command> [options]

  doctor [--json]                  Report runtime and platform capabilities
  ports | devices                  List system MIDI inputs and outputs
  init SHOW                        Write a new starter show
  validate SHOW                    Check a versioned show
  simulate [SHOW] [options]        Press and release one simulated pad
  run [SHOW] [options]             Run an opt-in APC64 performance session
  live <command>                   Preview clip lightshows or install them in Ableton Live
  studio [SHOW] [--port PORT]      Open a local interactive simulator server
  pack validate PACK               Check a portable performance pack
  pack create SHOW PACK            Package a show
  install-pack PACK --directory DIR Validate and install a pack
  play PACK | aurora               Simulate the first show in a pack
  --help | --version

Simulation options: --pad 0..63, --velocity 1..127, --hold-ms 1..60000
Hardware options: --hardware --ack-live-surface-off --in-port NAME
                  --out-port NAME --midi-to NAME
Use the APC64 DAW ports and a dedicated virtual destination for Live.";

const LIVE_HELP: &str = "\
Usage: pad live <command>

  cues [--json]                         List the Flower cues and their durations
  preview CUE [--beat BEAT] [--bpm BPM] [--json]
                                        Play or inspect the 8×8 Session lightshow
  status [--user-library DIR] [--json]  Check the installed control surfaces
  install [--user-library DIR]          Install or update the control surfaces
  strips [--json]                      List the eight APC64 performance macros
  strips build OUTPUT.adg [--core-library DIR]
                                        Build a native Live Audio Effect Rack

Preview runs locally with Python 3. During a performance Ableton follows the
actual clips and drives the pads. The terminal can be closed after installation.";

fn live_command(args: &[String]) -> io::Result<()> {
    let Some((command, rest)) = args.split_first() else {
        println!("{LIVE_HELP}");
        return Ok(());
    };
    if matches!(command.as_str(), "help" | "--help" | "-h") && rest.is_empty() {
        println!("{LIVE_HELP}");
        return Ok(());
    }
    if rest == ["--help"] || rest == ["-h"] {
        let usage = match command.as_str() {
            "cues" => "pad live cues [--json]",
            "preview" => "pad live preview CUE [--beat BEAT] [--bpm BPM] [--json]",
            "status" => "pad live status [--user-library DIR] [--json]",
            "install" => "pad live install [--user-library DIR]",
            "strips" => {
                "pad live strips [--json] | pad live strips build OUTPUT.adg [--core-library DIR]"
            }
            _ => return Err(invalid(format!("unknown live command: {command}"))),
        };
        println!("Usage: {usage}");
        return Ok(());
    }
    match command.as_str() {
        "cues" => live_preview::cues(rest),
        "preview" => live_preview::preview(rest),
        "status" => live::status(rest),
        "install" => live::install(rest),
        "strips" => live_strips::strips(rest),
        _ => Err(invalid(format!(
            "unknown live command: {command}. Run 'pad live --help'."
        ))),
    }
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

struct Options<'a> {
    paths: Vec<&'a str>,
    values: BTreeMap<&'a str, &'a str>,
}

impl<'a> Options<'a> {
    fn parse(
        args: &'a [String],
        flags: &[&str],
        value_options: &[&str],
        max_paths: usize,
    ) -> io::Result<Self> {
        let mut paths = Vec::new();
        let mut values = BTreeMap::new();
        let mut args = args.iter().map(String::as_str);
        let mut options = true;
        while let Some(arg) = args.next() {
            if options && arg == "--" {
                options = false;
            } else if options && arg.starts_with('-') {
                let value = if flags.contains(&arg) {
                    ""
                } else if value_options.contains(&arg) {
                    args.next()
                        .filter(|v| !v.starts_with("--") && !v.trim().is_empty())
                        .ok_or_else(|| invalid(format!("{arg} requires a value")))?
                } else {
                    return Err(invalid(format!("unknown option {arg}")));
                };
                if values.insert(arg, value).is_some() {
                    return Err(invalid(format!("duplicate option {arg}")));
                }
            } else if paths.len() < max_paths {
                paths.push(arg);
            } else {
                return Err(invalid(format!("unexpected argument: {arg}")));
            }
        }
        Ok(Self { paths, values })
    }

    fn required(&self, key: &str) -> io::Result<&str> {
        self.values
            .get(key)
            .copied()
            .ok_or_else(|| invalid(format!("missing {key}")))
    }

    fn path(&self, index: usize) -> io::Result<&Path> {
        self.paths
            .get(index)
            .map(Path::new)
            .ok_or_else(|| invalid("missing file path"))
    }

    fn number(&self, key: &str, default: u64, min: u64, max: u64) -> io::Result<u64> {
        match self.values.get(key) {
            None => Ok(default),
            Some(raw) => raw
                .parse::<u64>()
                .ok()
                .filter(|n| (min..=max).contains(n))
                .ok_or_else(|| invalid(format!("{key} must be an integer from {min} to {max}"))),
        }
    }

    fn show(&self) -> io::Result<Show> {
        self.paths.first().map_or_else(
            || Ok(Show::default()),
            |p| pad_shows::load_show(Path::new(p)),
        )
    }
}

fn doctor(args: &[String]) -> io::Result<()> {
    let opts = Options::parse(args, &["--json"], &[], 0)?;
    let (performance, native, enumeration) = if pad_midi::HARDWARE_AVAILABLE {
        ("bench_only", "live_hosted", "available_via_pad_ports")
    } else {
        (
            "unsupported_platform",
            "unavailable",
            "unsupported_platform",
        )
    };
    if opts.values.contains_key("--json") {
        println!(
            concat!(
                r#"{{"platform":"{}","simulator":true,"midi_backend":"{}","hardware_backend_compiled":{},"#,
                r#""hardware_validation":"pending","native_mode":"{}","#,
                r#""modes":{{"simulator":"available","standalone":"unavailable","performance":"{}","native":"{}"}},"#,
                r#""port_enumeration":"{}","ports_probed":false}}"#,
            ),
            env::consts::OS,
            pad_midi::BACKEND,
            pad_midi::HARDWARE_AVAILABLE,
            native,
            performance,
            native,
            enumeration,
        );
    } else {
        println!("Platform: {}", env::consts::OS);
        println!("MIDI backend: {}", pad_midi::BACKEND);
        println!("Simulator: available");
        println!("Standalone: unavailable; the physical runtime requires a DAW output port");
        if pad_midi::HARDWARE_AVAILABLE {
            println!("Performance: macOS bench only; APC64 and Live Lite validation pending");
            println!("Port enumeration: available via 'pad ports'; doctor did not probe devices");
        } else {
            println!("Performance: unsupported on this platform; macOS bench backend only");
            println!(
                "Port enumeration: unsupported on this platform; doctor did not probe devices"
            );
        }
        if pad_midi::HARDWARE_AVAILABLE {
            println!(
                "Native: Live-hosted APC64 lightshows; inspect installation with 'pad live status'"
            );
        } else {
            println!("Native: unavailable on this platform; try 'pad live preview A2' offline");
        }
    }
    Ok(())
}

fn ports(args: &[String]) -> io::Result<()> {
    Options::parse(args, &[], &[], 0)?;
    let ports = pad_midi::ports().map_err(io::Error::other)?;
    for (label, names) in [("Inputs", ports.inputs), ("Outputs", ports.outputs)] {
        println!("{label}:");
        if names.is_empty() {
            println!("  (none)");
        }
        for name in names {
            println!("  {name}");
        }
    }
    Ok(())
}

fn simulate(show: Show, opts: &Options<'_>) -> io::Result<()> {
    let pad = opts.number("--pad", 0, 0, 63)? as u8;
    let velocity = opts.number("--velocity", 100, 1, 127)? as u8;
    let hold = opts.number("--hold-ms", 240, 1, 60_000)?;
    let mut session = Session::with_settings(show.settings())?;
    let mut transport = RecordingTransport::default();

    println!(
        "Simulation | {} | virtual APC64 | no physical MIDI or audio",
        show.name
    );
    // Flush the initial redraw so the transcript counts only changes caused by the show.
    session.tick(0, &mut transport)?;
    transport.leds.clear();
    session.process_midi(&[0x96, pad, velocity], 0, &mut transport)?;
    session.tick(0, &mut transport)?;
    let preview_ms = hold.min(120);
    session.tick(preview_ms, &mut transport)?;
    let frame = session.frame(preview_ms);
    println!("Grid at {preview_ms} ms (top row first):");
    for row in frame.pixels().chunks(frame.width() as usize) {
        let line: String = row
            .iter()
            .map(|p| match p.r.max(p.g).max(p.b) {
                0 => '.',
                1..=63 => ':',
                64..=127 => '+',
                128..=191 => '*',
                _ => '#',
            })
            .collect();
        println!("{line}");
    }
    session.process_midi(&[0x86, pad, 0], hold, &mut transport)?;
    session.tick(hold, &mut transport)?;
    let changes = transport.leds.len();
    session.shutdown(&mut transport)?;
    for [status, note, value] in &transport.notes {
        let kind = if status & 0xf0 == 0x90 && *value != 0 {
            "note_on"
        } else {
            "note_off"
        };
        println!(
            "DAW {kind} channel={} note={note} velocity={value}",
            (status & 15) + 1
        );
    }
    println!(
        "Waves triggered: {} | LED updates: {changes} | held notes: {}",
        session.hit_count(),
        session.active_notes()
    );
    Ok(())
}

fn execute(args: &[String]) -> io::Result<()> {
    let Some((command, args)) = args.split_first() else {
        println!("{HELP}");
        return Ok(());
    };
    if command == "live" {
        return live_command(args);
    }
    if args == ["--help"] || args == ["-h"] {
        let usage = match command.as_str() {
            "doctor" => "pad doctor [--json]",
            "ports" | "devices" => "pad ports | pad devices",
            "init" => "pad init SHOW",
            "validate" => "pad validate SHOW",
            "simulate" => "pad simulate [SHOW] [--pad 0..63] [--velocity 1..127] [--hold-ms 1..60000]",
            "run" => "pad run [SHOW] --hardware --ack-live-surface-off --in-port NAME --out-port NAME --midi-to NAME",
            "studio" => "pad studio [SHOW] [--port PORT]",
            "pack" => "pad pack validate PACK | pad pack create SHOW PACK",
            "install-pack" => "pad install-pack PACK --directory DIR",
            "play" => "pad play PACK|aurora [--pad 0..63] [--velocity 1..127] [--hold-ms 1..60000]",
            _ => return Err(invalid(format!("unknown command: {command}. Run 'pad --help'."))),
        };
        println!("Usage: {usage}");
        return Ok(());
    }
    match command.as_str() {
        "--help" | "-h" | "help" if args.is_empty() => println!("{HELP}"),
        "--version" | "-V" if args.is_empty() => println!("pad {}", env!("CARGO_PKG_VERSION")),
        "doctor" => doctor(args)?,
        "ports" | "devices" => ports(args)?,
        "init" => {
            let opts = Options::parse(args, &[], &[], 1)?;
            let path = opts.path(0)?;
            pad_shows::create_show(path)?;
            println!("Created {}", path.display());
        }
        "validate" => {
            let opts = Options::parse(args, &[], &[], 1)?;
            let show = pad_shows::load_show(opts.path(0)?)?;
            println!("Valid show: {}", show.name);
        }
        "simulate" => {
            let opts = Options::parse(args, &[], &["--pad", "--velocity", "--hold-ms"], 1)?;
            simulate(opts.show()?, &opts)?;
        }
        "run" => {
            let opts = Options::parse(
                args,
                &["--hardware", "--ack-live-surface-off"],
                &["--in-port", "--out-port", "--midi-to"],
                1,
            )?;
            opts.required("--hardware")?;
            opts.required("--ack-live-surface-off")?;
            let input = opts.required("--in-port")?;
            let output = opts.required("--out-port")?;
            let destination = opts.required("--midi-to")?;
            let session = Session::with_settings(opts.show()?.settings())?;
            pad_midi::run_apc64(input, output, destination, session).map_err(io::Error::other)?;
        }
        "studio" => {
            let opts = Options::parse(args, &[], &["--port"], 1)?;
            let port = opts.number("--port", 8787, 1, u16::MAX.into())? as u16;
            let show = opts.show()?;
            let session = Session::with_settings(show.settings())?;
            pad_studio::serve_named(session, &show.name, port)?;
        }
        "pack" => match args.split_first() {
            Some((action, rest)) if action == "validate" => {
                let opts = Options::parse(rest, &[], &[], 1)?;
                let pack = pad_shows::load_pack(opts.path(0)?)?;
                println!("Valid pack: {} ({} shows)", pack.name, pack.shows.len());
            }
            Some((action, rest)) if action == "create" => {
                let opts = Options::parse(rest, &[], &[], 2)?;
                let output = opts.path(1)?;
                pad_shows::create_pack(opts.path(0)?, output)?;
                println!("Created {}", output.display());
            }
            _ => {
                return Err(invalid(
                    "use 'pad pack validate PACK' or 'pad pack create SHOW PACK'",
                ))
            }
        },
        "install-pack" => {
            let opts = Options::parse(args, &[], &["--directory"], 1)?;
            let dest =
                pad_shows::install_pack(opts.path(0)?, Path::new(opts.required("--directory")?))?;
            println!("Installed {}", dest.display());
        }
        "play" => {
            let opts = Options::parse(args, &[], &["--pad", "--velocity", "--hold-ms"], 1)?;
            let path = opts.path(0)?;
            let pack = if path == Path::new("aurora") {
                pad_shows::starter_pack()?
            } else {
                pad_shows::load_pack(path)?
            };
            let show = pack
                .shows
                .into_iter()
                .next()
                .ok_or_else(|| invalid("pack contains no shows"))?;
            simulate(show, &opts)?;
        }
        _ => {
            return Err(invalid(format!(
                "unknown command: {command}. Run 'pad --help'."
            )))
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let args = env::args_os()
        .skip(1)
        .map(|arg| {
            arg.into_string()
                .map_err(|_| invalid("arguments must be valid UTF-8"))
        })
        .collect::<io::Result<Vec<_>>>();
    match args.and_then(|args| execute(&args)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("pad: {err}");
            ExitCode::FAILURE
        }
    }
}
