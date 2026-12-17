//! A package's local compilation graph.

use super::Cargo;
use cjin_rows::{Row, OUT, WT};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;

/// The harness supplies its own dep-info separately. A program also needs its producing package.
pub(super) enum Compilation {
    Harness,
    Product { dev: bool },
}

/// The rows of every local (path or workspace) package the package at `root` links or builds with, its own library
/// included: what the compiler read for it in this invocation's build and its manifest (ruling 79: a README or an
/// unrelated file never makes a result stale), or, for a package this invocation did not build or whose build script
/// cargo reruns for any of its files, each of its sources as git sees them (tracked, or new and not ignored) (its
/// `tests/`, `benches/` and `examples/` left out, and nested packages) and manifest. A package outside the worktree has rows only when
/// `jin.toml` declares its folder under `outside`: other repositories' source never makes a result stale. Tests and examples include the root’s dev-dependencies; for other packages, normal and build dependencies (procedural macros
/// and build scripts among them). Also whether the root has a library.
///
/// With `links` (the packages, by cargo's id, whose library a unit's compiler read: what it really links, from its
/// traced build reads; `Cargo::linked`), only those packages, and the root's build script, which runs for each of its
/// targets: no other dependency of the package and not the root's own library unless the unit links it (the k13
/// review). Without (an untraced build), every package the package reaches.
pub(super) fn cargo_graph(runner: &Cargo, root: &str, unit: Compilation, links: Option<&BTreeSet<String>>)
    -> Result<(Vec<Row>, bool), String> {
    let dev = !matches!(unit, Compilation::Product { dev: false });
    let meta = runner.workspace_meta(root)?;
    let packages = meta["packages"].as_array().cloned().unwrap_or_default();
    let local: Vec<&Value> = packages.iter().filter(|p| p["source"].is_null()).collect();
    let dir_of = |p: &Value| Path::new(p["manifest_path"].as_str().unwrap_or("")).parent().map(Path::to_path_buf);
    let root_pkg = local
        .iter()
        .find(|p| dir_of(p).as_deref() == Some(runner.ctx.evaluator.top().join(root).as_path()))
        .ok_or_else(|| format!("{root} is not a cargo package"))?;
    let has_lib = root_pkg["targets"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|t| t["kind"].as_array().is_some_and(|k| k.iter().any(|k| k == "lib" || k == "proc-macro")));
    let reached = dependencies(&meta, root_pkg, dev);
    let local_dirs: Vec<String> = local.iter().filter_map(|p| dir_of(p)).filter_map(|d| rel(runner, &d)).collect();
    let mut rows = Vec::new();
    for pkg in local.iter().filter(|p| reached.contains(p["id"].as_str().unwrap_or(""))) {
        let id = pkg["id"].as_str().unwrap_or("");
        let is_root = pkg["id"] == root_pkg["id"];
        let linked = links.map_or(!(is_root && !has_lib && matches!(unit, Compilation::Harness)), |links| links.contains(id));
        if !linked && (!is_root || links.is_none()) {
            continue;
        }
        let Some(abs) = dir_of(pkg) else { continue };
        let mut compiled = runner.compiled.lock().unwrap_or_else(|e| e.into_inner()).get(id).cloned();
        if !linked && compiled.is_none() {
            // The root, built by this invocation, that the unit does not link: no library and no build script of its
            // was compiled, so none is what the unit is built from.
            compiled = Some(super::compiled_inputs::Compiled { library: Vec::new(), script: Some(Vec::new()) });
        }
        let compiled = compiled.and_then(|c| {
            let script = c.script?;
            Some(if linked { c.library.into_iter().chain(script).collect() } else { script })
        });
        match (rel(runner, &abs), compiled) {
            (Some(dir), Some(read)) => {
                rows.extend(read);
                rows.push(runner.ctx.evaluator.now(WT, &cjin_cases::path_join(&dir, "Cargo.toml")));
            }
            (Some(dir), None) => rows.extend(package_rows(runner, &dir, &local_dirs)),
            (None, Some(read)) if runner.ctx.evaluator.declared_outside(&abs) => rows.extend(read),
            (None, None) if runner.ctx.evaluator.declared_outside(&abs) => rows.extend(outside_rows(runner, &abs)),
            (None, _) => {}
        }
    }
    Ok((rows, has_lib))
}

fn rel(runner: &Cargo, dir: &Path) -> Option<String> {
    dir.strip_prefix(runner.ctx.evaluator.top()).ok().map(|r| r.to_string_lossy().replace('\\', "/"))
}

/// The files (tracked, or new and not ignored) of the package in `dir` that build it: everything but its `tests/`, `benches/` and `examples/`
/// and the packages nested in it.
fn package_rows(runner: &Cargo, dir: &str, local_dirs: &[String]) -> Vec<Row> {
    let prefix = if dir.is_empty() { String::new() } else { format!("{dir}/") };
    let nested: Vec<String> =
        local_dirs.iter().filter(|d| d.as_str() != dir && d.starts_with(&prefix)).map(|d| format!("{d}/")).collect();
    let skipped = ["tests/", "benches/", "examples/"].map(|s| format!("{prefix}{s}"));
    runner
        .visible
        .iter()
        .filter(|f| f.starts_with(&prefix))
        .filter(|f| !skipped.iter().any(|s| f.starts_with(s.as_str())) && !nested.iter().any(|n| f.starts_with(n.as_str())))
        .map(|f| runner.ctx.evaluator.now(WT, f))
        .collect()
}

/// The files of a package outside the worktree that build it, as outside rows: everything under its folder but its
/// `target/`, `.git/`, `tests/`, `benches/` and `examples/`.
fn outside_rows(runner: &Cargo, dir: &Path) -> Vec<Row> {
    let skipped = ["target", ".git", "tests", "benches", "examples"];
    let mut rows = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(folder) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            let top_level = folder == dir;
            if top_level && skipped.iter().any(|s| entry.file_name() == *s) {
                continue;
            }
            match entry.file_type() {
                Ok(t) if t.is_dir() => pending.push(path),
                Ok(t) if t.is_file() => rows.push(runner.ctx.evaluator.now(OUT, &path.to_string_lossy())),
                _ => {}
            }
        }
    }
    rows.sort();
    rows
}

/// The host's target triple (`rustc -vV`), cached once per process, so the graph holds only this platform's dependencies.
pub(super) fn host_triple() -> String {
    static HOST: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    HOST.get_or_init(|| {
        let out = cjin_runner::run_bounded(std::process::Command::new("rustc").arg("-vV")).map(|ended| ended.stdout).unwrap_or_default();
        out.lines().find_map(|l| l.strip_prefix("host: ")).unwrap_or(env!("CJIN_HOST")).to_string()
    }).clone()
}

/// Walk only normal and build edges below the root.
pub(super) fn dependencies(meta: &Value, root: &Value, dev: bool) -> BTreeSet<String> {
    let nodes = meta["resolve"]["nodes"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let by_id: std::collections::HashMap<&str, &Value> = nodes.iter()
        .filter_map(|n| Some((n["id"].as_str()?, n)))
        .collect();
    let mut reached: BTreeSet<String> = BTreeSet::new();
    let mut pending = vec![(root["id"].as_str().unwrap_or("").to_string(), true)];
    while let Some((id, is_root)) = pending.pop() {
        if !reached.insert(id.clone()) {
            continue;
        }
        let Some(node) = by_id.get(id.as_str()) else { continue };
        for dep in node["deps"].as_array().into_iter().flatten() {
            let kinds = dep["dep_kinds"].as_array().map(Vec::as_slice).unwrap_or(&[]);
            let used = (is_root && dev) || kinds.iter().any(|k| k["kind"].is_null() || k["kind"] == "build");
            if used {
                pending.push((dep["pkg"].as_str().unwrap_or("").to_string(), false));
            }
        }
    }
    reached
}
