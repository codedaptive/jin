use super::{cargo, toolchain_env, Cargo};
use cjin_runner::{stopped_fault, RunFault, StepFault, StopKind};
use cjin_tracer::Traced;
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;

pub(super) fn flags(ctx: &cjin_execution::Execution<'_>) -> Vec<String> {
    let mut keys = cjin_rows::COMPILER_ENV.map(String::from).to_vec();
    keys.extend(ctx.config.caller_env.iter().filter(|key| key.starts_with("CARGO_PROFILE_")).cloned());
    keys
}

fn reached_build_limit(trace: &Traced, limit: std::time::Duration) -> bool {
    trace.over_limit || (trace.code.is_none() && trace.signal.is_none() && !trace.told
        && trace.fault.is_none() && trace.wall >= limit)
}

impl Cargo<'_> {
    pub(super) fn compile(&self, workspace: &Path, manifest: &str, meta: &Value, packages: &[String], reason: &str,
        listing_roots: (&[String], bool))
        -> Result<(String, BTreeSet<String>, super::units_untracked::UnitsUntracked), StepFault> {
        let mut args = ["build", "--profile", "test", "--tests", "--bins", "--examples", "--keep-going",
            "--message-format=json", "--manifest-path", manifest].map(String::from).to_vec();
        if self.listing_only {
            args.retain(|arg| arg != "--examples");
        }
        for package in packages {
            args.extend(["-p".to_string(), package.clone()]);
        }
        if super::library::has_library(meta, packages) {
            args.push("--lib".into());
        }
        self.compile_args(workspace, manifest, meta, args, reason, listing_roots)
    }

    pub(super) fn workspace_env(&self, workspace: &Path) -> Result<Vec<(String, String)>, StepFault> {
        let mut env = build_env(self)?;
        env.extend(self.target_env(workspace));
        Ok(env)
    }

    pub(super) fn trace_build(&self, workspace: &Path, args: &[String], reason: &str,
        classify: impl FnOnce(&str, std::time::Instant) -> Option<StepFault>) -> Result<(Traced, bool), StepFault> {
        let (limit, bounded) = cjin_runner::build_limit();
        if let Some(kind) = cjin_runner::launch_refused() {
            return Err(stopped_fault(kind, "the Cargo build").into());
        }
        let mut keep = flags(&self.ctx);
        keep.retain(|key| !super::wrappers::WRAPPERS.contains(&key.as_str()));
        keep.extend(["CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR", "CARGO_NET_OFFLINE", "CARGO_BUILD_TARGET",
            "CARGO_INCREMENTAL", "SDKROOT", "MACOSX_DEPLOYMENT_TARGET"].map(String::from));
        let env = self.workspace_env(workspace)?;
        let mut trace = self.ctx.tracer.trace(&cargo(), args, self.ctx.evaluator.top(), &keep, &env, limit, self.ctx.tools);
        let seen = trace.seen.unwrap_or_else(std::time::Instant::now);
        if trace.refused {
            return Err(stopped_fault(cjin_runner::launch_refused().unwrap_or(StopKind::Refused), "the Cargo build").into());
        }
        if reached_build_limit(&trace, limit) {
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
        let unseen = !trace.unseen.is_empty();
        trace.unseen.retain(|entry| cjin_tracer::accepted_unseen(entry).is_none());
        self.protected.lock().unwrap_or_else(|e| e.into_inner()).extend(cjin_execution::take_protected(&mut trace.unseen));
        if !trace.unseen.is_empty() {
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(format!(
                "the tracer could not see {} while building {}.", trace.unseen.join(", "), workspace.display()
            ));
        }
        if trace.code != Some(0) {
            if let Some(fault) = classify(&format!("{}\n{}", trace.why, trace.output), seen) {
                return Err(fault);
            }
            if trace.code.is_none() && trace.signal.is_none() {
                return Err(cjin_runner::MetFault {
                    met: seen, fault: cjin_cases::ToolFault::internal(), cause: format!("cargo: cargo build: {}", trace.why),
                }.into());
            }
            let tail: Vec<_> = trace.output.lines().filter(|l| !l.starts_with("{\"reason\":\"compiler-artifact\"")).rev().take(10).collect();
            let prefix = cjin_runner::build_prefix(trace.code, trace.signal);
            let cause = trace.signal.map_or(trace.why, |n| format!("signal {}", cjin_runner::signal_name(n)));
            return Err(format!("{prefix}Cargo build failed {cause}: {}", tail.join("\n")).into());
        }
        Ok((trace, unseen))
    }
}

const BUILD_TOOLS: &[&str] = &["ld", "ld64", "xcrun", "ar", "ranlib", "libtool", "strip", "dsymutil", "codesign"];

pub(super) fn build_env(runner: &Cargo) -> Result<Vec<(String, String)>, StepFault> {
    let mut env = toolchain_env(cfg!(windows), |key| std::env::var(key).ok()).to_vec();
    env.extend(super::no_wrappers::no_wrappers());
    env.push(("CARGO_INCREMENTAL".into(), "0".into()));
    if cfg!(target_os = "macos") {
        env.push(("JIN_SYSTEM_TOOLS".into(), BUILD_TOOLS.join(":")));
        let clang = Path::new(cjin_execution::homebrew::PREFIX).join("opt/llvm/bin/clang");
        if clang.is_file() {
            env.push(("CC".into(), clang.display().to_string()));
            env.push(("CXX".into(), clang.with_file_name("clang++").display().to_string()));
            let host = runner.host_triple()?.to_uppercase().replace('-', "_");
            env.push((format!("CARGO_TARGET_{host}_LINKER"), clang.display().to_string()));
        }
    }
    Ok(env)
}

#[cfg(test)]
#[path = "rebuild_tests.rs"]
mod tests;
