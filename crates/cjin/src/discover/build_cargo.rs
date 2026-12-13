//! Building one test-only package's test binaries.

use crate::context::{CargoBuild, Context};
use crate::run::run_command;
use std::path::PathBuf;

/// `cargo test --no-run` for the package at `root`, once per invocation: each test target's binary. A failed
/// build is an error.
pub fn build_cargo(ctx: &Context, root: &str) -> Result<CargoBuild, String> {
    if let Some(build) = ctx.builds.lock().unwrap_or_else(|e| e.into_inner()).get(root) {
        return Ok(build.clone());
    }
    let manifest = ctx.repo.top.join(root).join("Cargo.toml");
    let manifest = manifest.to_string_lossy();
    let out = run_command(&cargo(), &["test", "--no-run", "--message-format=json", "--manifest-path", &manifest], &ctx.repo.top)?;
    let located = run_command(&cargo(), &["locate-project", "--workspace", "--message-format", "plain", "--manifest-path", &manifest], &ctx.repo.top)?;
    let workspace = PathBuf::from(located.trim()).parent().map(PathBuf::from).unwrap_or_else(|| ctx.repo.top.clone());
    let mut build = CargoBuild { workspace, ..CargoBuild::default() };
    for line in out.lines() {
        let Ok(message) = serde_json::from_str::<serde_json::Value>(line) else { continue };
        let is_test = message["reason"] == "compiler-artifact" && message["profile"]["test"] == true;
        if let (true, Some(exe), Some(name)) = (is_test, message["executable"].as_str(), message["target"]["name"].as_str()) {
            build.binaries.insert(name.to_string(), PathBuf::from(exe));
        }
    }
    ctx.builds.lock().unwrap_or_else(|e| e.into_inner()).insert(root.to_string(), build.clone());
    Ok(build)
}

/// The cargo to run: `CARGO` when set, else `~/.cargo/bin/cargo` when it exists, else `cargo` on PATH.
pub fn cargo() -> String {
    if let Some(cargo) = std::env::var_os("CARGO") {
        return cargo.to_string_lossy().into_owned();
    }
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default().join(".cargo/bin/cargo");
    if home.is_file() { home.to_string_lossy().into_owned() } else { "cargo".to_string() }
}
