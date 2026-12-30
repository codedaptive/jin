use crate::{MetFault, RunFault, StepFault, StopKind};
use std::process::ExitStatus;
use std::time::{Duration, Instant};

mod tail;

pub struct Ended {
    pub seen: Instant,
    pub limit_met: Option<Instant>,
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
        program: &str, (end, cut, fault, seen): (crate::WaitEnd, bool, Option<MetFault>, Instant),
        drained: crate::Drained, limit: Duration, bounded: bool, limit_at: Instant,
    ) -> Self {
        let bounded = bounded || cut;
        let limit_met = (matches!(end, crate::WaitEnd::Deadline) && !bounded).then_some(limit_at);
        let (status, stop) = Self::status_and_stop(end, crate::run_ended_by(bounded));
        let held = drained.held && status.is_some();
        if held {
            crate::held_open_by(program, &drained.holders);
        }
        Self {
            seen,
            limit_met,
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

    pub fn output(self, what: &str, reason: &str) -> Result<String, StepFault> {
        if let Some(stop @ (StopKind::Refused | StopKind::Ended)) = self.stop {
            return Err(crate::stopped_fault(stop, what).into());
        }
        match (self.status, self.limit_met) {
            (Some(status), _) if status.success() => Ok(self.stdout),
            (Some(status), _) => {
                let cause = crate::exit_signal(&status).map_or_else(|| status.to_string(), |n| format!("signal {}", crate::signal_name(n)));
                Err(format!("{what} exited with {cause}:\n{}", self.tail()).into())
            }
            (None, _) if self.cut => Err(RunFault::Stopped(StopKind::Bound, crate::cut_text(what)).into()),
            (None, Some(met)) => Err(crate::own_limit_fault(what, self.limit, reason, met).into()),
            (None, None) => Err(crate::stopped_fault(StopKind::Bound, what).into()),
        }
    }

    pub(crate) fn too_late(limit: Duration, bounded: bool, stop: Option<StopKind>) -> Option<Ended> {
        let kind = stop.or((bounded && limit.is_zero()).then_some(StopKind::Bound))?;
        let by_bound = kind == StopKind::Bound;
        Some(Ended {
            seen: Instant::now(), status: None, stdout: String::new(), stderr: String::new(), limit, bounded: bounded || by_bound,
            cut: false, held: false, stop: (!by_bound).then_some(kind), fault: None, limit_met: None,
        })
    }
}

#[cfg(test)]
#[path = "ended_tests.rs"]
mod tests;
