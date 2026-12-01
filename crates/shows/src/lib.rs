//! Versioned, data-only show and pack formats for the native ripple performance.
use pad_runtime::{Color, Settings};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

pub const MAX_SHOW_BYTES: usize = 64 * 1024;
pub const MAX_PACK_BYTES: usize = 1024 * 1024;
const MAX_SHOWS: usize = 64;
const STARTER: &[u8] = include_bytes!("../../../packs/starter/aurora.padpack");

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Show {
    pub version: u32,
    pub name: String,
    pub driver: Driver,
    pub routing: Routing,
    pub effect: Effect,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub enum Driver {
    #[serde(rename = "akai/apc64")]
    Apc64,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Routing {
    pub base_note: u8,
    pub channel: u8,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Effect {
    pub id: EffectId,
    pub color: [u8; 3],
    pub duration_ms: u64,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub enum EffectId {
    #[serde(rename = "ripple")]
    Ripple,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Pack {
    pub version: u32,
    pub name: String,
    pub shows: Vec<Show>,
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(ErrorKind::InvalidData, message.into())
}

fn validate_header(kind: &str, version: u32, name: &str) -> io::Result<()> {
    if version != 1 {
        return Err(invalid(format!(
            "unsupported {kind} version {version}; expected 1"
        )));
    }
    let valid_name = !name.is_empty()
        && name.len() <= 64
        && name
            .bytes()
            .enumerate()
            .all(|(i, b)| b.is_ascii_lowercase() || b.is_ascii_digit() || (i > 0 && b == b'-'));
    if !valid_name {
        return Err(invalid(format!("{kind} name must be 1–64 lowercase ASCII letters, digits or hyphens, starting with a letter or digit")));
    }
    // These reserved basenames are unusable even with an extension on Windows.
    let reserved = matches!(name, "con" | "prn" | "aux" | "nul")
        || name.len() == 4
            && (name.starts_with("com") || name.starts_with("lpt"))
            && matches!(name.as_bytes()[3], b'1'..=b'9');
    if reserved {
        return Err(invalid(format!("{kind} name is reserved on Windows")));
    }
    Ok(())
}

impl Default for Show {
    fn default() -> Self {
        Self {
            version: 1,
            name: "aurora".into(),
            driver: Driver::Apc64,
            routing: Routing {
                base_note: 36,
                channel: 1,
            },
            effect: Effect {
                id: EffectId::Ripple,
                color: [117, 228, 193],
                duration_ms: 650,
            },
        }
    }
}

impl Show {
    pub fn validate(&self) -> io::Result<()> {
        validate_header("show", self.version, &self.name)?;
        if self.routing.base_note > 64 {
            return Err(invalid(
                "routing.base_note must be 0–64 so all 64 pads map to MIDI notes",
            ));
        }
        if !(1..=16).contains(&self.routing.channel) {
            return Err(invalid("routing.channel must be 1–16"));
        }
        if !(1..=60_000).contains(&self.effect.duration_ms) {
            return Err(invalid("effect.duration_ms must be 1–60000"));
        }
        Ok(())
    }

    pub fn settings(&self) -> Settings {
        let [r, g, b] = self.effect.color;
        Settings {
            base_note: self.routing.base_note,
            channel: self.routing.channel,
            color: Color::new(r, g, b),
            duration_ms: self.effect.duration_ms,
        }
    }
}

impl Pack {
    fn validate(&self) -> io::Result<()> {
        validate_header("pack", self.version, &self.name)?;
        if !(1..=MAX_SHOWS).contains(&self.shows.len()) {
            return Err(invalid("a pack must contain 1–64 shows"));
        }
        let mut names = HashSet::new();
        for (index, show) in self.shows.iter().enumerate() {
            show.validate()
                .map_err(|e| invalid(format!("shows[{index}]: {e}")))?;
            if !names.insert(&show.name) {
                return Err(invalid(format!("duplicate show name: {}", show.name)));
            }
        }
        Ok(())
    }
}

fn read_file(path: &Path, limit: usize) -> io::Result<Vec<u8>> {
    if !path.metadata()?.is_file() {
        return Err(invalid("expected a regular file"));
    }
    let mut bytes = Vec::new();
    File::open(path)?
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(invalid(format!("file exceeds the {limit}-byte limit")));
    }
    Ok(bytes)
}

pub fn load_show(path: &Path) -> io::Result<Show> {
    let bytes = read_file(path, MAX_SHOW_BYTES)?;
    let show: Show = serde_json::from_slice(&bytes)?;
    show.validate()?;
    Ok(show)
}

fn parse_pack(bytes: &[u8]) -> io::Result<Pack> {
    let pack: Pack = serde_json::from_slice(bytes)?;
    pack.validate()?;
    Ok(pack)
}

pub fn load_pack(path: &Path) -> io::Result<Pack> {
    parse_pack(&read_file(path, MAX_PACK_BYTES)?)
}

pub fn starter_pack() -> io::Result<Pack> {
    parse_pack(STARTER)
}

/// Publish only a complete, validated manifest. Hard-link creation fails if the
/// destination exists, including when it is a symlink or another installation won a race.
fn save_json(document: &impl Serialize, path: &Path, limit: usize) -> io::Result<()> {
    static NEXT_FILE: AtomicU64 = AtomicU64::new(0);
    let mut json = serde_json::to_vec_pretty(document)?;
    json.push(b'\n');
    if json.len() > limit {
        return Err(invalid("formatted document exceeds the size limit"));
    }
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    let (temp_path, mut temp_file) = loop {
        let id = NEXT_FILE.fetch_add(1, Ordering::Relaxed);
        let candidate = dir.join(format!(".pad-pack-{}-{id}.tmp", std::process::id()));
        match OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&candidate)
        {
            Ok(file) => break (candidate, file),
            Err(err) if err.kind() == ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(err),
        }
    };
    let result = (|| {
        temp_file.write_all(&json)?;
        temp_file.sync_all()?;
        drop(temp_file);
        fs::hard_link(&temp_path, path)
    })();
    let cleanup = fs::remove_file(temp_path);
    result.and(cleanup)
}

pub fn create_show(path: &Path) -> io::Result<()> {
    save_json(&Show::default(), path, MAX_SHOW_BYTES)
}

pub fn create_pack(show_path: &Path, output: &Path) -> io::Result<()> {
    let show = load_show(show_path)?;
    let pack = Pack {
        version: 1,
        name: show.name.clone(),
        shows: vec![show],
    };
    save_json(&pack, output, MAX_PACK_BYTES)
}

pub fn install_pack(pack_path: &Path, directory: &Path) -> io::Result<PathBuf> {
    let pack = load_pack(pack_path)?;
    fs::create_dir_all(directory)?;
    let target = directory.join(format!("{}.padpack", pack.name));
    save_json(&pack, &target, MAX_PACK_BYTES)?;
    Ok(target)
}
