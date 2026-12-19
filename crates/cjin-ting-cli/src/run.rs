use crate::{parse_not_yet::parse_not_yet, preview::preview, CliTing};
use cjin_ting::{NotReady, TingError};
use std::io::{ErrorKind, Write};
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

impl CliTing {
    pub(crate) fn run(&self, args: &[&str], changed: Option<&[String]>, until: Option<Instant>) -> Result<String, TingError> {
        let (status, stdout, stderr) = self.call(args, changed, until)?;
        if let Some(why) = parse_not_yet(&stdout).map_err(TingError::Other)? {
            return Err(TingError::NotYet { folder: self.top.clone(), why });
        }
        if !status.success() {
            if stderr.contains("Ting not initialized in ") {
                return Err(TingError::NoIndex(self.top.clone()));
            }
            if let Some(folder) = crate::nothing_indexed::nothing_indexed(&stderr) {
                return Err(TingError::NothingIndexedUnder(folder));
            }
            return Err(TingError::Other(format!("{status}: {}", stderr.trim())));
        }
        if args.contains(&"--json") && serde_json::from_str::<serde::de::IgnoredAny>(&stdout).is_err() {
            return Err(TingError::NotReady(NotReady::PlainText(preview(&stdout).into())));
        }
        Ok(stdout)
    }

    pub(crate) fn call(
        &self,
        args: &[&str],
        changed: Option<&[String]>,
        until: Option<Instant>,
    ) -> Result<(ExitStatus, String, String), TingError> {
        crate::refuse_after_stop::refuse_after_stop(args)?;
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
        let (mut child, mut family) = cjin_runner::held_spawn(&mut command).map_err(|error| match error.kind() {
            ErrorKind::NotFound => TingError::NotFound,
            _ => TingError::Other(error.to_string()),
        })?;
        let input: Vec<String> = changed.map(<[String]>::to_vec).unwrap_or_default();
        let writer = child.stdin.take().map(|mut pipe| std::thread::spawn(move || {
            input.iter().try_for_each(|file| writeln!(pipe, "{file}"))
        }));
        let pipes = cjin_runner::Pipes::take(&mut child);
        let status = self.wait_for_call(&mut child, &mut family, args, until)?;
        let cjin_runner::Drained { stdout, stderr, held, holders } = pipes.drain();
        if held {
            cjin_runner::held_open_by(&self.program.to_string_lossy(), &holders);
        }
        if cjin_runner::stop_requested() {
            return Err(crate::stopped_call::stopped_call(args));
        }
        let stderr = String::from_utf8_lossy(&stderr).into_owned();
        if !status.success() {
            return Ok((status, String::from_utf8_lossy(&stdout).into_owned(), stderr));
        }
        let grace = cjin_runner::deadline().map_or(Instant::now() + procio::PIPE_GRACE, |bound| bound.min(Instant::now() + procio::PIPE_GRACE));
        while writer.as_ref().is_some_and(|w| !w.is_finished()) && Instant::now() < grace && !cjin_runner::stop_requested() {
            std::thread::sleep(Duration::from_millis(5));
        }
        let sent = match writer {
            Some(w) if w.is_finished() => w.join().unwrap_or_else(|_| Err(std::io::Error::other("cannot write to ccting"))),
            Some(_) => Err(std::io::Error::other("ccting ended without reading all the files it was given")),
            None => Ok(()),
        };
        if cjin_runner::stop_requested() {
            return Err(crate::stopped_call::stopped_call(args));
        }
        sent.map_err(|e| TingError::Other(e.to_string()))?;
        Ok((status, String::from_utf8(stdout).map_err(|e| TingError::Other(e.to_string()))?, stderr))
    }

    pub(crate) fn past_deadline(&self) -> bool {
        self.deadline.is_some_and(|end| Instant::now() >= end)
    }
}

pub(crate) fn stopped(args: &[&str]) -> TingError {
    TingError::Other(format!(
        "ccting {} was stopped at the bound --within gave this invocation, with every process it started. Give a larger \
         --within, or none.", args.join(" ")
    ))
}
