use super::{cargo, Cargo};
use cjin_tracer::Traced;
use std::path::Path;

impl Cargo<'_> {
    pub(super) fn trace_build(&self, workspace: &Path, args: &[String], keep: &[String],
        env: &[(String, String)], reason: &str) -> Result<(Traced, bool), String> {
        let (limit, bounded) = cjin_runner::build_limit();
        if cjin_runner::stop_requested() {
            return Err(cjin_runner::told_to_stop("the Cargo build"));
        }
        if bounded && limit.is_zero() {
            return Err(cjin_runner::stopped_text("the Cargo build", limit, bounded, reason));
        }
        let mut trace = self.ctx.tracer.trace(&cargo(), args, self.ctx.evaluator.top(), keep, env, limit, self.ctx.tools);
        if trace.told || cjin_runner::stop_requested() {
            return Err(cjin_runner::told_to_stop("the Cargo build"));
        }
        if trace.over_limit {
            return Err(cjin_runner::stopped_text("the Cargo build", limit, bounded, reason));
        }
        let unseen = !trace.unseen.is_empty();
        trace.unseen.retain(|entry| cjin_tracer::accepted_unseen(entry).is_none());
        self.protected.lock().unwrap_or_else(|e| e.into_inner()).extend(cjin_execution::take_protected(&mut trace.unseen));
        if !trace.unseen.is_empty() {
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(format!(
                "the tracer could not see {} while building {}.", trace.unseen.join(", "), workspace.display()
            ));
        }
        if trace.code != Some(0) {
            let tail: Vec<_> = trace.output.lines().filter(|l| !l.starts_with("{\"reason\":\"compiler-artifact\"")).rev().take(10).collect();
            let prefix = cjin_runner::build_prefix(trace.code);
            return Err(format!("{prefix}Cargo build failed {}: {}", trace.why, tail.join("\n")));
        }
        Ok((trace, unseen))
    }
}
