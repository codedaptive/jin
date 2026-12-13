//! Building one package's test binaries.

use super::cargo_graph::cargo_graph;
use crate::context::{CargoBuild, Context};
use crate::run::run_command;
use std::path::PathBuf;

/// `cargo test --no-run` for the package at `root`, once per invocation: each test binary by `<kind>/<target>`,
/// and the package's local compilation graph. A failed build is an error.
pub fn build_cargo(ctx: &Context, root: &str) -> Result<CargoBuild, String> {
    if let Some(build) = ctx.builds.lock().unwrap_or_else(|e| e.into_inner()).get(root) {
        return Ok(build.clone());
    }
    let manifest = ctx.repo.top.join(root).join("Cargo.toml");
    let manifest = manifest.to_string_lossy();
    let out = run_command(&cargo(), &["test", "--no-run", "--message-format=json", "--manifest-path", &manifest], &ctx.repo.top)?;
    let located = run_command(&cargo(), &["locate-project", "--workspace", "--message-format", "plain", "--manifest-path", &manifest], &ctx.repo.top)?;
    let workspace = PathBuf::from(located.trim()).parent().map(PathBuf::from).unwrap_or_else(|| ctx.repo.top.clone());
    let (graph, has_lib) = cargo_graph(ctx, root)?;
    let mut build = CargoBuild { workspace, has_lib, graph, ..CargoBuild::default() };
    let wanted = ctx.repo.top.join(root).join("Cargo.toml");
    for line in out.lines() {
        let Ok(m) = serde_json::from_str::<serde_json::Value>(line) else { continue };
        let ours = m["manifest_path"].as_str().map(PathBuf::from) == Some(wanted.clone());
        let is_test = m["reason"] == "compiler-artifact" && m["profile"]["test"] == true && ours;
        let (Some(exe), Some(name)) = (m["executable"].as_str(), m["target"]["name"].as_str()) else { continue };
        let kinds = m["target"]["kind"].as_array().cloned().unwrap_or_default();
        let kind = if kinds.iter().any(|k| k == "test") { "test" } else if kinds.iter().any(|k| k == "lib" || k == "bin" || k == "proc-macro") { "unit" } else { continue };
        if is_test {
            build.binaries.insert(format!("{kind}/{name}"), PathBuf::from(exe));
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
