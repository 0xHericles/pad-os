use super::{invalid, Options};
use serde::Deserialize;
use std::ffi::OsStr;
use std::io;
use std::path::PathBuf;

const MANIFEST: &str = include_str!("../assets/live/flower-strips.json");
const GENERATOR: &str = include_str!("../assets/live/strip_rack.py");
const BUILD_USAGE: &str = "Usage: pad live strips build OUTPUT.adg [--core-library DIR]";

#[derive(Deserialize)]
struct StripMap {
    rack: String,
    strips: Vec<Strip>,
}

#[derive(Deserialize)]
struct Strip {
    strip: usize,
    rack_macro: usize,
    name: String,
    description: String,
    default: u8,
}

fn list(args: &[String]) -> io::Result<()> {
    let opts = Options::parse(args, &["--json"], &[], 0)?;
    if opts.values.contains_key("--json") {
        print!("{MANIFEST}");
    } else {
        let map: StripMap = serde_json::from_str(MANIFEST)?;
        println!("{}", map.rack);
        println!("Strip  Live macro  Control     Default (0–127)  Action");
        for strip in map.strips {
            println!(
                "{:>5}  {:>10}  {:<10}  {:>15}  {}",
                strip.strip, strip.rack_macro, strip.name, strip.default, strip.description
            );
        }
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn default_core_library() -> io::Result<PathBuf> {
    use std::fs;

    let mut roots = vec![PathBuf::from("/Applications")];
    if let Some(home) = std::env::var_os("HOME") {
        roots.push(PathBuf::from(home).join("Applications"));
    }
    let mut candidates = Vec::new();
    for root in roots {
        let entries = match fs::read_dir(root) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        for entry in entries {
            let app = entry?.path();
            let Some(name) = app.file_stem().and_then(|name| name.to_str()) else {
                continue;
            };
            if app.extension().and_then(|ext| ext.to_str()) != Some("app")
                || !name.strip_prefix("Ableton Live 12").is_some_and(|suffix| {
                    suffix.is_empty() || suffix.starts_with(' ') || suffix.starts_with('.')
                })
            {
                continue;
            }
            let core = app.join("Contents/App-Resources/Core Library");
            if core.is_dir() {
                candidates.push((
                    !name.to_lowercase().contains("beta"),
                    bundle_version(&app),
                    core,
                ));
            }
        }
    }
    candidates
        .into_iter()
        .max()
        .map(|(_, _, core)| core)
        .ok_or_else(|| invalid("Live 12 Core Library not found; pass --core-library DIR"))
}

#[cfg(target_os = "macos")]
fn bundle_version(app: &std::path::Path) -> Vec<u32> {
    let value = std::process::Command::new("/usr/libexec/PlistBuddy")
        .args(["-c", "Print :CFBundleShortVersionString"])
        .arg(app.join("Contents/Info.plist"))
        .output();
    let Ok(value) = value else { return Vec::new() };
    // Live appends its build date after the dotted release number.
    String::from_utf8_lossy(&value.stdout)
        .split_whitespace()
        .next()
        .unwrap_or("")
        .split('.')
        .map_while(|part| part.parse().ok())
        .collect()
}

#[cfg(not(target_os = "macos"))]
fn default_core_library() -> io::Result<PathBuf> {
    Err(invalid(
        "pass --core-library DIR for the Live 12 Core Library",
    ))
}

fn build(args: &[String]) -> io::Result<()> {
    if args == ["--help"] || args == ["-h"] {
        println!("{BUILD_USAGE}");
        return Ok(());
    }
    let opts = Options::parse(args, &[], &["--core-library"], 1)?;
    let output = opts.path(0)?;
    if !output
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("adg"))
    {
        return Err(invalid("the output path must end in .adg"));
    }
    match output.symlink_metadata() {
        Ok(_) => {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!("{} already exists", output.display()),
            ));
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => (),
        Err(error) => return Err(error),
    }
    let core_library = match opts.values.get("--core-library") {
        Some(dir) => PathBuf::from(dir),
        None => default_core_library()?,
    };
    if !core_library.is_dir() {
        return Err(invalid(format!(
            "Core Library directory not found: {}",
            core_library.display()
        )));
    }
    let cwd = std::env::current_dir()?;
    let absolute_output = cwd.join(output);
    let absolute_core = cwd.join(core_library);
    // The generator atomically publishes a new file; a competing writer cannot
    // clobber the result after the preflight check above.
    super::live_python::run(
        GENERATOR,
        &[
            OsStr::new("build"),
            absolute_output.as_os_str(),
            OsStr::new("--core-library"),
            absolute_core.as_os_str(),
        ],
        MANIFEST.as_bytes(),
        "build the performance rack",
    )?;
    println!("Created {}", output.display());
    Ok(())
}

pub(super) fn strips(args: &[String]) -> io::Result<()> {
    match args.split_first() {
        Some((action, rest)) if action == "build" => build(rest),
        _ => list(args),
    }
}
