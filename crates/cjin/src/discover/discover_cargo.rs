//! Listing one cargo package's tests.

use super::build_cargo::{build_cargo, cargo};
use super::cargo_list::cargo_list;
use super::list_rows::list_rows;
use super::Discovery;
use crate::config::RunnerConfig;
use crate::context::Context;
use crate::rows::{rows_from_dep_info, Row, DECL, WT};
use crate::run::run_command;

/// Builds the package at `root` and lists every test of every test binary (its `tests/` targets and its own unit
/// tests), and its doctests when it has a library. No layout is refused (spec section 4). Its registration: what
/// each binary compiled, the package's local compilation graph, the manifests and lock file, every folder under
/// the package, and rustc's version.
pub fn discover_cargo(ctx: &Context, runner: &RunnerConfig, root: &str) -> Result<Discovery, String> {
    let build = build_cargo(ctx, root)?;
    let mut tests = Vec::new();
    let mut rows = build.graph.clone();
    for (target, binary) in &build.binaries {
        for name in cargo_list(binary, &ctx.repo.top.join(root))? {
            tests.push(format!("{}:{root}/{target}::{name}", runner.name));
        }
        rows.extend(rows_from_dep_info(&binary.with_extension("d"), &build.workspace, &ctx.evaluator)?);
    }
    if let (true, Some(names)) = (build.has_lib, &build.doctests) {
        tests.extend(names.iter().map(|name| format!("{}:{root}/doc/lib::{name}", runner.name)));
    } else if build.has_lib {
        let manifest = ctx.repo.top.join(root).join("Cargo.toml");
        let out = run_command(&cargo(), &["test", "--doc", "--manifest-path", &manifest.to_string_lossy(), "--", "--list", "--format", "terse"], &ctx.repo.top)?;
        tests.extend(out.lines().filter_map(|l| l.strip_suffix(": test")).map(|name| format!("{}:{root}/doc/lib::{name}", runner.name)));
    }
    rows.extend(build_level_rows(ctx, root));
    rows.extend(list_rows(root, &ctx.evaluator));
    Ok(Discovery { rows, tests })
}

/// The rows every cargo test of `root` shares: its manifest, the workspace manifest, the lock file, the toolchain
/// pin, cargo's configuration, rustc's version and the platform.
pub fn build_level_rows(ctx: &Context, root: &str) -> Vec<Row> {
    let mut rows: Vec<Row> = [format!("{root}/Cargo.toml"), "Cargo.toml".into(), "Cargo.lock".into(), "rust-toolchain.toml".into(), "rust-toolchain".into(), ".cargo/config.toml".into()]
        .iter()
        .map(|f| ctx.evaluator.now(WT, f))
        .collect();
    rows.push(ctx.evaluator.now(DECL, "version:rustc -vV"));
    rows.push(ctx.evaluator.now(DECL, "platform"));
    rows
}
