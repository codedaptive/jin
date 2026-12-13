//! Running one test.

use super::{cargo_outcome, pytest_outcome, traced, TestRun};
use crate::context::Context;
use crate::discover::{build_cargo, TestCase, TestKind};
use crate::rows::{rows_from_dep_info, rows_from_reads, ENV, DECL, WT};
use std::path::PathBuf;
use std::time::Duration;

/// Each test's deadline (spec section 9).
pub const TEST_DEADLINE: Duration = Duration::from_secs(30);

/// Runs `case` alone, traced, and builds its registration: the build record (cargo's dependency file), what it
/// read, and the build-level rows.
pub fn run_test(ctx: &Context, case: &TestCase) -> Result<TestRun, String> {
    let runner = ctx.runner(&case.runner).ok_or_else(|| format!("no runner {}", case.runner))?;
    let mut rows = Vec::new();
    let (program, args, cwd, env, skip) = match &case.kind {
        TestKind::Pytest { node } => {
            let python = runner.program.clone().unwrap_or_else(|| "python3".into());
            rows.push(ctx.evaluator.now(DECL, format!("version:{python} --version")));
            let args = ["-m", "pytest", "-p", "no:cacheprovider", "-q", node.as_str()].map(String::from).to_vec();
            (python, args, ctx.repo.top.clone(), crate::discover::python_env(ctx), vec![ctx.pycache()])
        }
        TestKind::Cargo { root, target, name } => {
            let build = build_cargo(ctx, root)?;
            let binary = build.binaries.get(target).ok_or_else(|| format!("{root} has no test target {target}"))?;
            rows.extend(rows_from_dep_info(&binary.with_extension("d"), &build.workspace, &ctx.evaluator)?);
            for file in [format!("{root}/Cargo.toml"), "Cargo.lock".into(), "rust-toolchain.toml".into()] {
                rows.push(ctx.evaluator.now(WT, file));
            }
            rows.push(ctx.evaluator.now(DECL, "version:rustc -vV"));
            let copy = validated_copy(ctx, binary)?;
            let dir = ctx.repo.top.join(root);
            let env = vec![("CARGO_MANIFEST_DIR".to_string(), dir.to_string_lossy().into_owned())];
            let args = vec![name.clone(), "--exact".into(), "--test-threads=1".into()];
            (copy.to_string_lossy().into_owned(), args, dir, env, vec![ctx.bin_dir()])
        }
    };
    rows.push(ctx.evaluator.now(DECL, "platform"));
    for var in &ctx.config.caller_env {
        rows.push(ctx.evaluator.now(ENV, var.clone()));
    }
    let run = traced(&program, &args, &cwd, &ctx.config.caller_env, &env, TEST_DEADLINE);
    let (outcome, why) = match (&case.kind, run.code) {
        (_, None) => ("error".to_string(), run.why.clone()),
        (TestKind::Pytest { .. }, code) => pytest_outcome(code, &run.output),
        (TestKind::Cargo { .. }, code) => cargo_outcome(code, &run.output),
    };
    ctx.evaluator.forget();
    let read = rows_from_reads(&run.reads, &ctx.evaluator, &ctx.tracked, &skip);
    let refused = if !run.unseen.is_empty() {
        Some(format!("the tracer could not see {}; its reads are unknown.", run.unseen.join(", ")))
    } else {
        read.untracked.first().map(|f| format!("{} read {f}, which git does not track. Add it to git, or stop reading it.", case.id))
    };
    rows.extend(read.rows);
    rows.sort();
    rows.dedup_by(|a, b| a.kind == b.kind && a.name == b.name);
    Ok(TestRun { outcome, why, output: run.output, duration_ms: run.wall.as_millis() as i64, rows, refused })
}

/// The validated binary copied into Jin's private folder under its own hash, read-only, so a build that replaces
/// the original during the run cannot change what runs.
fn validated_copy(ctx: &Context, binary: &std::path::Path) -> Result<PathBuf, String> {
    let bytes = std::fs::read(binary).map_err(|e| format!("{}: {e}", binary.display()))?;
    let name = format!("{}-{}", binary.file_name().map_or("test".into(), |n| n.to_string_lossy().into_owned()), &crate::repo::blob_id(&bytes)[..16]);
    let copy = ctx.bin_dir().join(name);
    if !copy.is_file() {
        std::fs::create_dir_all(ctx.bin_dir()).map_err(|e| e.to_string())?;
        let temp = copy.with_extension("partial");
        std::fs::write(&temp, &bytes).map_err(|e| e.to_string())?;
        set_read_only_executable(&temp)?;
        std::fs::rename(&temp, &copy).map_err(|e| e.to_string())?;
    }
    Ok(copy)
}

#[cfg(unix)]
fn set_read_only_executable(path: &std::path::Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o555)).map_err(|e| e.to_string())
}

#[cfg(not(unix))]
fn set_read_only_executable(_path: &std::path::Path) -> Result<(), String> {
    Ok(())
}
