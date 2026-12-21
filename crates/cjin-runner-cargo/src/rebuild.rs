use super::{toolchain_env, Cargo};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;
use std::time::Instant;

/// The compiler variables the build and rustdoc pass through: `cjin_rows::COMPILER_ENV` and the declared Cargo
/// profile overrides. They steer the build; they are never rows.
pub(super) fn flags(ctx: &cjin_execution::Execution<'_>) -> Vec<String> {
    let mut keys = cjin_rows::COMPILER_ENV.map(String::from).to_vec();
    keys.extend(ctx.config.caller_env.iter().filter(|key| key.starts_with("CARGO_PROFILE_")).cloned());
    keys
}

impl Cargo<'_> {
    pub(super) fn compile(&self, workspace: &Path, meta: &Value, ids: &[String], packages: &[String], reason: &str, end: Option<Instant>)
        -> Result<(String, BTreeSet<String>, super::units_untracked::UnitsUntracked), String> {
        let manifest = workspace.join("Cargo.toml").display().to_string();
        let mut args = ["build", "--profile", "test", "--tests", "--bins", "--examples", "--keep-going",
            "--message-format=json", "--manifest-path", &manifest].map(String::from).to_vec();
        if self.listing_only {
            args.retain(|arg| arg != "--examples");
        }
        for package in ids {
            args.extend(["-p".to_string(), package.clone()]);
        }
        if super::library::has_library(meta, ids) {
            args.push("--lib".into());
        }
        if self.locked(workspace) {
            args.push("--locked".into());
        }
        let mut env = if self.reads.is_some() { build_env(end) } else { Vec::new() };
        env.extend(self.target_env(workspace));
        self.build_traced(workspace, meta, &args, packages, &self.build_keep(), &env, reason, end)
    }

    pub(super) fn build_keep(&self) -> Vec<String> {
        let mut keep = flags(&self.ctx);
        keep.retain(|key| !super::wrappers::WRAPPERS.contains(&key.as_str()));
        keep.extend(["CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR", "CARGO_NET_OFFLINE", "CARGO_BUILD_TARGET",
            "CARGO_INCREMENTAL", "SDKROOT", "MACOSX_DEPLOYMENT_TARGET"].map(String::from));
        keep
    }
}

pub(super) fn build_env(end: Option<Instant>) -> Vec<(String, String)> {
    let mut env = toolchain_env();
    env.extend(super::no_wrappers::no_wrappers());
    env.push(("CARGO_INCREMENTAL".into(), "0".into()));
    if cfg!(target_os = "macos") {
        env.push(("JIN_SYSTEM_TOOLS".into(), "*".into()));
        let clang = Path::new(cjin_execution::homebrew::PREFIX).join("opt/llvm/bin/clang");
        if clang.is_file() {
            env.push(("CC".into(), clang.display().to_string()));
            env.push(("CXX".into(), clang.with_file_name("clang++").display().to_string()));
            let host = super::cargo_graph::host_triple(end).to_uppercase().replace('-', "_");
            env.push((format!("CARGO_TARGET_{host}_LINKER"), clang.display().to_string()));
        }
    }
    env
}

#[cfg(test)]
#[path = "rebuild_tests.rs"]
mod tests;
