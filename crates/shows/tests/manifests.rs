use pad_shows::{
    create_pack, create_show, install_pack, load_pack, load_show, starter_pack, Show,
    MAX_PACK_BYTES, MAX_SHOW_BYTES,
};
use serde_json::{json, Value};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

struct Temp(PathBuf);

impl Temp {
    fn new() -> Self {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "pad-shows-test-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }

    fn write(&self, name: &str, doc: &Value) -> PathBuf {
        let p = self.0.join(name);
        fs::write(&p, serde_json::to_vec(doc).unwrap()).unwrap();
        p
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const STARTER_SHOW: &str = include_str!("../../../packs/starter/aurora.show.json");

fn fixture() -> Value {
    serde_json::from_str(STARTER_SHOW).unwrap()
}

#[test]
fn starter_show_pack_and_runtime_settings_agree() {
    let temp = Temp::new();
    let show = load_show(&temp.write("starter.json", &fixture())).unwrap();
    assert_eq!(show, Show::default());
    assert_eq!(starter_pack().unwrap().shows, vec![show.clone()]);
    let settings = show.settings();
    assert_eq!(settings.base_note, 36);
    assert_eq!(settings.channel, 1);
    assert_eq!(settings.duration_ms, 650);
}

#[test]
fn supported_extremes_validate_and_invalid_numbers_fail() {
    let tmp = Temp::new();
    for (field, values) in [
        (
            "/routing/base_note",
            [json!(0), json!(64), json!(-1), json!(65)],
        ),
        (
            "/routing/channel",
            [json!(1), json!(16), json!(0), json!(17)],
        ),
        (
            "/effect/duration_ms",
            [json!(1), json!(60000), json!(0), json!(60001)],
        ),
        (
            "/effect/color/0",
            [json!(0), json!(255), json!(-1), json!(256)],
        ),
    ] {
        for (i, value) in values.into_iter().enumerate() {
            let mut doc = fixture();
            *doc.pointer_mut(field).unwrap() = value;
            assert_eq!(
                load_show(&tmp.write("show", &doc)).is_ok(),
                i < 2,
                "{field} case {i}"
            );
        }
    }
}

#[test]
fn rejects_incompatible_driver_effect_version_and_extra_fields() {
    let tmp = Temp::new();
    for (key, val) in [
        ("/driver", json!("akai/apc-mini")),
        ("/effect/id", json!("unsupported")),
        ("/version", json!(2)),
    ] {
        let mut doc = fixture();
        *doc.pointer_mut(key).unwrap() = val;
        assert!(load_show(&tmp.write("show", &doc)).is_err());
    }
    let mut doc = fixture();
    doc["effect"]["script"] = json!("run.sh");
    assert!(load_show(&tmp.write("show", &doc)).is_err());
    let double = STARTER_SHOW.replacen("\"version\": 1", "\"version\": 1, \"version\": 1", 1);
    fs::write(tmp.0.join("show"), double).unwrap();
    assert!(load_show(&tmp.0.join("show")).is_err());
}

#[test]
fn validates_manifest_before_creating_any_install_directory() {
    let tmp = Temp::new();
    let dest = tmp.0.join("installed");
    for name in [
        "../outside",
        "/tmp/p",
        "a/b",
        "a\\b",
        "-bad",
        "a b",
        "con",
        "com1",
        "",
    ] {
        let doc = json!({"name": name, "version": 1, "shows": [fixture()]});
        assert!(install_pack(&tmp.write("input.padpack", &doc), &dest).is_err());
    }
    for doc in [
        json!({"name":"ok","version":1,"shows":[]}),
        json!({"name":"ok","version":1,"shows":[fixture(),fixture()]}),
        json!({"name":"ok","version":1,"shows":vec![fixture();65]}),
        json!({"name":"ok","version":1,"shows":[fixture()],"files":["../../anything"]}),
    ] {
        assert!(install_pack(&tmp.write("input.padpack", &doc), &dest).is_err());
    }
    assert!(!dest.exists());
    let bytes = tmp.0.join("input.padpack");
    fs::write(&bytes, b"PK\x03\x04").unwrap();
    assert!(load_pack(&bytes).is_err());
}

#[test]
fn rejects_oversized_files_before_parsing() {
    let tmp = Temp::new();
    let p = tmp.0.join("large");
    for (limit, is_pack) in [(MAX_SHOW_BYTES, false), (MAX_PACK_BYTES, true)] {
        fs::write(&p, vec![b' '; limit + 1]).unwrap();
        let err = if is_pack {
            load_pack(&p).unwrap_err()
        } else {
            load_show(&p).unwrap_err()
        };
        assert_eq!(err.kind(), ErrorKind::InvalidData);
        assert!(err.to_string().contains("limit"));
    }
}

#[test]
fn create_install_round_trip_and_no_clobber() {
    let tmp = Temp::new();
    let show = tmp.0.join("starter.json");
    let pack = tmp.0.join("out.padpack");
    create_show(&show).unwrap();
    create_pack(&show, &pack).unwrap();
    assert_eq!(
        create_show(&show).unwrap_err().kind(),
        ErrorKind::AlreadyExists
    );
    assert_eq!(
        create_pack(&show, &pack).unwrap_err().kind(),
        ErrorKind::AlreadyExists
    );
    let installed = install_pack(&pack, &tmp.0.join("library")).unwrap();
    assert!(installed.ends_with(Path::new("library/aurora.padpack")));
    assert_eq!(load_pack(&installed).unwrap(), starter_pack().unwrap());
    fs::write(&installed, b"keep me").unwrap();
    assert_eq!(
        install_pack(&pack, installed.parent().unwrap())
            .unwrap_err()
            .kind(),
        ErrorKind::AlreadyExists
    );
    assert_eq!(fs::read(installed).unwrap(), b"keep me");
}

#[test]
fn simultaneous_installers_publish_one_complete_pack() {
    let tmp = Temp::new();
    let pack = tmp.write(
        "input",
        &json!({"name":"race","version":1,"shows":[fixture()]}),
    );
    let dir = tmp.0.join("library");
    let errors = std::thread::scope(|scope| {
        let a = scope.spawn(|| install_pack(&pack, &dir));
        let b = scope.spawn(|| install_pack(&pack, &dir));
        [a.join().unwrap(), b.join().unwrap()]
            .into_iter()
            .filter_map(Result::err)
            .collect::<Vec<_>>()
    });
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].kind(), ErrorKind::AlreadyExists);
    assert_eq!(load_pack(&dir.join("race.padpack")).unwrap().shows.len(), 1);
    assert_eq!(fs::read_dir(dir).unwrap().count(), 1);
}
