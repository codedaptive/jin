use crate::CliTing;
use cjin_ting::TingError;
use std::io::{ErrorKind, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

impl CliTing {
    /// Runs `ccting args` (the repository's top after a last `-p`; `changed` on its standard input, written by a thread
    /// of its own so a call that stops reading cannot hold Jin past the bound), in a process group of its own, stopped
    /// with every process it started at the invocation's deadline when it has one (ruling 61); its output is read until
    /// its pipes close or a moment after it ends, so a process it left running cannot hold Jin. Once the deadline has
    /// passed, no call is started.
    pub(crate) fn run(&self, args: &[&str], changed: Option<&[String]>) -> Result<String, TingError> {
        if self.past_deadline() {
            return Err(stopped(args));
        }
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
        let mut child = cjin_runner::own_group(&mut command).spawn().map_err(|error| match error.kind() {
            ErrorKind::NotFound => TingError::NotFound,
            _ => TingError::Other(error.to_string()),
        })?;
        let input: Vec<String> = changed.map(<[String]>::to_vec).unwrap_or_default();
        let writer = child.stdin.take().map(|mut pipe| std::thread::spawn(move || {
            input.iter().try_for_each(|file| writeln!(pipe, "{file}"))
        }));
        let pipes = cjin_runner::Pipes::take(&mut child);
        let status = loop {
            if let Some(status) = child.try_wait().map_err(|e| TingError::Other(e.to_string()))? {
                break status;
            }
            if self.past_deadline() {
                cjin_runner::stop_tree(&mut child);
                return Err(stopped(args));
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        let (stdout, stderr) = pipes.finish();
        if !status.success() {
            let message = String::from_utf8_lossy(&stderr);
            if message.contains("Ting not initialized in ") {
                return Err(TingError::NoIndex(self.top.clone()));
            }
            return Err(TingError::Other(format!("{status}: {}", message.trim())));
        }
        let grace = Instant::now() + cjin_runner::PIPE_GRACE;
        while writer.as_ref().is_some_and(|w| !w.is_finished()) && Instant::now() < grace {
            std::thread::sleep(Duration::from_millis(5));
        }
        let sent = match writer {
            Some(w) if w.is_finished() => w.join().unwrap_or_else(|_| Err(std::io::Error::other("cannot write to ccting"))),
            Some(_) => Err(std::io::Error::other("ccting ended without reading all the files it was given")),
            None => Ok(()),
        };
        sent.map_err(|e| TingError::Other(e.to_string()))?;
        String::from_utf8(stdout).map_err(|e| TingError::Other(e.to_string()))
    }

    /// Whether the invocation's deadline, when it has one, has passed.
    fn past_deadline(&self) -> bool {
        self.deadline.is_some_and(|end| Instant::now() >= end)
    }
}

/// The error of a `ccting args` call the invocation's bound stopped, or kept from starting.
fn stopped(args: &[&str]) -> TingError {
    TingError::Other(format!(
        "ccting {} was stopped at the bound --within gave this invocation, with every process it started. Give a larger \
         --within, or none.", args.join(" ")
    ))
}
