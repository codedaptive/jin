//! Listing one test-only package.

use super::build_cargo::{build_cargo, cargo};
use super::cargo_list::cargo_list;
use super::list_rows::list_rows;
use super::Discovery;
use crate::config::RunnerConfig;
use crate::context::Context;
use crate::rows::{rows_from_dep_info, DECL, WT};
use crate::run::run_command;

/// Checks the package compiles only the files its tests declare (spec section 4), builds it, and lists each test
/// binary. Its registration: the files compiled into each binary, the manifests and lock file, the toolchain pin,
/// every folder under the package, and rustc's version.
pub fn discover_cargo(ctx: &Context, runner: &RunnerConfig, root: &str) -> Result<Discovery, String> {
    refuse_whole_crate(ctx, root)?;
    let build = build_cargo(ctx, root)?;
    let mut tests = Vec::new();
    let mut rows = Vec::new();
    for (target, binary) in &build.binaries {
        for name in cargo_list(binary, &ctx.repo.top.join(root))? {
            tests.push(format!("{}:{root}/{target}::{name}", runner.name));
        }
        let compiled = rows_from_dep_info(&binary.with_extension("d"), &build.workspace, &ctx.evaluator)?;
        if let Some(row) = compiled.iter().find(|r| has_test_module(ctx, &r.name)) {
            return Err(format!(
                "{} has a #[cfg(test)] module, which {target} compiles. Move its tests into {root}.",
                row.name
            ));
        }
        rows.extend(compiled);
    }
    for file in [format!("{root}/Cargo.toml"), "Cargo.toml".into(), "Cargo.lock".into(), "rust-toolchain.toml".into(), "rust-toolchain".into(), ".cargo/config.toml".into()] {
        rows.push(ctx.evaluator.now(WT, file));
    }
    rows.extend(list_rows(root, &ctx.evaluator));
    rows.push(ctx.evaluator.now(DECL, "version:rustc -vV"));
    rows.push(ctx.evaluator.now(DECL, "platform"));
    Ok(Discovery { rows, tests })
}

/// Refuses a test package that has a library or links a local crate, unless `jin.toml` lists it under `whole`.
fn refuse_whole_crate(ctx: &Context, root: &str) -> Result<(), String> {
    if ctx.config.whole.iter().any(|w| w == root) {
        return Ok(());
    }
    let manifest = ctx.repo.top.join(root).join("Cargo.toml");
    let manifest = manifest.to_string_lossy();
    let meta = run_command(&cargo(), &["metadata", "--no-deps", "--format-version", "1", "--manifest-path", &manifest], &ctx.repo.top)?;
    let meta: serde_json::Value = serde_json::from_str(&meta).map_err(|e| format!("4:cargo metadata: {e}"))?;
    let wanted = ctx.repo.top.join(root).join("Cargo.toml");
    let package = meta["packages"].as_array().and_then(|ps| ps.iter().find(|p| p["manifest_path"].as_str().map(std::path::Path::new) == Some(wanted.as_path())));
    let Some(package) = package else { return Ok(()) };
    for dep in package["dependencies"].as_array().into_iter().flatten() {
        if dep["path"].is_string() {
            let name = dep["name"].as_str().unwrap_or("?");
            return Err(format!("{root} links {name}, so its tests compile all of {name}. Include only the files each test tests (#[path]), or list {root} under whole in jin.toml."));
        }
    }
    if package["targets"].as_array().into_iter().flatten().any(|t| t["kind"].as_array().is_some_and(|k| k.iter().any(|k| k == "lib"))) {
        return Err(format!("{root} has a library, so its doctests and unit tests compile all of it. A test package has only tests/ files."));
    }
    Ok(())
}

/// Whether worktree file `rel` holds a `#[cfg(test)]` module.
fn has_test_module(ctx: &Context, rel: &str) -> bool {
    rel.ends_with(".rs") && std::fs::read_to_string(ctx.repo.top.join(rel)).is_ok_and(|t| t.contains("#[cfg(test)]"))
}
