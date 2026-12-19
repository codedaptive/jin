use super::{cargo, compilation::Compilation, toolchain_env, Cargo};
use cjin_tracer::Traced;
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;
use std::time::SystemTime;

/// The compiler variables the build and rustdoc pass through: `cjin_rows::COMPILER_ENV` and the declared Cargo
/// profile overrides. They steer the build; they are never rows.
pub(super) fn flags(ctx: &cjin_execution::Execution<'_>) -> Vec<String> {
    let mut keys = cjin_rows::COMPILER_ENV.map(String::from).to_vec();
    keys.extend(ctx.config.caller_env.iter().filter(|key| key.starts_with("CARGO_PROFILE_")).cloned());
    keys
}

impl Cargo<'_> {
    pub(super) fn compile(&self, workspace: &Path, meta: &Value, packages: &[String], roots: &[String])
        -> Result<(String, BTreeSet<String>), String> {
        let manifest = workspace.join("Cargo.toml").display().to_string();
        let mut args = ["build", "--profile", "test", "--tests", "--bins", "--examples", "--keep-going",
            "--message-format=json", "--manifest-path", &manifest].map(String::from).to_vec();
        if self.listing_only {
            args.retain(|arg| arg != "--examples");
        }
        for package in packages {
            args.extend(["-p".to_string(), package.clone()]);
        }
        if super::library::has_library(meta, packages) {
            args.push("--lib".into());
        }
        if self.reads.is_none() {
            let args: Vec<_> = args.iter().map(String::as_str).collect();
            let output = super::run_command::run_command_in(&cargo(), &args, self.ctx.evaluator.top(), &self.target_env(workspace))?;
            return Ok((super::library::archives(&output, None)?, BTreeSet::new()));
        }
        let mut cleaned = BTreeSet::new();
        loop {
            let started = SystemTime::now();
            let (mut trace, unseen) = self.trace_build(workspace, &args, roots)?;
            trace.output = super::library::archives(&trace.output, Some(&trace))?;
            self.ctx.evaluator.forget();
            let units = Compilation::from_output(meta, &trace.output)?;
            let (missing, unobserved) = self.verify(&units, &trace, unseen, started, meta)?;
            if missing.is_empty() {
                return Ok((trace.output, unobserved));
            }
            let missing: Vec<_> = missing.into_iter().collect();
            for package in &missing {
                if !cleaned.insert(package.clone()) {
                    return Err(format!("no matching traced build reads after rebuilding {package}"));
                }
            }
            self.clean_packages(workspace, &manifest, &missing)?;
        }
    }

    fn trace_build(&self, workspace: &Path, args: &[String], roots: &[String]) -> Result<(Traced, bool), String> {
        let mut keep = flags(&self.ctx);
        keep.retain(|key| !WRAPPERS.contains(&key.as_str()));
        keep.extend(["CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR", "CARGO_NET_OFFLINE", "CARGO_BUILD_TARGET",
            "CARGO_INCREMENTAL", "SDKROOT", "MACOSX_DEPLOYMENT_TARGET"].map(String::from));
        let mut env = build_env();
        env.extend(self.target_env(workspace));
        let (limit, bounded) = cjin_runner::build_limit();
        let mut trace = self.ctx.tracer.trace(&cargo(), args, self.ctx.evaluator.top(), &keep, &env, limit, self.ctx.tools);
        if trace.over_limit && trace.code.is_none() && cjin_runner::stop_requested() {
            return Err(cjin_runner::told_to_stop("the Cargo build"));
        }
        if bounded && trace.over_limit {
            return Err("4:the Cargo build was stopped at the bound --within gave this invocation, with every process it \
                started; nothing it built was used. Give a larger --within, or none.".into());
        }
        if trace.over_limit {
            let reason = if self.listing_only { "listing-timeout" } else { "build-timeout" };
            return Err(format!("4:the Cargo build passed its deadline and was stopped with every process it started; \
                nothing it built was used ({reason}). Slower path: a longer [limits] build."));
        }
        let unseen = !trace.unseen.is_empty();
        trace.unseen.retain(|entry| cjin_tracer::accepted_unseen(entry).is_none());
        self.protected.lock().unwrap_or_else(|e| e.into_inner()).extend(cjin_execution::take_protected(&mut trace.unseen));
        for entry in &trace.unseen {
            if !entry.ends_with(" (TraceForbidden)") {
                self.faults.record(entry, roots);
            }
        }
        if !trace.leftovers.is_empty() {
            return Err(format!("incomplete Cargo build trace: live children {:?}", trace.leftovers));
        }
        if trace.code != Some(0) {
            let tail: Vec<_> = trace.output.lines().filter(|l| !l.starts_with("{\"reason\":\"compiler-artifact\"")).rev().take(10).collect();
            return Err(format!("Cargo build failed {}: {}", trace.why, tail.join("\n")));
        }
        Ok((trace, unseen))
    }
}

const BUILD_TOOLS: &[&str] = &["ld", "ld64", "xcrun", "ar", "ranlib", "libtool", "strip", "dsymutil", "codesign"];

/// The variables that put a wrapper around rustc; the traced build clears each.
const WRAPPERS: [&str; 3] = ["RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "CARGO_BUILD_RUSTC_WRAPPER"];

/// Cargo's doctest listing must use the same compiler and linker as the traced build.
pub(super) fn build_env() -> Vec<(String, String)> {
    let mut env = toolchain_env();
    // A compiler wrapper (sccache, a cache server) compiles outside the traced process tree, or not at all on a hit:
    // the build would have no compiler trace. The traced build runs rustc itself.
    env.extend(WRAPPERS.iter().map(|key| (key.to_string(), String::new())));
    // A prior incremental session has no Cargo artifact or recorded inputs.
    env.push(("CARGO_INCREMENTAL".into(), "0".into()));
    if cfg!(target_os = "macos") {
        // The system dispatcher and signer must run in place. Still check every unseen launch.
        env.push(("JIN_SYSTEM_TOOLS".into(), BUILD_TOOLS.join(":")));
        let clang = Path::new(cjin_execution::homebrew::PREFIX).join("opt/llvm/bin/clang");
        if clang.is_file() {
            env.push(("CC".into(), clang.display().to_string()));
            env.push(("CXX".into(), clang.with_file_name("clang++").display().to_string()));
            let host = super::cargo_graph::host_triple().to_uppercase().replace('-', "_");
            env.push((format!("CARGO_TARGET_{host}_LINKER"), clang.display().to_string()));
        }
    }
    env
}
