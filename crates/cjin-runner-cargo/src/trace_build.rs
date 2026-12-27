use super::{cargo, Cargo};
use cjin_runner::{stopped_fault, RunFault, StepFault, StopKind};
use cjin_tracer::Traced;
use std::path::Path;

fn reached_build_limit(trace: &Traced, limit: std::time::Duration) -> bool {
    trace.over_limit || (trace.code.is_none() && trace.signal.is_none() && !trace.told
        && trace.fault.is_none() && trace.wall >= limit)
}

impl Cargo<'_> {
    pub(super) fn trace_build(&self, workspace: &Path, args: &[String], reason: &str,
        classify: impl FnOnce(&str, std::time::Instant) -> Option<StepFault>) -> Result<(Traced, bool), StepFault> {
        let (limit, bounded) = cjin_runner::build_limit();
        if let Some(kind) = cjin_runner::launch_refused() {
            return Err(stopped_fault(kind, "the Cargo build").into());
        }
        let mut keep = super::rebuild::flags(&self.ctx);
        keep.retain(|key| !super::wrappers::WRAPPERS.contains(&key.as_str()));
        keep.extend(["CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR", "CARGO_NET_OFFLINE", "CARGO_BUILD_TARGET",
            "CARGO_INCREMENTAL", "SDKROOT", "MACOSX_DEPLOYMENT_TARGET"].map(String::from));
        let env = self.workspace_env(workspace)?;
        let mut trace = self.ctx.tracer.trace(&cargo(), args, self.ctx.evaluator.top(), &keep, &env, limit, self.ctx.tools);
        if let Some(met) = cjin_execution::no_temp_folder(&trace) {
            return Err(met.into());
        }
        let unseen = !trace.unseen.is_empty();
        trace.unseen.retain(|entry| cjin_tracer::accepted_unseen(entry).is_none());
        self.protected.lock().unwrap_or_else(|e| e.into_inner()).extend(cjin_execution::take_protected(&mut trace.unseen));
        if !trace.unseen.is_empty() {
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(format!(
                "the tracer could not see {} while building {}.", trace.unseen.join(", "), workspace.display()
            ));
        }
        let seen = trace.seen.unwrap_or_else(std::time::Instant::now);
        self.check_build_stop(&trace, workspace, limit, bounded, reason, seen)?;
        if trace.code != Some(0) {
            return Err(failed_build(trace, seen, classify));
        }
        Ok((trace, unseen))
    }

    fn check_build_stop(&self, trace: &Traced, workspace: &Path, limit: std::time::Duration,
        bounded: bool, reason: &str, seen: std::time::Instant) -> Result<(), StepFault> {
        if trace.refused {
            return Err(stopped_fault(cjin_runner::launch_refused().unwrap_or(StopKind::Refused), "the Cargo build").into());
        }
        if reached_build_limit(trace, limit) {
            if bounded {
                let message = cjin_runner::stopped_text("the Cargo build", limit, true, reason);
                return Err(RunFault::Stopped(StopKind::Bound, message).into());
            }
            return Err(cjin_runner::own_limit_fault("the Cargo build", limit, reason, seen).into());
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

fn failed_build(trace: Traced, seen: std::time::Instant,
    classify: impl FnOnce(&str, std::time::Instant) -> Option<StepFault>) -> StepFault {
    if let Some(fault) = classify(&format!("{}\n{}", trace.why, trace.output), seen) {
        return fault;
    }
    if trace.code.is_none() && trace.signal.is_none() {
        return cjin_runner::MetFault {
            met: seen, fault: cjin_cases::ToolFault::internal(), cause: format!("cargo: cargo build: {}", trace.why),
        }.into();
    }
    let tail: Vec<_> = trace.output.lines().filter(|l| !l.starts_with("{\"reason\":\"compiler-artifact\"")).rev().take(10).collect();
    let prefix = cjin_runner::build_prefix(trace.code, trace.signal);
    let cause = trace.signal.map_or(trace.why, |n| format!("signal {}", cjin_runner::signal_name(n)));
    format!("{prefix}Cargo build failed {cause}: {}", tail.join("\n")).into()
}

#[cfg(test)]
#[path = "trace_build_tests.rs"]
mod tests;
