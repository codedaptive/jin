use super::{cargo, failed_reads::FailedReads, Cargo};
use cjin_runner::{stopped_fault, RunFault, StepFault};
use cjin_tracer::Traced;
use std::path::Path;

impl Cargo<'_> {
    pub(super) fn trace_build(&self, workspace: &Path, listing_roots: (&[String], bool), args: &[String],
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
        let started = std::time::SystemTime::now();
        let begun = std::time::Instant::now();
        let mut trace = self.ctx.tracer.trace(&cargo(), args, self.ctx.evaluator.top(), &keep, &env, limit, self.ctx.tools);
        if let Some(met) = cjin_execution::no_temp_folder(&trace) {
            return Err(met.into());
        }
        let explained = trace.unseen.iter().any(|entry| cjin_tracer::protected_program(entry).is_some());
        let forbidden = trace.unseen.iter().any(|entry| cjin_execution::trace_forbidden(entry));
        trace.unseen.retain(|entry| cjin_tracer::accepted_unseen(entry).is_none());
        self.protected.lock().unwrap_or_else(|e| e.into_inner()).extend(cjin_execution::take_protected(&mut trace.unseen));
        let missed = !trace.unseen.is_empty();
        if missed {
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(format!(
                "the tracer could not see {} while building {}.", trace.unseen.join(", "), workspace.display()
            ));
        }
        self.check_build_stop(&trace, workspace, limit, bounded, begun)?;
        if trace.code != Some(0) {
            let seen = trace.seen.unwrap_or_else(std::time::Instant::now);
            let (roots, for_listing) = listing_roots;
            let observed = trace.code.filter(|_| for_listing && !missed && !forbidden);
            let fault = failed_build(&trace, seen, classify);
            if let (Some(_), StepFault::Run(RunFault::Failed(_))) = (observed, &fault) {
                let saved = FailedReads {
                    fault: fault.clone(), started, evidence: cjin_execution::evidence_from_trace(&trace),
                    reads: trace.reads, kinds: trace.kinds, unresolved: trace.unresolved,
                };
                self.failed_reads.lock().unwrap_or_else(|e| e.into_inner())
                    .extend(roots.iter().cloned().zip(std::iter::repeat_n(saved, roots.len())));
            }
            return Err(fault);
        }
        Ok((trace, explained))
    }
}

fn failed_build(trace: &Traced, seen: std::time::Instant,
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
    let cause = trace.signal.map_or_else(|| trace.why.clone(), |n| format!("signal {}", cjin_runner::signal_name(n)));
    format!("{prefix}Cargo build failed {cause}: {}", tail.join("\n")).into()
}

#[cfg(test)]
#[path = "trace_build_tests.rs"]
mod tests;
