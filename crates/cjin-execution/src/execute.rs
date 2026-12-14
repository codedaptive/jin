//! Run an individual command and register the files it used.
use super::Execution;
use cjin_cases::{TestCase, TestKind};
use cjin_limits::TEST_DEADLINE;
use cjin_outcome::{cargo_outcome, pytest_outcome};
use cjin_rows::{Row, DECL, ENV};
use cjin_runner::{RunError, TestRun};
use std::path::PathBuf;

/// A prepared test invocation and its compile-time inputs.
pub struct Command {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    pub env: Vec<(String, String)>,
    pub rows: Vec<Row>,
    pub graph: Option<(String, Vec<Row>)>,
}
/// Captures the start time before any inputs are collected.
pub fn begin(ctx: &Execution<'_>) -> std::time::SystemTime {
    // Taken before any row is hashed, so an edit between hashing and running is caught too.
    let started = std::time::SystemTime::now();
    if let Some(events) = ctx.events {
        events();
    }
    ctx.evaluator.forget();
    started
}
/// Runs a prepared test and refuses uncertain observations.
pub fn execute(
    ctx: &Execution<'_>,
    case: &TestCase,
    started: std::time::SystemTime,
    command: Command,
    classify: impl FnOnce(super::TraceInputs<'_>) -> Result<(), String>,
) -> Result<TestRun, RunError> {
    let Command { program, args, cwd, env, mut rows, mut graph } = command;
    rows.push(ctx.evaluator.now(DECL, "platform"));
    for var in &ctx.config.caller_env {
        rows.push(ctx.evaluator.now(ENV, var));
    }
    let mut run = ctx.tracer.trace(&program, &args, &cwd, &ctx.config.caller_env, &env, TEST_DEADLINE, ctx.tools);
    let mut inert = Vec::new();
    let mut causes = Vec::new();
    for entry in &run.unseen {
        match inert_program(entry) {
            Some(path) => inert.push(path),
            None => causes.push(entry.as_str()),
        }
    }
    causes.sort_unstable();
    causes.dedup();
    if causes.iter().any(|e| e.ends_with(" (TracerCannotStart)") || e.ends_with(" (TraceForbidden)")) {
        return Err(RunError::Fatal(format!("4:{}: the tracer could not start for {}. Check tracing permissions.", case.id, causes.join(", "))));
    }
    let (outcome, why) = match (&case.kind, run.code) {
        (_, None) => ("error".to_string(), run.why.clone()),
        (TestKind::Pytest { .. }, code) => pytest_outcome(code, &run.output),
        (TestKind::Cargo { name, .. }, code) => cargo_outcome(code, &run.output, name),
    };
    ctx.evaluator.forget();
    let mut shared = std::collections::BTreeSet::new();
    let mut derived = Vec::new();
    let (mut changed, mut refusal) = (None, None);
    let scans = classify(super::TraceInputs {
        processes: &run.processes, created: &run.created,
        writes: &run.writes, reads: &mut run.reads, kinds: &mut run.kinds, shared: &mut shared,
        programs: &mut run.programs, rows: &mut derived, changed: &mut changed, refusal: &mut refusal,
    });
    let mut read = ctx.read_rows(&run);
    read.rows.extend(derived);
    for path in inert {
        if !ctx.evaluator.private(std::path::Path::new(path)) {
            rows.push(ctx.evaluator.now(cjin_rows::OUT, path));
        }
    }
    let compiled = graph.iter().flat_map(|(_, rows)| rows);
    let inputs: Vec<Row> = rows.iter().chain(compiled).chain(&read.rows).cloned().collect();
    let edited = changed.or_else(|| ctx.evaluator.changed_since(&inputs, started)).or_else(|| watched_change(ctx, &inputs));
    let refusal = refusal.or_else(|| read.untracked.first().map(|file| super::untracked_read(&case.id, file)));
    super::check::observations(&case.id, &causes, scans.err(), &run.leftovers, edited, refusal)?;
    if graph.is_none() && !shared.is_empty() {
        let members: Vec<_> = read.rows.iter()
            .filter(|r| r.kind == cjin_rows::STAT && shared.contains(&ctx.evaluator.top().join(&r.name)))
            .cloned().collect();
        if !members.is_empty() {
            graph = Some((format!("{}:startup", case.runner), members));
        }
    }
    let graph_rows = graph.as_ref().map(|g| g.1.as_slice()).unwrap_or_default();
    let in_group: std::collections::BTreeSet<(String, String)> = graph_rows.iter().map(|r| (r.kind.clone(), r.name.clone())).collect();
    rows.extend(read.rows.into_iter().filter(|r| !in_group.contains(&(r.kind.clone(), r.name.clone()))));
    let group = graph.map(|(name, members)| {
        let row = cjin_rows::group_row(&name, &members);
        rows.push(row.clone());
        (name, row.hash, members)
    });
    rows.sort();
    rows.dedup_by(|a, b| a.kind == b.kind && a.name == b.name);
    if outcome == "error" {
        let missing = match case.kind {
            TestKind::Cargo { .. } => run.code == Some(0) && run.output.lines().any(|l| l == "running 0 tests"),
            TestKind::Pytest { .. } => {
                run.code == Some(4)
                    && (run.output.contains("ERROR: not found:") || run.output.contains("ERROR: file or directory not found:"))
            }
        };
        if missing {
            return Err(RunError::unknown(&case.id));
        }
    }
    Ok(TestRun { outcome, why, output: run.output, duration_ms: run.wall.as_millis() as i64, rows, group, imports: vec![] })
}

/// Programs the tracer cannot see on macOS (the system protects them, and they are built for arm64e, which the
/// tracer's library cannot load into) that are accepted unseen because they read no worktree file by their nature:
/// small utilities that report or wait, and the C compiler driver and linker when a doctest links (they read build
/// artifacts). Each is registered by its path. A shell or any program that can read files the test names is never
/// on this list.
fn inert_program(unseen: &str) -> Option<&str> {
    let program = unseen.strip_suffix(" (Protected)")?;
    let name = std::path::Path::new(program).file_name()?.to_str()?;
    [
        "true", "false", "echo", "printf", "sleep", "ps", "kill", "uname", "date", "hostname", "id", "whoami", "vm_stat", "sysctl",
        "sw_vers", "getconf", "cc", "c++", "clang", "clang++", "ld", "ld64", "xcrun", "ar",
    ]
    .contains(&name)
    .then_some(program)
}

/// The first input of the test a file event named while it ran (a listed folder counts when an entry in it
/// changed). A lost event counts as a change of everything.
fn watched_change(ctx: &Execution<'_>, inputs: &[Row]) -> Option<String> {
    use cjin_rows::{LIST, STAT, WT};
    let (changed, lost) = (ctx.events?)();
    if lost {
        return Some("the worktree (a file event was lost)".into());
    }
    inputs.iter().filter(|r| r.kind == WT || r.kind == STAT || r.kind == LIST).find_map(|r| {
        let hit = changed.contains(&r.name)
            || (r.kind == LIST
                && changed
                    .iter()
                    .any(|c| c.rsplit_once('/').map_or(r.name.is_empty() || r.name == ".", |(parent, _)| parent == r.name)));
        hit.then(|| r.name.clone())
    })
}
