//! Run an individual command and register the files it used.
use super::{rows_from_reads, Context};
use cjin_cases::{TestCase, TestKind};
use cjin_limits::TEST_DEADLINE;
use cjin_outcome::{cargo_outcome, pytest_outcome};
use cjin_rows::{Row, DECL, ENV};
use cjin_runner::TestRun;
use std::path::PathBuf;

/// A prepared test invocation and its compile-time inputs.
pub struct Command {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    pub env: Vec<(String, String)>,
    pub skip: Vec<PathBuf>,
    pub rows: Vec<Row>,
    pub graph: Option<(String, Vec<Row>)>,
}
/// Captures the start time before any inputs are collected.
pub fn begin(ctx: &Context) -> std::time::SystemTime {
    // Taken before any row is hashed, so an edit between hashing and running is caught too.
    let started = std::time::SystemTime::now();
    if let Some(watch) = &ctx.watch {
        watch.take();
    }
    ctx.evaluator.forget();
    started
}
/// Runs a prepared test and refuses uncertain observations.
pub fn execute(ctx: &Context, case: &TestCase, started: std::time::SystemTime, command: Command) -> Result<TestRun, String> {
    let Command { program, args, cwd, env, skip, mut rows, graph } = command;
    rows.push(ctx.evaluator.now(DECL, "platform"));
    for var in &ctx.config.caller_env {
        rows.push(ctx.evaluator.now(ENV, var.clone()));
    }
    let run = ctx.tracer.trace(&program, &args, &cwd, &ctx.config.caller_env, &env, TEST_DEADLINE, ctx.tools.as_deref());
    let (outcome, why) = match (&case.kind, run.code) {
        (_, None) => ("error".to_string(), run.why.clone()),
        (TestKind::Pytest { .. }, code) => pytest_outcome(code, &run.output),
        (TestKind::Cargo { name, .. }, code) => cargo_outcome(code, &run.output, name),
    };
    ctx.evaluator.forget();
    let read = rows_from_reads(&run.reads, &run.kinds, &ctx.evaluator, &ctx.tracked, &skip);
    let (linkers, unseen): (Vec<&String>, Vec<&String>) = run.unseen.iter().partition(|u| is_inert(u));
    rows.extend(linkers.iter().map(|u| ctx.evaluator.now(cjin_rows::OUT, u.split(" (").next().unwrap_or(u))));
    let graph_rows: Vec<Row> = graph.as_ref().map(|g| g.1.clone()).unwrap_or_default();
    let before: Vec<Row> = rows.iter().chain(graph_rows.iter()).cloned().collect();
    let edited = changed_since(ctx, &before, &read.rows, started).or_else(|| watched_change(ctx, &before, &read.rows));
    let refused = if let Some(file) = edited {
        Some(format!("{file} changed while {} ran. Prove again when nothing is editing the tree.", case.id))
    } else if !unseen.is_empty() {
        let names: Vec<&str> = unseen.iter().map(|u| u.as_str()).collect();
        Some(format!("the tracer could not see {}; its reads are unknown.", names.join(", ")))
    } else {
        read.untracked
            .first()
            .map(|f| format!("{} read {f}, which git does not track. Add it to git, or stop reading it.", case.id))
    };
    let in_group: std::collections::BTreeSet<(String, String)> =
        graph_rows.iter().map(|r| (r.kind.clone(), r.name.clone())).collect();
    rows.extend(read.rows.into_iter().filter(|r| !in_group.contains(&(r.kind.clone(), r.name.clone()))));
    let group = graph.map(|(name, members)| {
        let row = cjin_diff::group_row(&name, &members);
        rows.push(row.clone());
        (name, row.hash, members)
    });
    rows.sort();
    rows.dedup_by(|a, b| a.kind == b.kind && a.name == b.name);
    Ok(TestRun { outcome, why, output: run.output, duration_ms: run.wall.as_millis() as i64, rows, refused, group })
}

/// Programs the tracer cannot see on macOS (the system protects them, and they are built for arm64e, which the
/// tracer's library cannot load into) that are accepted unseen because they read no worktree file by their nature:
/// small utilities that report or wait, and the C compiler driver and linker when a doctest links (they read build
/// artifacts). Each is registered by its path. A shell or any program that can read files the test names is never
/// on this list.
fn is_inert(unseen: &str) -> bool {
    let program = unseen.split(" (").next().unwrap_or(unseen);
    let name = std::path::Path::new(program).file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned());
    [
        "true", "false", "echo", "printf", "sleep", "ps", "kill", "uname", "date", "hostname", "id", "whoami", "vm_stat",
        "sysctl", "sw_vers", "getconf", "cc", "c++", "clang", "clang++", "ld", "ld64", "xcrun", "ar",
    ]
    .contains(&name.as_str())
}

/// The first worktree input (of the build rows taken before the run, or of what the run read) modified since
/// `started`: its result is thrown away, since it may have read a file in one state and be registered on another.
pub fn changed_since(
    ctx: &Context,
    before: &[cjin_rows::Row],
    read: &[cjin_rows::Row],
    started: std::time::SystemTime,
) -> Option<String> {
    use cjin_rows::{LIST, STAT, WT};
    before
        .iter()
        .chain(read)
        .filter(|r| r.kind == WT || r.kind == LIST || r.kind == STAT)
        .find(|r| std::fs::metadata(ctx.repo.top.join(&r.name)).and_then(|m| m.modified()).is_ok_and(|t| t >= started))
        .map(|r| r.name.clone())
}

/// The first input of the test a file event named while it ran (a listed folder counts when an entry in it
/// changed). A lost event counts as a change of everything.
fn watched_change(ctx: &Context, before: &[cjin_rows::Row], read: &[cjin_rows::Row]) -> Option<String> {
    use cjin_rows::{LIST, STAT, WT};
    let (changed, lost) = ctx.watch.as_ref()?.take();
    if lost {
        return Some("the worktree (a file event was lost)".into());
    }
    before.iter().chain(read).filter(|r| r.kind == WT || r.kind == STAT || r.kind == LIST).find_map(|r| {
        let hit = changed.contains(&r.name)
            || (r.kind == LIST
                && changed
                    .iter()
                    .any(|c| c.rsplit_once('/').map_or(r.name.is_empty() || r.name == ".", |(parent, _)| parent == r.name)));
        hit.then(|| r.name.clone())
    })
}
