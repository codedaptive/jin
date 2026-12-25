use crate::StopKind;
use std::process::ExitStatus;
use std::time::Duration;

pub struct Ended {
    pub status: Option<ExitStatus>,
    pub stdout: String,
    pub stderr: String,
    pub limit: Duration,
    pub bounded: bool,
    pub held: bool,
    pub stop: Option<StopKind>,
}

impl Ended {
    pub(crate) fn from_drained(
        program: &str, end: crate::WaitEnd, drained: crate::Drained, limit: Duration, bounded: bool,
    ) -> Self {
        let (status, stop) = match end {
            crate::WaitEnd::Exited(status) => (Some(status), None),
            crate::WaitEnd::Deadline => (None, None),
            crate::WaitEnd::Stopped => (None, Some(StopKind::Ended)),
        };
        let held = drained.held && status.is_some();
        if held {
            crate::held_open_by(program, &drained.holders);
        }
        Self {
            status,
            stdout: String::from_utf8_lossy(&drained.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&drained.stderr).into_owned(),
            limit,
            bounded,
            held,
            stop,
        }
    }

    pub fn output(self, what: &str, reason: &str) -> Result<String, String> {
        match self.stop {
            Some(StopKind::Refused) => return Err(crate::refused_by_stop(what)),
            Some(StopKind::Ended) => return Err(crate::told_to_stop(what)),
            None => {}
        }
        match self.status {
            Some(status) if status.success() => Ok(self.stdout),
            Some(status) => {
                let text = format!("{}\n{}", self.stdout, self.stderr);
                let tail: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).rev().take(15).collect();
                let cause = crate::exit_signal(&status).map_or_else(|| status.to_string(), |n| format!("signal {}", crate::signal_name(n)));
                Err(format!("{what} exited with {cause}:\n{}", tail.into_iter().rev().collect::<Vec<_>>().join("\n")))
            }
            None => Err(crate::stopped_text(what, self.limit, self.bounded, reason)),
        }
    }

    pub(crate) fn too_late(limit: Duration, bounded: bool, stopped: bool) -> Option<Ended> {
        (stopped || (bounded && limit.is_zero())).then(|| Ended {
            status: None, stdout: String::new(), stderr: String::new(), limit, bounded, held: false,
            stop: stopped.then_some(StopKind::Refused),
        })
    }
}
