use std::ffi::OsStr;
use std::io::{self, Write};
use std::process::{Child, Command, Stdio};

fn spawn(mut python: Command, script: &str, args: &[&OsStr]) -> io::Result<Child> {
    python
        .args(["-I", "-X", "utf8", "-c", script])
        .args(args)
        .stdin(Stdio::piped())
        .spawn()
}

pub(super) fn run(script: &str, args: &[&OsStr], input: &[u8], purpose: &str) -> io::Result<()> {
    let child = spawn(Command::new("python3"), script, args);
    #[cfg(windows)]
    let child = child.or_else(|error| {
        if error.kind() != io::ErrorKind::NotFound {
            return Err(error);
        }
        let mut launcher = Command::new("py");
        launcher.arg("-3");
        spawn(launcher, script, args)
    });
    let mut child = child.map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            io::Error::new(error.kind(), format!("install Python 3 to {purpose}"))
        } else {
            error
        }
    })?;
    let input_result = child.stdin.take().expect("piped stdin").write_all(input);
    let status = child.wait()?;
    input_result?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "Python failed to {purpose} ({status})"
        )))
    }
}
