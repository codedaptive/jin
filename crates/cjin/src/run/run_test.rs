//! Running one test.

use super::{cargo_outcome, pytest_outcome, traced_with, TestRun};
use crate::context::Context;
use crate::discover::{build_cargo, build_level_rows, cargo, TestCase, TestKind};
use crate::rows::{rows_from_dep_info, rows_from_reads, Row, DECL, ENV};
use std::path::PathBuf;
use std::time::Duration;

/// Each test's deadline (spec section 9).
pub const TEST_DEADLINE: Duration = Duration::from_secs(30);

/// Runs `case` alone, traced, and builds its registration: the build record (cargo's dependency file), what it
/// read, and the build-level rows.
pub fn run_test(ctx: &Context, case: &TestCase) -> Result<TestRun, String> {
    // Taken before any row is hashed, so an edit between hashing and running is caught too.
    let started = std::time::SystemTime::now();
    if let Some(watch) = &ctx.watch {
        watch.take();
    }
    ctx.evaluator.forget();
    let runner = ctx.runner(&case.runner).ok_or_else(|| format!("no runner {}", case.runner))?;
    let mut rows = Vec::new();
    let mut graph: Option<(String, Vec<Row>)> = None;
    let (program, args, cwd, env, skip) = match &case.kind {
        TestKind::Pytest { node } => {
            let python = runner.program.clone().unwrap_or_else(|| "python3".into());
            rows.push(ctx.evaluator.now(DECL, format!("version:{python} --version")));
            let args = ["-m", "pytest", "-p", "no:cacheprovider", "-q", node.as_str()].map(String::from).to_vec();
            (python, args, ctx.repo.top.clone(), crate::discover::python_env(ctx), vec![ctx.pycache()])
        }
        TestKind::Cargo { root, kind, target, name } => {
            let build = build_cargo(ctx, root)?;
            if !build.graph.is_empty() {
                graph = Some((format!("cargo:{root}"), build.graph.clone()));
            }
            rows.extend(build_level_rows(ctx, root));
            if kind == "doc" {
                let manifest = ctx.repo.top.join(root).join("Cargo.toml").to_string_lossy().into_owned();
                // rustdoc does not match doctest names with --exact; the full name is the filter, and the outcome checks that
                // exactly the named doctest ran.
                let args = ["test", "--doc", "--manifest-path", &manifest, "--", name.as_str()].map(String::from).to_vec();
                (cargo(), args, ctx.repo.top.clone(), toolchain_env(), Vec::new())
            } else {
                let binary = build.binaries.get(&format!("{kind}/{target}")).ok_or_else(|| format!("{root} has no {kind} target {target}"))?;
                let compiled = rows_from_dep_info(&binary.with_extension("d"), &build.workspace, &ctx.evaluator)?;
                let built = std::fs::metadata(binary).and_then(|m| m.modified()).map_err(|e| format!("{}: {e}", binary.display()))?;
                if let Some(file) = changed_since(ctx, &compiled, &[], built) {
                    let why = format!("{file} changed after {} was built. Prove again when nothing is editing the tree.", case.id);
                    return Ok(TestRun { outcome: "error".into(), why: why.clone(), output: String::new(), duration_ms: 0, rows: Vec::new(), refused: Some(why), group: None });
                }
                rows.extend(compiled);
                let copy = validated_copy(ctx, binary)?;
                let dir = ctx.repo.top.join(root);
                let env = vec![("CARGO_MANIFEST_DIR".to_string(), dir.to_string_lossy().into_owned())];
                let args = vec![name.clone(), "--exact".into(), "--test-threads=1".into()];
                (copy.to_string_lossy().into_owned(), args, dir, env, vec![ctx.bin_dir()])
            }
        }
    };
    rows.push(ctx.evaluator.now(DECL, "platform"));
    for var in &ctx.config.caller_env {
        rows.push(ctx.evaluator.now(ENV, var.clone()));
    }
    let run = traced_with(&program, &args, &cwd, &ctx.config.caller_env, &env, TEST_DEADLINE, ctx.tools.as_deref());
    let (outcome, why) = match (&case.kind, run.code) {
        (_, None) => ("error".to_string(), run.why.clone()),
        (TestKind::Pytest { .. }, code) => pytest_outcome(code, &run.output),
        (TestKind::Cargo { name, .. }, code) => cargo_outcome(code, &run.output, name),
    };
    ctx.evaluator.forget();
    let read = rows_from_reads(&run.reads, &run.kinds, &ctx.evaluator, &ctx.tracked, &skip);
    let (linkers, unseen): (Vec<&String>, Vec<&String>) = run.unseen.iter().partition(|u| is_inert(u));
    rows.extend(linkers.iter().map(|u| ctx.evaluator.now(crate::rows::OUT, u.split(" (").next().unwrap_or(u))));
    let graph_rows: Vec<Row> = graph.as_ref().map(|g| g.1.clone()).unwrap_or_default();
    let before: Vec<Row> = rows.iter().chain(graph_rows.iter()).cloned().collect();
    let edited = changed_since(ctx, &before, &read.rows, started).or_else(|| watched_change(ctx, &before, &read.rows));
    let refused = if let Some(file) = edited {
        Some(format!("{file} changed while {} ran. Prove again when nothing is editing the tree.", case.id))
    } else if !unseen.is_empty() {
        let names: Vec<&str> = unseen.iter().map(|u| u.as_str()).collect();
        Some(format!("the tracer could not see {}; its reads are unknown.", names.join(", ")))
    } else {
        read.untracked.first().map(|f| format!("{} read {f}, which git does not track. Add it to git, or stop reading it.", case.id))
    };
    let in_group: std::collections::BTreeSet<(String, String)> = graph_rows.iter().map(|r| (r.kind.clone(), r.name.clone())).collect();
    rows.extend(read.rows.into_iter().filter(|r| !in_group.contains(&(r.kind.clone(), r.name.clone()))));
    let group = graph.map(|(name, members)| {
        let row = crate::rows::group_row(&name, &members);
        rows.push(row.clone());
        (name, row.hash, members)
    });
    rows.sort();
    rows.dedup_by(|a, b| a.kind == b.kind && a.name == b.name);
    Ok(TestRun { outcome, why, output: run.output, duration_ms: run.wall.as_millis() as i64, rows, refused, group })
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

/// What cargo needs under a scratch home: the real toolchain and cargo homes.
fn toolchain_env() -> Vec<(String, String)> {
    let home = std::env::var("HOME").unwrap_or_default();
    let get = |var: &str, default: &str| std::env::var(var).unwrap_or_else(|_| format!("{home}/{default}"));
    vec![("CARGO_HOME".into(), get("CARGO_HOME", ".cargo")), ("RUSTUP_HOME".into(), get("RUSTUP_HOME", ".rustup"))]
}

/// Programs the tracer cannot see on macOS (the system protects them, and they are built for arm64e, which the
/// tracer's library cannot load into) that are accepted unseen because they read no worktree file by their nature:
/// small utilities that report or wait, and the C compiler driver and linker when a doctest links (they read build
/// artifacts). Each is registered by its path. A shell or any program that can read files the test names is never
/// on this list.
fn is_inert(unseen: &str) -> bool {
    let program = unseen.split(" (").next().unwrap_or(unseen);
    let name = std::path::Path::new(program).file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned());
    ["true", "false", "echo", "printf", "sleep", "ps", "kill", "uname", "date", "hostname", "id", "whoami", "vm_stat", "sysctl", "sw_vers", "getconf", "cc", "c++", "clang", "clang++", "ld", "ld64", "xcrun", "ar"]
        .contains(&name.as_str())
}

/// The first worktree input (of the build rows taken before the run, or of what the run read) modified since
/// `started`: its result is thrown away, since it may have read a file in one state and be registered on another.
fn changed_since(ctx: &Context, before: &[crate::rows::Row], read: &[crate::rows::Row], started: std::time::SystemTime) -> Option<String> {
    use crate::rows::{LIST, STAT, WT};
    before
        .iter()
        .chain(read)
        .filter(|r| r.kind == WT || r.kind == LIST || r.kind == STAT)
        .find(|r| std::fs::metadata(ctx.repo.top.join(&r.name)).and_then(|m| m.modified()).is_ok_and(|t| t >= started))
        .map(|r| r.name.clone())
}

/// The first input of the test a file event named while it ran (a listed folder counts when an entry in it
/// changed). A lost event counts as a change of everything.
fn watched_change(ctx: &Context, before: &[crate::rows::Row], read: &[crate::rows::Row]) -> Option<String> {
    use crate::rows::{LIST, STAT, WT};
    let (changed, lost) = ctx.watch.as_ref()?.take();
    if lost {
        return Some("the worktree (a file event was lost)".into());
    }
    before.iter().chain(read).filter(|r| r.kind == WT || r.kind == STAT || r.kind == LIST).find_map(|r| {
        let hit = changed.contains(&r.name)
            || (r.kind == LIST && changed.iter().any(|c| c.rsplit_once('/').map_or(r.name.is_empty() || r.name == ".", |(parent, _)| parent == r.name)));
        hit.then(|| r.name.clone())
    })
}
