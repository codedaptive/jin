use super::Cargo;
use cjin_runner::{stopped_fault, RunFault, StepFault, StopKind};
use cjin_tracer::Traced;
use std::path::Path;
use std::time::{Duration, Instant};

fn reached_build_limit(trace: &Traced, begun: Instant, limit: Duration) -> Option<Instant> {
    trace.over_limit.or_else(|| {
        (trace.code.is_none() && trace.signal.is_none() && !trace.told && trace.fault.is_none() && trace.wall >= limit)
            .then(|| begun + limit)
            .filter(|end| trace.unfinished.as_ref().is_none_or(|wait| wait.met >= *end))
    })
}

impl Cargo<'_> {
    pub(super) fn check_build_stop(&self, trace: &Traced, workspace: &Path, limit: Duration,
        bounded: bool, begun: Instant) -> Result<(), StepFault> {
        if trace.refused {
            return Err(stopped_fault(cjin_runner::launch_refused().unwrap_or(StopKind::Refused), "the Cargo build").into());
        }
        if let Some(deadline) = reached_build_limit(trace, begun, limit) {
            if bounded {
                return Err(stopped_fault(StopKind::Bound, "the Cargo build").into());
            }
            return Err(cjin_runner::own_limit_fault("the Cargo build", limit, "build-timeout", deadline).into());
        }
        if trace.told || cjin_runner::ended_after_stop(trace.seen, cjin_runner::stop_requested_at()) {
            return Err(stopped_fault(cjin_runner::run_ended_by(bounded).unwrap_or(StopKind::Ended), "the Cargo build").into());
        }
        if let Some(start) = &trace.fault {
            let met = cjin_runner::MetFault::new("cargo", "cargo build", &start.cause, &start.reason, start.met);
            if cjin_runner::deadline().is_none_or(|end| start.met < end) {
                return Err(met.into());
            }
            self.bound_faults.record(&super::fault_key::fault_key(workspace), met);
            return Err(RunFault::Stopped(StopKind::Bound, cjin_runner::cut_text("the Cargo build")).into());
        }
        if trace.seen.is_some_and(|seen| cjin_runner::past_bound(seen, cjin_runner::deadline())) {
            return Err(RunFault::Stopped(StopKind::Bound, cjin_runner::cut_text("the Cargo build")).into());
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "check_build_stop_tests.rs"]
mod tests;
