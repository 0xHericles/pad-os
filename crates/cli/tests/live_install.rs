use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Library(PathBuf);

impl Library {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("pad-live-{name}-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn command(&self, action: &str) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_pad"));
        command
            .current_dir(&self.0)
            .args(["live", action, "--user-library"])
            .arg(&self.0);
        command
    }

    fn install(&self) -> Output {
        self.command("install").output().unwrap()
    }

    fn status(&self, expected_success: bool) -> Value {
        let output = self.command("status").arg("--json").output().unwrap();
        assert_eq!(output.status.success(), expected_success);
        serde_json::from_slice(&output.stdout).unwrap()
    }
}

impl Drop for Library {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn entries(dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(dir)
        .unwrap()
        .map(|file| file.unwrap().path())
        .collect()
}

#[test]
fn install_status_backup_and_repeat_from_outside_checkout() {
    let lib = Library::new("status");
    assert_eq!(lib.status(false)["surfaces"]["Flower_APC64"], "missing");
    assert!(entries(&lib.0).is_empty());
    assert!(lib.install().status.success());
    assert_eq!(lib.status(true)["current"], true);

    let surface = lib.0.join("Remote Scripts/Flower_APC64");
    fs::create_dir(surface.join("__pycache__")).unwrap();
    fs::write(surface.join("__pycache__/__init__.pyc"), b"cache").unwrap();
    fs::write(surface.join(".DS_Store"), b"finder metadata").unwrap();
    assert_eq!(lib.status(true)["current"], true);
    assert!(lib.install().status.success());
    let backup = lib.0.join("Flower Backups");
    assert!(!backup.exists());

    fs::write(surface.join("session_lights.py"), b"previous customization").unwrap();
    let state = lib.status(false);
    assert_eq!(state["surfaces"]["Flower_APC64"], "modified");
    assert_eq!(state["surfaces"]["Flower_IAC"], "current");
    assert!(lib.install().status.success());
    let versions = entries(&backup);
    assert_eq!(versions.len(), 1);
    assert_eq!(
        fs::read(versions[0].join("session_lights.py")).unwrap(),
        b"previous customization"
    );
    assert_eq!(lib.status(true)["current"], true);
}

#[test]
fn failing_second_surface_restores_the_first() {
    let lib = Library::new("rollback");
    let scripts = lib.0.join("Remote Scripts");
    let first = scripts.join("Flower_APC64");
    fs::create_dir_all(&first).unwrap();
    fs::write(first.join("custom.txt"), b"keep").unwrap();
    let second = scripts.join("Flower_IAC");
    fs::write(&second, b"existing file").unwrap();
    assert!(!lib.install().status.success());
    assert_eq!(fs::read(first.join("custom.txt")).unwrap(), b"keep");
    assert_eq!(fs::read(second).unwrap(), b"existing file");
    assert!(!first.join("session_lights.py").exists());
}

#[test]
fn concurrent_installs_do_not_create_spurious_backups() {
    let lib = Library::new("concurrent");
    let mut children: Vec<_> = (0..3)
        .map(|_| lib.command("install").spawn().unwrap())
        .collect();
    for child in &mut children {
        assert!(child.wait().unwrap().success());
    }
    assert_eq!(lib.status(true)["current"], true);
    assert!(!lib.0.join("Flower Backups").exists());
}

#[cfg(target_os = "macos")]
#[test]
fn discovers_a_custom_mac_library_without_writing_to_it() {
    let home = Library::new("prefs");
    let prefs = home.0.join("Library/Preferences/Ableton/Live 12.0");
    fs::create_dir_all(&prefs).unwrap();
    let content = format!(
        "<Ableton><UserLibrary><LibraryProject><ProjectPath Value=\"{}\"/><ProjectName Value=\"Sets &amp; Pads\"/></LibraryProject></UserLibrary></Ableton>",
        home.0.display()
    );
    fs::write(prefs.join("Library.cfg"), content).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_pad"))
        .env("HOME", &home.0)
        .args(["live", "status", "--json"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let status: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        Path::new(status["user_library"].as_str().unwrap()),
        home.0.join("Sets & Pads")
    );
    assert!(!home.0.join("Sets & Pads").exists());
}
