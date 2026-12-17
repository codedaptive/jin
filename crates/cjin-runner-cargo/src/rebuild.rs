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

/// Output of `Cargo::compile`: Cargo JSON lines, verified local compilations, and optional doctest lists.
type CompileOut = (String, Vec<Compilation>, Option<std::collections::BTreeMap<String, Vec<String>>>);

impl Cargo<'_> {
    /// Builds the packages `packages` (package ids) alone, never the workspace (ruling 42), keeping Cargo's package
    /// selection, feature unification, profile and output location identical on retry. Listing alone builds no
    /// example, but builds the library and the programs on their own: what tells a test module of any name from the
    /// code it tests (ruling 77, the k13 review), when no `tests/` target has them built.
    pub(super) fn compile(&self, workspace: &Path, meta: &Value, packages: &[String],
        doctest_pkgs: Option<&[(String, String)]>) -> Result<CompileOut, String> {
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
            let mut env = compiler_env();
            env.extend(self.target_env());
            let output = super::run_command::run_command_in(&cargo(), &args, self.ctx.evaluator.top(), &env)?;
            let out = if self.listing_only { output } else { super::library::archives(&output, None)? };
            let docs = doctest_pkgs.and_then(|p| super::list_doctests::list_doctests(workspace, p, meta, self.ctx.evaluator.top()));
            return Ok((out, Vec::new(), docs));
        }
        let mut cleaned = BTreeSet::new();
        loop {
            let started = SystemTime::now();
            let mut trace = self.trace_build(&args)?;
            let (verified, docs) = std::thread::scope(|scope| {
                let docs_task = doctest_pkgs.map(|p| {
                    scope.spawn(|| super::list_doctests::list_doctests(workspace, p, meta, self.ctx.evaluator.top()))
                });
                let verified = (|| -> Result<(Vec<Compilation>, BTreeSet<String>), String> {
                    trace.output = super::library::archives(&trace.output, Some(&trace))?;
                    self.ctx.evaluator.forget();
                    let units = Compilation::from_output(meta, &trace.output)?;
                    let missing = self.verify(&units, &trace, started, meta)?;
                    Ok((units, missing))
                })();
                (verified, docs_task.and_then(|h| h.join().ok().flatten()))
            });
            let (units, missing) = verified?;
            if missing.is_empty() {
                return Ok((trace.output, units, docs));
            }
            let mut clean = std::process::Command::new(cargo());
            clean.envs(self.target_env());
            clean.current_dir(self.ctx.evaluator.top()).args(["clean", "--profile", "test", "--manifest-path", &manifest]);
            for package in missing {
                if !cleaned.insert(package.clone()) {
                    return Err(format!("no matching traced build reads after rebuilding {package}"));
                }
                clean.args(["-p", &package]);
            }
            cjin_runner::run_bounded(&mut clean)?.output("cargo clean")?;
        }
    }

    fn trace_build(&self, args: &[String]) -> Result<Traced, String> {
        let mut keep = flags(&self.ctx);
        keep.retain(|key| !WRAPPERS.contains(&key.as_str()));
        keep.extend(["CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR", "CARGO_NET_OFFLINE", "CARGO_BUILD_TARGET",
            "CARGO_INCREMENTAL", "SDKROOT", "MACOSX_DEPLOYMENT_TARGET"].map(String::from));
        let mut env = build_env();
        env.extend(self.target_env());
        let (limit, bounded) = cjin_runner::build_limit();
        let trace = self.ctx.tracer.trace(&cargo(), args, self.ctx.evaluator.top(), &keep, &env, limit, self.ctx.tools);
        if bounded && trace.over_limit {
            return Err("4:the Cargo build was stopped at the bound --within gave this invocation, with every process it \
                started; nothing it built was used. Give a larger --within, or none.".into());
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

/// Compiler and linker environment shared between untraced (`init`) and traced (`prove`) builds so they never
/// invalidate each other's Cargo target cache.
fn compiler_env() -> Vec<(String, String)> {
    let mut env = toolchain_env();
    // A compiler wrapper (sccache, a cache server) compiles outside the traced process tree, or not at all on a hit:
    // the build would have no compiler trace. The traced build runs rustc itself.
    env.extend(WRAPPERS.iter().map(|key| (key.to_string(), String::new())));
    if cfg!(target_os = "macos") {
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

/// Cargo's doctest listing must use the same compiler and linker as the traced build. Incremental compilation is left
/// enabled (unless the caller sets `CARGO_INCREMENTAL=0`) because `verify` validates every prior session's inputs.
pub(super) fn build_env() -> Vec<(String, String)> {
    let mut env = compiler_env();
    if cfg!(target_os = "macos") {
        // The system dispatcher and signer must run in place. Still check every unseen launch.
        env.push(("JIN_SYSTEM_TOOLS".into(), BUILD_TOOLS.join(":")));
    }
    env
}

/// Err `3:` naming the fix when the Cargo build folder `target` holds the checkout at `top` (ruling 67): every read of
/// the checkout would then be a read of the build's own output folder, which Cargo attributes to no target, and no
/// build could be proven.
pub(super) fn holds_checkout(target: &Path, top: &Path) -> Result<(), String> {
    let plain = |path: &Path| path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let (target, top) = (plain(target), plain(top));
    if top.starts_with(&target) {
        let sibling = target.parent().map(|p| p.join(format!("cargo-{}", top.file_name().map(|n| n.to_string_lossy()).unwrap_or_default())));
        return Err(format!(
            "3:the Cargo build folder {} holds this checkout ({}), so Jin cannot tell what the build reads from what it \
             writes. Fix: point CARGO_TARGET_DIR (or build.target-dir) at a folder outside the checkout's folders{}.",
            target.display(), top.display(),
            sibling.map(|s| format!(", such as {}", s.display())).unwrap_or_default()
        ));
    }
    Ok(())
}

#[cfg(test)]
mod holds_checkout_tests {
    use super::holds_checkout;
    use std::path::Path;

    /// Ruling 67: a build folder that holds the checkout is refused with the fix; one beside it is not.
    #[test]
    fn a_build_folder_holding_the_checkout_is_refused_with_its_fix() {
        let refused = holds_checkout(Path::new("/trial/target-trial"), Path::new("/trial/target-trial/ting")).unwrap_err();
        assert!(refused.starts_with("3:the Cargo build folder /trial/target-trial holds this checkout"), "{refused}");
        assert!(refused.contains("such as /trial/cargo-ting"), "{refused}");
        assert!(holds_checkout(Path::new("/trial/cargo-ting"), Path::new("/trial/target-trial/ting")).is_ok());
    }
}
