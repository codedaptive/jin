use crate::CliTing;
use cjin_ting::TingError;
use std::io::{ErrorKind, Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

impl CliTing {
    /// Runs `ccting args` (the repository's top after a last `-p`; `changed` on its standard input), stopped at the
    /// invocation's deadline when it has one.
    pub(crate) fn run(&self, args: &[&str], changed: Option<&[String]>) -> Result<String, TingError> {
        let mut command = Command::new(&self.program);
        command.args(args).stdout(Stdio::piped()).stderr(Stdio::piped());
        if args.last() == Some(&"-p") {
            command.arg(&self.top);
        }
        if changed.is_some() {
            command.arg("--stdin").stdin(Stdio::piped());
        } else {
            command.stdin(Stdio::null());
        }
        let mut child = command.spawn().map_err(|error| match error.kind() {
            ErrorKind::NotFound => TingError::NotFound,
            _ => TingError::Other(error.to_string()),
        })?;
        let sent = match (changed, child.stdin.take()) {
            (Some(files), Some(mut input)) => files.iter().try_for_each(|file| writeln!(input, "{file}")),
            _ => Ok(()),
        };
        let mut out = child.stdout.take().ok_or_else(|| TingError::Other("no standard output".into()))?;
        let mut err = child.stderr.take().ok_or_else(|| TingError::Other("no standard error".into()))?;
        let reader = std::thread::spawn(move || {
            let mut text = Vec::new();
            out.read_to_end(&mut text).map(|_| text)
        });
        let errors = std::thread::spawn(move || {
            let mut text = Vec::new();
            let _ = err.read_to_end(&mut text);
            text
        });
        let status = loop {
            if let Some(status) = child.try_wait().map_err(|e| TingError::Other(e.to_string()))? {
                break status;
            }
            if self.deadline.is_some_and(|end| Instant::now() >= end) {
                let _ = child.kill();
                let _ = child.wait();
                return Err(TingError::Other(format!(
                    "ccting {} was stopped at the bound --within gave this invocation (and one test's limit). Give a \
                     larger --within, or none.", args.join(" ")
                )));
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        let stdout = reader.join().map_err(|_| TingError::Other("cannot read ccting's output".into()))?
            .map_err(|e| TingError::Other(e.to_string()))?;
        let stderr = errors.join().unwrap_or_default();
        if !status.success() {
            let message = String::from_utf8_lossy(&stderr);
            if message.contains("Ting not initialized in ") {
                return Err(TingError::NoIndex(self.top.clone()));
            }
            return Err(TingError::Other(format!("{status}: {}", message.trim())));
        }
        sent.map_err(|e| TingError::Other(e.to_string()))?;
        String::from_utf8(stdout).map_err(|e| TingError::Other(e.to_string()))
    }
}
