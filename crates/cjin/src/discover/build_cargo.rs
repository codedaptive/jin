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
    store_builds(ctx, &[root.to_string()], &out)?;
    ctx.builds.lock().unwrap_or_else(|e| e.into_inner()).get(root).cloned().ok_or_else(|| format!("{root}: cargo built no test target"))
}

/// Builds the test binaries of every package of `roots` not built yet in this invocation, in one cargo run per
/// workspace (much faster than one per package). A failed build is left for `build_cargo` to report per package.
pub fn prebuild_cargo(ctx: &Context, roots: &[String]) {
    let todo: Vec<String> = roots.iter().filter(|r| !ctx.builds.lock().unwrap_or_else(|e| e.into_inner()).contains_key(*r)).cloned().collect();
    let mut by_workspace: std::collections::BTreeMap<PathBuf, Vec<String>> = std::collections::BTreeMap::new();
    for root in todo {
        by_workspace.entry(super::workspace_meta::workspace_of(ctx, &root)).or_default().push(root);
    }
    for (workspace, roots) in by_workspace {
        let Ok(meta) = super::workspace_meta::workspace_meta(ctx, &roots[0]) else { continue };
        let mut args: Vec<String> = ["test", "--no-run", "--message-format=json", "--manifest-path"].map(String::from).to_vec();
        args.push(workspace.join("Cargo.toml").to_string_lossy().into_owned());
        let mut packages = Vec::new();
        for root in &roots {
            let manifest = ctx.repo.top.join(root).join("Cargo.toml");
            let name = meta["packages"].as_array().into_iter().flatten().find(|p| p["manifest_path"].as_str().map(std::path::Path::new) == Some(manifest.as_path())).and_then(|p| p["name"].as_str());
            if let Some(name) = name {
                args.push("-p".into());
                args.push(name.to_string());
                packages.push((name.to_string(), root.clone()));
            }
        }
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        let Ok(out) = run_command(&cargo(), &refs, &ctx.repo.top) else { continue };
        if store_builds(ctx, &roots, &out).is_err() {
            continue;
        }
        if let Some(doctests) = super::list_doctests::list_doctests(&workspace, &packages, &meta, &ctx.repo.top) {
            let mut builds = ctx.builds.lock().unwrap_or_else(|e| e.into_inner());
            for (root, names) in doctests {
                if let Some(build) = builds.get_mut(&root) {
                    build.doctests = Some(names);
                }
            }
        }
    }
}

/// Records, for each of `roots`, the test binaries cargo's JSON `out` reports for it and its compilation graph.
fn store_builds(ctx: &Context, roots: &[String], out: &str) -> Result<(), String> {
    for root in roots {
        let build = build_of(ctx, root, out)?;
        ctx.builds.lock().unwrap_or_else(|e| e.into_inner()).insert(root.to_string(), build);
    }
    Ok(())
}

fn build_of(ctx: &Context, root: &str, out: &str) -> Result<CargoBuild, String> {
    let workspace = super::workspace_meta::workspace_of(ctx, root);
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
