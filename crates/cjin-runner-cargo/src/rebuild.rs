use super::{cargo, toolchain_env, Cargo};
use cjin_tracer::Traced;
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;

/// The compiler variables the build and rustdoc pass through: `cjin_rows::COMPILER_ENV` and the declared Cargo
/// profile overrides. They steer the build; they are never rows.
pub(super) fn flags(ctx: &cjin_execution::Execution<'_>) -> Vec<String> {
    let mut keys = cjin_rows::COMPILER_ENV.map(String::from).to_vec();
    keys.extend(ctx.config.caller_env.iter().filter(|key| key.starts_with("CARGO_PROFILE_")).cloned());
    keys
}

impl Cargo<'_> {
    pub(super) fn compile(&self, workspace: &Path, manifest: &str, meta: &Value, packages: &[String], reason: &str)
        -> Result<(String, BTreeSet<String>, super::units_untracked::UnitsUntracked), String> {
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
        self.compile_args(workspace, manifest, meta, args, reason)
    }

    pub(super) fn workspace_env(&self, workspace: &Path) -> Result<Vec<(String, String)>, String> {
        let mut env = build_env(self)?;
        env.extend(self.target_env(workspace));
        Ok(env)
    }

    pub(super) fn trace_build(&self, workspace: &Path, args: &[String], reason: &str,
        classify: impl FnOnce(&str) -> Option<String>) -> Result<(Traced, bool), String> {
        let (limit, bounded) = cjin_runner::build_limit();
        if bounded && limit.is_zero() {
            return Err(cjin_runner::stopped_text("the Cargo build", limit, bounded, reason));
        }
        if cjin_runner::stop_requested() {
            return Err(cjin_runner::refused_by_stop("the Cargo build"));
        }
        let mut keep = flags(&self.ctx);
        keep.retain(|key| !super::wrappers::WRAPPERS.contains(&key.as_str()));
        keep.extend(["CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR", "CARGO_NET_OFFLINE", "CARGO_BUILD_TARGET",
            "CARGO_INCREMENTAL", "SDKROOT", "MACOSX_DEPLOYMENT_TARGET"].map(String::from));
        let env = self.workspace_env(workspace)?;
        let mut trace = self.ctx.tracer.trace(&cargo(), args, self.ctx.evaluator.top(), &keep, &env, limit, self.ctx.tools);
        if trace.refused {
            return Err(cjin_runner::refused_by_stop("the Cargo build"));
        }
        if trace.told || cjin_runner::stop_requested() {
            return Err(cjin_runner::told_to_stop("the Cargo build"));
        }
        if trace.over_limit {
            return Err(cjin_runner::stopped_text("the Cargo build", limit, bounded, reason));
        }
        if let Some(start) = trace.fault.as_ref().filter(|start| cjin_runner::deadline().is_some_and(|end| start.met >= end)) {
            self.bound_faults.record(&super::fault_key::fault_key(workspace),
                cjin_runner::MetFault::new("cargo", "cargo build", &start.cause, &start.reason, start.met));
            return Err(cjin_runner::cut_text("the Cargo build"));
        }
        if trace.seen.is_some_and(|seen| cjin_runner::past_bound(seen, cjin_runner::deadline())) {
            return Err(cjin_runner::cut_text("the Cargo build"));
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
            if let Some(fault) = classify(&format!("{}\n{}", trace.why, trace.output)) {
                return Err(fault);
            }
            let tail: Vec<_> = trace.output.lines().filter(|l| !l.starts_with("{\"reason\":\"compiler-artifact\"")).rev().take(10).collect();
            let prefix = cjin_runner::build_prefix(trace.code, trace.signal);
            let cause = trace.signal.map_or(trace.why, |n| format!("signal {}", cjin_runner::signal_name(n)));
            return Err(format!("{prefix}Cargo build failed {cause}: {}", tail.join("\n")));
        }
        Ok((trace, unseen))
    }
}

const BUILD_TOOLS: &[&str] = &["ld", "ld64", "xcrun", "ar", "ranlib", "libtool", "strip", "dsymutil", "codesign"];

pub(super) fn build_env(runner: &Cargo) -> Result<Vec<(String, String)>, String> {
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
