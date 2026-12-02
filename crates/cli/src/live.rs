use super::{invalid, Options};
use serde_json::json;
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

struct Surface {
    name: &'static str,
    files: &'static [(&'static str, &'static [u8])],
}

macro_rules! surface {
    ($name:literal, $($file:literal),+ $(,)?) => {
        Surface {
            name: $name,
            files: &[$(($file, include_bytes!(concat!("../assets/live/", $name, "/", $file)))),+],
        }
    };
}

const SURFACES: &[Surface] = &[
    surface!(
        "Flower_APC64",
        "__init__.py",
        "midi_out.py",
        "session_lights.py",
        "show.py",
        "flower-timing.json",
    ),
    surface!("Flower_IAC", "__init__.py"),
];
// Use the original installer's lock so migration and command-line updates serialize.
const LOCK: &str = ".flower-install.lock";

#[cfg(target_os = "macos")]
fn default_library() -> io::Result<PathBuf> {
    use std::env;
    use std::process::Command;

    let home = PathBuf::from(env::var_os("HOME").ok_or_else(|| invalid("use --user-library DIR"))?);
    let prefs = home.join("Library/Preferences/Ableton");
    let configs = match fs::read_dir(prefs) {
        Ok(dirs) => dirs,
        Err(e) if e.kind() == ErrorKind::NotFound => {
            return Ok(home.join("Music/Ableton/User Library"))
        }
        Err(e) => return Err(e),
    };
    let mut candidates = Vec::new();
    for entry in configs {
        let entry = entry?;
        if entry.file_name().to_string_lossy().starts_with("Live ") {
            let path = entry.path().join("Library.cfg");
            if path.is_file() {
                candidates.push((fs::metadata(&path)?.modified()?, path));
            }
        }
    }
    if let Some((_, cfg)) = candidates.into_iter().max() {
        let attr = |field| -> io::Result<String> {
            let xpath = format!("string((//UserLibrary/LibraryProject)[1]/{field}/@Value)");
            let out = Command::new("/usr/bin/xmllint")
                .args(["--nonet", "--xpath", &xpath])
                .arg(&cfg)
                .output()?;
            if !out.status.success() {
                return Err(invalid(format!(
                    "could not read {}; use --user-library DIR",
                    cfg.display()
                )));
            }
            // xmllint terminates its output with a newline, including on an empty result.
            let value =
                String::from_utf8(out.stdout).map_err(|_| invalid("invalid Live library path"))?;
            Ok(value.trim_end_matches('\n').to_owned())
        };
        let dir = PathBuf::from(attr("ProjectPath")?);
        let name = attr("ProjectName")?;
        let simple_name = Path::new(&name).file_name() == Some(name.as_ref());
        if dir.is_absolute() && simple_name {
            return Ok(dir.join(name));
        }
        if !dir.as_os_str().is_empty() || !name.is_empty() {
            return Err(invalid(format!(
                "incomplete library path in {}; use --user-library DIR",
                cfg.display()
            )));
        }
    }
    Ok(home.join("Music/Ableton/User Library"))
}

#[cfg(not(target_os = "macos"))]
fn default_library() -> io::Result<PathBuf> {
    Err(invalid(
        "Live library discovery requires macOS. Use --user-library DIR to inspect or stage the files.",
    ))
}

fn library_path(opts: &Options<'_>) -> io::Result<PathBuf> {
    match opts.values.get("--user-library") {
        Some(value) => Ok(PathBuf::from(value)),
        None => default_library(),
    }
}

fn state(scripts: &Path, surface: &Surface) -> io::Result<&'static str> {
    let dir = scripts.join(surface.name);
    match dir.symlink_metadata() {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok("missing"),
        Err(e) => return Err(e),
        Ok(m) if !m.is_dir() => return Ok("modified"),
        Ok(_) => {}
    }
    for (name, expected) in surface.files {
        let file = dir.join(name);
        match file.symlink_metadata() {
            Ok(m) if m.is_file() && m.len() == expected.len() as u64 => {
                if fs::read(&file)? != *expected {
                    return Ok("modified");
                }
            }
            Err(e) if e.kind() != ErrorKind::NotFound => return Err(e),
            _ => return Ok("modified"),
        }
    }
    // A stale Python module can change loader behavior even if the bundled files match.
    for item in fs::read_dir(&dir)? {
        let entry = item?;
        let file = entry.file_name();
        let name = file.to_string_lossy();
        if name == "__pycache__" || name.starts_with('.') || name.ends_with(".pyc") {
            continue;
        }
        if !surface.files.iter().any(|(expected, _)| *expected == name) {
            return Ok("modified");
        }
    }
    Ok("current")
}

pub(super) fn status(args: &[String]) -> io::Result<()> {
    let opts = Options::parse(args, &["--json"], &["--user-library"], 0)?;
    let library = library_path(&opts)?;
    // A status check of a fresh library must not create any files.
    let _guard = match File::open(library.join(LOCK)) {
        Ok(lock) => {
            lock.lock_shared()?;
            Some(lock)
        }
        Err(e) if e.kind() == ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    let scripts = library.join("Remote Scripts");
    let mut surfaces = BTreeMap::new();
    for surface in SURFACES {
        surfaces.insert(surface.name, state(&scripts, surface)?);
    }
    let current = surfaces.values().all(|value| *value == "current");
    if opts.values.contains_key("--json") {
        let report = json!({"user_library": library, "current": current, "surfaces": surfaces});
        println!("{report}");
    } else {
        println!("User Library: {}", library.display());
        for (name, value) in surfaces {
            println!("{name}: {value}");
        }
    }
    if current {
        Ok(())
    } else {
        Err(io::Error::other(
            "Live integration needs installation or an update",
        ))
    }
}

fn staging_directory(library: &Path) -> io::Result<PathBuf> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_nanos();
    for n in 0..100 {
        let path = library.join(format!(".pad-live-{now}-{}-{n}", std::process::id()));
        match fs::create_dir(&path) {
            Ok(()) => return Ok(path),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::other("could not reserve a staging directory"))
}

fn publish(library: &Path, scripts: &Path, stage: &Path, changed: &[&Surface]) -> io::Result<()> {
    for surface in changed {
        let folder = stage.join(surface.name);
        fs::create_dir(&folder)?;
        for (name, content) in surface.files {
            fs::write(folder.join(name), content)?;
        }
    }
    let backup = library.join("Flower Backups");
    let mut moved = Vec::new();
    let mut published = Vec::new();
    let result = (|| -> io::Result<()> {
        for surface in changed {
            let target = scripts.join(surface.name);
            match target.symlink_metadata() {
                Ok(meta) if !meta.is_dir() => {
                    return Err(invalid(format!(
                        "expected a directory at {}; inspect this entry before replacing it",
                        target.display()
                    )))
                }
                Ok(_) => {
                    fs::create_dir_all(&backup)?;
                    let suffix = stage.file_name().unwrap().to_string_lossy();
                    let suffix = suffix.trim_start_matches(".pad-live-");
                    let old = backup.join(format!("{}-{suffix}", surface.name));
                    if old.try_exists()? {
                        return Err(io::Error::other("backup destination already exists"));
                    }
                    fs::rename(&target, &old)?;
                    moved.push((target.clone(), old));
                }
                Err(e) if e.kind() == ErrorKind::NotFound => {}
                Err(e) => return Err(e),
            }
            let staged = stage.join(surface.name);
            fs::rename(&staged, &target)?;
            published.push((target, staged));
        }
        Ok(())
    })();
    if let Err(error) = result {
        // Roll back both surfaces, including a backup whose replacement never reached disk.
        let mut rollback = Vec::new();
        for (target, staged) in published.iter().rev() {
            if let Err(err) = fs::rename(target, staged) {
                rollback.push(err.to_string());
            }
        }
        for (target, old) in moved.iter().rev() {
            if let Err(err) = fs::rename(old, target) {
                rollback.push(err.to_string());
            }
        }
        if !rollback.is_empty() {
            return Err(io::Error::other(format!(
                "{error}; recovery failed: {}. Previous files remain under {}",
                rollback.join(", "),
                backup.display()
            )));
        }
        return Err(error);
    }
    if !moved.is_empty() {
        println!("Previous versions saved in {}", backup.display());
    }
    Ok(())
}

pub(super) fn install(args: &[String]) -> io::Result<()> {
    let opts = Options::parse(args, &[], &["--user-library"], 0)?;
    let library = library_path(&opts)?;
    if !library.is_dir() {
        return Err(invalid(format!(
            "Live User Library directory not found: {}",
            library.display()
        )));
    }
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(library.join(LOCK))?;
    lock.lock()?;
    let scripts = library.join("Remote Scripts");
    fs::create_dir_all(&scripts)?;
    let mut changed = Vec::new();
    for surface in SURFACES {
        if state(&scripts, surface)? != "current" {
            changed.push(surface);
        }
    }
    if changed.is_empty() {
        println!("Live integration is current in {}", library.display());
        return Ok(());
    }
    let stage = staging_directory(&library)?;
    let published = publish(&library, &scripts, &stage, &changed);
    let cleanup = fs::remove_dir_all(&stage);
    published?;
    cleanup?;
    let names: Vec<_> = changed.iter().map(|s| s.name).collect();
    println!("Installed {} in {}", names.join(", "), library.display());
    println!("Restart Live if open. In Settings > Tempo & MIDI, select Flower_APC64 with the APC64 DAW input and output, and Flower_IAC with only the PAD OS IAC output.");
    Ok(())
}
