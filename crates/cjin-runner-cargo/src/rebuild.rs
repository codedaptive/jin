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
    pub(super) fn compile(&self, workspace: &Path, meta: &Value, packages: &[String], reason: &str)
        -> Result<(String, BTreeSet<String>, super::units_untracked::UnitsUntracked), String> {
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
            let output = super::run_cargo::run_cargo(&args, self.ctx.evaluator.top(), &self.target_env(workspace), reason)?;
            return Ok((super::library::archives(&output, None)?, BTreeSet::new(), Default::default()));
        }
        let mut cleaned = BTreeSet::new();
        loop {
            let started = SystemTime::now();
            let (mut trace, unseen) = self.trace_build(workspace, &args, packages, reason)?;
            trace.output = super::library::archives(&trace.output, Some(&trace))?;
            self.ctx.evaluator.forget();
            let units = Compilation::from_output(meta, &trace.output)?;
            let (missing, unobserved, untracked) = self.verify(&units, &trace, unseen, started, meta)?;
            if missing.is_empty() {
                return Ok((trace.output, unobserved, untracked));
            }
            let missing: Vec<_> = missing.into_iter().collect();
            for package in &missing {
                if !cleaned.insert(package.clone()) {
                    return Err(format!("no matching traced build reads after rebuilding {package}"));
                }
            }
            self.clean_packages(workspace, &manifest, &missing, reason)?;
        }
    }

    fn trace_build(&self, workspace: &Path, args: &[String], packages: &[String], reason: &str)
        -> Result<(Traced, bool), String> {
        let mut keep = flags(&self.ctx);
        keep.retain(|key| !super::wrappers::WRAPPERS.contains(&key.as_str()));
        keep.extend(["CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR", "CARGO_NET_OFFLINE", "CARGO_BUILD_TARGET",
            "CARGO_INCREMENTAL", "SDKROOT", "MACOSX_DEPLOYMENT_TARGET"].map(String::from));
        let mut env = build_env();
        env.extend(self.target_env(workspace));
        let (limit, bounded) = cjin_runner::build_limit();
        let mut trace = self.ctx.tracer.trace(&cargo(), args, self.ctx.evaluator.top(), &keep, &env, limit, self.ctx.tools);
        if trace.told || cjin_runner::stop_requested() {
            return Err(cjin_runner::told_to_stop("the Cargo build"));
        }
        if trace.over_limit {
            return Err(cjin_runner::stopped_text("the Cargo build", limit, bounded, reason));
        }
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

const BUILD_TOOLS: &[&str] = &["ld", "ld64", "xcrun", "ar", "ranlib", "libtool", "strip", "dsymutil", "codesign"];

pub(super) fn build_env() -> Vec<(String, String)> {
    let mut env = toolchain_env(|key| std::env::var(key).ok()).to_vec();
    env.extend(super::no_wrappers::no_wrappers());
    env.push(("CARGO_INCREMENTAL".into(), "0".into()));
    if cfg!(target_os = "macos") {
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

#[cfg(test)]
#[path = "rebuild_tests.rs"]
mod tests;
