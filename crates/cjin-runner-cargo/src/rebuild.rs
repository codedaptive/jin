use super::{toolchain_env, Cargo};
use cjin_runner::StepFault;
use serde_json::Value;
use std::path::Path;

pub(super) fn flags(ctx: &cjin_execution::Execution<'_>) -> Vec<String> {
    let mut keys = cjin_rows::COMPILER_ENV.map(String::from).to_vec();
    keys.extend(ctx.config.caller_env.iter().filter(|key| key.starts_with("CARGO_PROFILE_")).cloned());
    keys
}

impl Cargo<'_> {
    pub(super) fn compile(&self, workspace: &Path, manifest: &str, meta: &Value, packages: &[String], reason: &str,
        listing_roots: (&[String], bool))
        -> Result<(String, super::units_untracked::UnitsUntracked, Option<std::sync::Arc<cjin_rows::RunEvidence>>, cjin_runner::BuildRecords), StepFault> {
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
        self.compile_args(workspace, manifest, meta, args, reason, (listing_roots, None))
    }

    pub(super) fn workspace_env(&self, workspace: &Path) -> Result<Vec<(String, String)>, StepFault> {
        let mut env = build_env(self)?;
        env.extend(self.target_env(workspace));
        Ok(env)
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
