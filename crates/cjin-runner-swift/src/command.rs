//! An untraced command (a package description, a build, a listing) with a limit.
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Runs `program args` in `cwd`, stopped after `limit`: its standard output, or Err with why it failed and the last
/// lines it printed.
pub(crate) fn run(program: &str, args: &[&str], cwd: &Path, limit: Duration) -> Result<String, String> {
    let mut child = Command::new(program).args(args).current_dir(cwd).stdin(Stdio::null())
        .stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()
        .map_err(|e| format!("{program} {}: {e}", args.join(" ")))?;
    let mut out = child.stdout.take().ok_or("no standard output")?;
    let mut err = child.stderr.take().ok_or("no standard error")?;
    let reader = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = out.read_to_string(&mut text);
        text
    });
    let errors = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = err.read_to_string(&mut text);
        text
    });
    let end = Instant::now() + limit;
    let status = loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            break Some(status);
        }
        if Instant::now() >= end {
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let stdout = reader.join().unwrap_or_default();
    let stderr = errors.join().unwrap_or_default();
    match status {
        Some(status) if status.success() => Ok(stdout),
        status => {
            let why = match status {
                Some(status) => format!("exited with {status}"),
                None => format!("was stopped after {} s", limit.as_secs()),
            };
            let text = format!("{stdout}\n{stderr}");
            let tail: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).rev().take(15).collect();
            Err(format!("{program} {} {why}:\n{}", args.join(" "), tail.into_iter().rev().collect::<Vec<_>>().join("\n")))
        }
    }
}
