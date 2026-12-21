use super::{cargo, Cargo};
use cjin_tracer::Traced;
use std::path::Path;
use std::time::Instant;

impl Cargo<'_> {
    pub(super) fn trace_build(&self, workspace: &Path, args: &[String], packages: &[String],
        keep: &[String], env: &[(String, String)], reason: &str, end: Option<Instant>) -> Result<(Traced, bool), String> {
        let (limit, bounded) = cjin_runner::build_limit(end);
        if cjin_runner::stop_requested() {
            return Err(cjin_runner::told_to_stop("the Cargo build"));
        }
        if limit.is_zero() {
            return Err(cjin_runner::stopped_text("the Cargo build", cjin_runner::build_deadline(), bounded, reason));
        }
        let mut trace = self.ctx.tracer.trace(&cargo(), args, self.ctx.evaluator.top(), keep, env, limit);
        let unseen = !trace.unseen.is_empty();
        if let Some(reason) = cjin_execution::take_untraced(&mut trace.unseen) {
            let runner = self.ctx.config.runners.iter().find(|r| r.kind == "cargo")
                .map_or("cargo", |r| r.name.as_str());
            let packages = if packages.is_empty() {
                workspace.strip_prefix(self.ctx.evaluator.top()).unwrap_or(workspace).display().to_string()
            } else {
                packages.join(", ")
            };
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(format!(
                "{runner}: tracer could not start: {reason}; built untraced: {packages}, tests whose build nothing tells cover every tracked file"
            ));
        }
        if trace.told || cjin_runner::stop_requested() {
            return Err(cjin_runner::told_to_stop("the Cargo build"));
        }
        if trace.over_limit {
            return Err(cjin_runner::stopped_text("the Cargo build", cjin_runner::build_deadline(), bounded, reason));
        }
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
