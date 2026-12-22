use std::process::ExitStatus;
use std::time::Duration;

pub struct Ended {
    pub status: Option<ExitStatus>,
    pub stdout: String,
    pub stderr: String,
    pub limit: Duration,
    pub bounded: bool,
    pub held: bool,
    pub stopped: bool,
}

impl Ended {
    pub(crate) fn from_drained(
        program: &str, end: crate::WaitEnd, drained: crate::Drained, limit: Duration, bounded: bool,
    ) -> Self {
        let (status, stopped) = match end {
            crate::WaitEnd::Exited(status) => (Some(status), false),
            crate::WaitEnd::Deadline => (None, false),
            crate::WaitEnd::Stopped => (None, true),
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
            stopped,
        }
    }

    pub fn output(self, what: &str, reason: &str) -> Result<String, String> {
        if self.stopped {
            return Err(crate::told_to_stop(what));
        }
        match self.status {
            Some(status) if status.success() => Ok(self.stdout),
            Some(status) => {
                let text = format!("{}\n{}", self.stdout, self.stderr);
                let tail: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).rev().take(15).collect();
                Err(format!("{what} exited with {status}:\n{}", tail.into_iter().rev().collect::<Vec<_>>().join("\n")))
            }
            None => Err(crate::stopped_text(what, self.limit, self.bounded, reason)),
        }
    }

    pub(crate) fn too_late(limit: Duration, bounded: bool) -> Option<Ended> {
        let stopped = crate::stop_requested();
        (stopped || (bounded && limit.is_zero())).then(|| Ended {
            status: None, stdout: String::new(), stderr: String::new(), limit, bounded, held: false, stopped,
        })
    }
}
