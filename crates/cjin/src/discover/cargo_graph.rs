//! A package's local compilation graph.

use super::build_cargo::cargo;
use crate::context::Context;
use crate::rows::{Row, WT};
use crate::run::run_command;
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;

/// The rows of every local (path or workspace) package the package at `root` links or builds with, its own library
/// included: each one's sources as git sees them (tracked, or new and not ignored) (its `tests/`, `benches/` and `examples/` left out, and nested packages) and
/// manifest. The root's dev-dependencies count; for other packages, normal and build dependencies (procedural macros
/// and build scripts among them). Also whether the root has a library.
pub fn cargo_graph(ctx: &Context, root: &str) -> Result<(Vec<Row>, bool), String> {
    let manifest = ctx.repo.top.join(root).join("Cargo.toml");
    let host = host_triple();
    let text = run_command(&cargo(), &["metadata", "--format-version", "1", "--filter-platform", &host, "--manifest-path", &manifest.to_string_lossy()], &ctx.repo.top)?;
    let meta: Value = serde_json::from_str(&text).map_err(|e| format!("4:cargo metadata: {e}"))?;
    let packages = meta["packages"].as_array().cloned().unwrap_or_default();
    let local: Vec<&Value> = packages.iter().filter(|p| p["source"].is_null()).collect();
    let dir_of = |p: &Value| Path::new(p["manifest_path"].as_str().unwrap_or("")).parent().map(Path::to_path_buf);
    let root_pkg = local.iter().find(|p| dir_of(p).as_deref() == Some(ctx.repo.top.join(root).as_path())).ok_or_else(|| format!("{root} is not a cargo package"))?;
    let has_lib = root_pkg["targets"].as_array().into_iter().flatten().any(|t| t["kind"].as_array().is_some_and(|k| k.iter().any(|k| k == "lib" || k == "proc-macro")));
    let nodes = meta["resolve"]["nodes"].as_array().cloned().unwrap_or_default();
    let mut reached: BTreeSet<String> = BTreeSet::new();
    let mut pending = vec![(root_pkg["id"].as_str().unwrap_or("").to_string(), true)];
    while let Some((id, is_root)) = pending.pop() {
        if !reached.insert(id.clone()) {
            continue;
        }
        let Some(node) = nodes.iter().find(|n| n["id"] == id.as_str()) else { continue };
        for dep in node["deps"].as_array().into_iter().flatten() {
            let kinds = dep["dep_kinds"].as_array().cloned().unwrap_or_default();
            let used = is_root || kinds.iter().any(|k| k["kind"].is_null() || k["kind"] == "build");
            if used {
                pending.push((dep["pkg"].as_str().unwrap_or("").to_string(), false));
            }
        }
    }
    let local_dirs: Vec<String> = local.iter().filter_map(|p| dir_of(p)).filter_map(|d| rel(ctx, &d)).collect();
    let mut rows = Vec::new();
    for pkg in local.iter().filter(|p| reached.contains(p["id"].as_str().unwrap_or(""))) {
        let is_root = p_eq(pkg, root_pkg);
        if is_root && !has_lib {
            continue;
        }
        let Some(dir) = dir_of(pkg).and_then(|d| rel(ctx, &d)) else { continue };
        rows.extend(package_rows(ctx, &dir, &local_dirs));
    }
    Ok((rows, has_lib))
}

fn p_eq(a: &Value, b: &Value) -> bool {
    a["id"] == b["id"]
}

fn rel(ctx: &Context, dir: &Path) -> Option<String> {
    dir.strip_prefix(&ctx.repo.top).ok().map(|r| r.to_string_lossy().replace('\\', "/"))
}

/// The files (tracked, or new and not ignored) of the package in `dir` that build it: everything but its `tests/`, `benches/` and `examples/`
/// and the packages nested in it.
fn package_rows(ctx: &Context, dir: &str, local_dirs: &[String]) -> Vec<Row> {
    let prefix = if dir.is_empty() { String::new() } else { format!("{dir}/") };
    let nested: Vec<String> = local_dirs.iter().filter(|d| d.as_str() != dir && d.starts_with(&prefix)).map(|d| format!("{d}/")).collect();
    let skipped = ["tests/", "benches/", "examples/"].map(|s| format!("{prefix}{s}"));
    ctx.visible
        .iter()
        .filter(|f| f.starts_with(&prefix))
        .filter(|f| !skipped.iter().any(|s| f.starts_with(s.as_str())) && !nested.iter().any(|n| f.starts_with(n.as_str())))
        .map(|f| ctx.evaluator.now(WT, f))
        .collect()
}

/// The host's target triple (`rustc -vV`), so the graph holds only this platform's dependencies.
fn host_triple() -> String {
    let out = std::process::Command::new("rustc").arg("-vV").output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    out.lines().find_map(|l| l.strip_prefix("host: ")).unwrap_or(env!("CJIN_HOST")).to_string()
}
