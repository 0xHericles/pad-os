use super::{invalid, Options};
use serde::{Deserialize, Serialize};
use std::io;
use std::process::{Child, Command, Stdio};

const TIMING: &str = include_str!("../assets/live/Flower_APC64/flower-timing.json");
// Execute the exact compositor installed in Live. Only timing and presentation
// differ between the physical controller and this terminal client.
const PREVIEW: &str = concat!(
    include_str!("../assets/live/Flower_APC64/session_lights.py"),
    "\n",
    include_str!("../assets/live/preview.py")
);

#[derive(Deserialize)]
struct Timing {
    session_clips: Vec<Clip>,
}

#[derive(Deserialize)]
struct Clip {
    name: String,
    kind: String,
    scene: usize,
    track: usize,
    duration_beats: f64,
}

#[derive(Serialize)]
struct Cue {
    id: String,
    name: String,
    track: usize,
    scene: usize,
    duration_beats: f64,
}

fn catalog() -> io::Result<Vec<Cue>> {
    let timing: Timing = serde_json::from_str(TIMING)?;
    let mut cues = Vec::new();
    for clip in timing.session_clips {
        if clip.kind != "AudioClip" || clip.name.starts_with("Flor · ") {
            continue;
        }
        let (id, _) = clip
            .name
            .split_once(" · ")
            .ok_or_else(|| invalid("invalid cue name in the bundled timing manifest"))?;
        cues.push(Cue {
            id: id.to_owned(),
            name: clip.name,
            track: clip.track,
            scene: clip.scene,
            duration_beats: clip.duration_beats,
        });
    }
    Ok(cues)
}

pub(super) fn cues(args: &[String]) -> io::Result<()> {
    let opts = Options::parse(args, &["--json"], &[], 0)?;
    let cues = catalog()?;
    if opts.values.contains_key("--json") {
        println!("{}", serde_json::to_string(&cues)?);
    } else {
        println!("ID      Track  Scene  Beats  Session clip");
        for cue in cues {
            println!(
                "{:<7} {:>5}  {:>5}  {:>5}  {}",
                cue.id, cue.track, cue.scene, cue.duration_beats, cue.name
            );
        }
    }
    Ok(())
}

fn decimal_value(opts: &Options<'_>, key: &str) -> io::Result<Option<f64>> {
    opts.values
        .get(key)
        .map(|raw| {
            raw.parse::<f64>()
                .ok()
                .filter(|value| value.is_finite())
                .ok_or_else(|| invalid(format!("{key} requires a finite number")))
        })
        .transpose()
}

fn spawn_renderer(mut python: Command) -> io::Result<Child> {
    python
        .args(["-I", "-X", "utf8", "-c", PREVIEW])
        .stdin(Stdio::piped())
        .spawn()
}

fn renderer() -> io::Result<Child> {
    let child = spawn_renderer(Command::new("python3"));
    #[cfg(windows)]
    let child = child.or_else(|error| {
        if error.kind() != io::ErrorKind::NotFound {
            return Err(error);
        }
        let mut launcher = Command::new("py");
        launcher.arg("-3");
        spawn_renderer(launcher)
    });
    child.map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            io::Error::new(
                error.kind(),
                "install Python 3 to preview the Live renderer",
            )
        } else {
            error
        }
    })
}

pub(super) fn preview(args: &[String]) -> io::Result<()> {
    let opts = Options::parse(args, &["--json"], &["--beat", "--bpm"], 1)?;
    let query = opts
        .paths
        .first()
        .ok_or_else(|| invalid("specify a cue from 'pad live cues'"))?
        .trim()
        .to_lowercase();
    let cue = catalog()?
        .into_iter()
        .find(|cue| {
            let title = cue.name.split_once(" · ").map_or("", |(_, title)| title);
            [&cue.id, &cue.name, title]
                .iter()
                .any(|candidate| candidate.to_lowercase() == query)
        })
        .ok_or_else(|| invalid("unknown cue; use 'pad live cues' to list available IDs"))?;
    let beat = decimal_value(&opts, "--beat")?;
    if beat.is_some_and(|beat| !(0.0..=cue.duration_beats).contains(&beat)) {
        return Err(invalid(format!(
            "--beat must be between 0 and {}",
            cue.duration_beats
        )));
    }
    let bpm = decimal_value(&opts, "--bpm")?.unwrap_or(126.0);
    if bpm <= 0.0 || !(cue.duration_beats * 60.0 / bpm).is_finite() {
        return Err(invalid("--bpm must be a positive, finite tempo"));
    }
    let input = serde_json::json!({
        "cue": cue,
        "beat": beat,
        "bpm": bpm,
        "json": opts.values.contains_key("--json"),
    });
    let mut child = renderer()?;
    let input_result = serde_json::to_writer(child.stdin.take().expect("piped stdin"), &input);
    let status = child.wait()?;
    input_result?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "Live preview exited with {status}"
        )))
    }
}
