//! Run the test-profile build once, then clean only packages with unverifiable cached outputs.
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
    /// Builds the packages `packages` (package ids) alone, never the workspace (ruling 42), keeping Cargo's package
    /// selection, feature unification, profile and output location identical on retry.
    pub(super) fn compile(&self, workspace: &Path, meta: &Value, packages: &[String]) -> Result<String, String> {
        let manifest = workspace.join("Cargo.toml").display().to_string();
        let mut args = ["build", "--profile", "test", "--tests", "--bins", "--examples", "--keep-going",
            "--message-format=json", "--manifest-path", &manifest].map(String::from).to_vec();
        for package in packages {
            args.extend(["-p".to_string(), package.clone()]);
        }
        if super::library::has_library(meta, packages) {
            args.push("--lib".into());
        }
        if self.reads.is_none() {
            let args: Vec<_> = args.iter().map(String::as_str).collect();
            let output = super::run_command::run_command(&cargo(), &args, self.ctx.evaluator.top())?;
            return super::library::archives(&output, None);
        }
        let target = meta["target_directory"].as_str().ok_or("missing Cargo target directory")?;
        self.outputs.lock().unwrap_or_else(|e| e.into_inner()).reserve(Path::new(target), self.ctx.evaluator.top())?;
        let mut cleaned = BTreeSet::new();
        loop {
            let started = SystemTime::now();
            let mut trace = self.trace_build(&args)?;
            trace.output = super::library::archives(&trace.output, Some(&trace))?;
            self.ctx.evaluator.forget();
            let units = Compilation::from_output(meta, &trace.output)?;
            let missing = self.verify(&units, &trace, started, meta)?;
            if missing.is_empty() {
                return Ok(trace.output);
            }
            let mut clean = std::process::Command::new(cargo());
            clean.current_dir(self.ctx.evaluator.top()).args(["clean", "--profile", "test", "--manifest-path", &manifest]);
            for package in missing {
                if !cleaned.insert(package.clone()) {
                    return Err(format!("no matching traced build reads after rebuilding {package}"));
                }
                clean.args(["-p", &package]);
            }
            let out = clean.output().map_err(|e| e.to_string())?;
            if !out.status.success() {
                return Err(format!("cargo clean: {}", String::from_utf8_lossy(&out.stderr)));
            }
        }
    }

    fn trace_build(&self, args: &[String]) -> Result<Traced, String> {
        let mut keep = flags(&self.ctx);
        keep.retain(|key| !WRAPPERS.contains(&key.as_str()));
        keep.extend(["CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR", "CARGO_NET_OFFLINE", "CARGO_BUILD_TARGET",
            "CARGO_INCREMENTAL", "SDKROOT", "MACOSX_DEPLOYMENT_TARGET"].map(String::from));
        let env = build_env();
        let (limit, bounded) = cjin_runner::build_limit();
        let trace = self.ctx.tracer.trace(&cargo(), args, self.ctx.evaluator.top(), &keep, &env, limit, self.ctx.tools);
        if bounded && trace.over_limit {
            return Err("4:the Cargo build was stopped at the bound --within gave this invocation (and one test's limit); \
                nothing it built was used. Give a larger --within, or none.".into());
        }
        let missed: Vec<_> = trace.unseen.iter().filter(|entry| protected_tool(entry).is_none()).collect();
        if !missed.is_empty() || !trace.leftovers.is_empty() {
            return Err(format!("incomplete Cargo build trace: {missed:?}, live children {:?} {}", trace.leftovers, trace.why));
        }
        if trace.code != Some(0) {
            let tail: Vec<_> = trace.output.lines().filter(|l| !l.starts_with("{\"reason\":\"compiler-artifact\"")).rev().take(10).collect();
            return Err(format!("Cargo build failed {}: {}", trace.why, tail.join("\n")));
        }
        Ok(trace)
    }
}

const BUILD_TOOLS: &[&str] = &["ld", "ld64", "xcrun", "ar", "ranlib", "libtool", "strip", "dsymutil", "codesign"];

/// System link and signing tools are only accepted during compilation.
pub(super) fn protected_tool(entry: &str) -> Option<&str> {
    if let Some(path) = cjin_tracer::accepted_unseen(entry) {
        return Some(path);
    }
    let tool = entry.strip_suffix(" (Protected)")?;
    let path = Path::new(tool);
    let system = ["/usr/bin", "/Applications/Xcode.app/Contents/Developer", "/Library/Developer/CommandLineTools"];
    (system.iter().any(|dir| path.starts_with(dir)) && BUILD_TOOLS.contains(&path.file_name()?.to_str()?)).then_some(tool)
}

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
