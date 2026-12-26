use crate::{MetFault, RunFault, StopKind};
use std::process::ExitStatus;
use std::time::Duration;

mod tail;

pub struct Ended {
    pub status: Option<ExitStatus>,
    pub stdout: String,
    pub stderr: String,
    pub limit: Duration,
    pub bounded: bool,
    pub cut: bool,
    pub held: bool,
    pub stop: Option<StopKind>,
    pub fault: Option<MetFault>,
}

impl Ended {
    pub(crate) fn from_drained(
        program: &str, end: crate::WaitEnd, drained: crate::Drained, limit: Duration, bounded: bool, cut: bool,
        fault: Option<MetFault>,
    ) -> Self {
        let (status, stop) = Self::status_and_stop(end, crate::run_ended_by(bounded));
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
            cut,
            held,
            stop,
            fault,
        }
    }

    pub(crate) fn status_and_stop(
        end: crate::WaitEnd, ended_by: Option<StopKind>,
    ) -> (Option<ExitStatus>, Option<StopKind>) {
        match end {
            crate::WaitEnd::Exited(status) => (Some(status), None),
            crate::WaitEnd::Stopped if ended_by != Some(StopKind::Bound) => (None, Some(StopKind::Ended)),
            crate::WaitEnd::Stopped | crate::WaitEnd::Deadline => (None, None),
        }
    }

    pub fn output(self, what: &str, reason: &str) -> Result<String, RunFault> {
        if let Some(stop @ (StopKind::Refused | StopKind::Ended)) = self.stop {
            return Err(crate::stopped_fault(stop, what));
        }
        match self.status {
            Some(status) if status.success() => Ok(self.stdout),
            Some(status) => {
                let cause = crate::exit_signal(&status).map_or_else(|| status.to_string(), |n| format!("signal {}", crate::signal_name(n)));
                Err(RunFault::Failed(format!("{what} exited with {cause}:\n{}", self.tail())))
            }
            None if self.cut => Err(RunFault::Stopped(StopKind::Bound, crate::cut_text(what))),
            None if self.bounded => Err(crate::stopped_fault(StopKind::Bound, what)),
            None => Err(RunFault::Failed(crate::stopped_text(what, self.limit, false, reason))),
        }
    }

    pub(crate) fn too_late(limit: Duration, bounded: bool, stop: Option<StopKind>) -> Option<Ended> {
        let kind = stop.or((bounded && limit.is_zero()).then_some(StopKind::Bound))?;
        let by_bound = kind == StopKind::Bound;
        Some(Ended {
            status: None, stdout: String::new(), stderr: String::new(), limit, bounded: bounded || by_bound,
            cut: false, held: false, stop: (!by_bound).then_some(kind), fault: None,
        })
    }
}

#[cfg(test)]
#[path = "ended_tests.rs"]
mod tests;
