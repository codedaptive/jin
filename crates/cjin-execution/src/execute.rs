//! Run an individual command and register the files it used.
use super::Execution;
use cjin_cases::{TestCase, TestKind};
use cjin_runner::TEST_DEADLINE;
use cjin_outcome::{cargo_outcome, pytest_outcome};
use cjin_rows::{session, Row, DECL, ENV};
use cjin_runner::{RunError, TestRun};
use std::path::PathBuf;

/// A prepared test invocation, how many tests it runs, and its compile-time inputs.
pub struct Command {
    pub program: String,
    pub cases: usize,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    pub env: Vec<(String, String)>,
    pub rows: Vec<Row>,
    pub graph: Option<(String, Vec<Row>)>,
    /// For a run of several tests: stopped once its output has not grown for this long, one test then being past its
    /// own limit; its runner reads the tests that finished from what it wrote, at that stop or the bound's.
    pub quiet: Option<std::time::Duration>,
    /// For a run that stops itself at the bound and at each test's limit: how long after them it is given to end.
    pub grace: std::time::Duration,
}

/// Why a run of several tests whose runner reads the tests that finished was stopped before it ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// The invocation's bound (ruling 88).
    Bound,
    /// Its output did not grow for `Command::quiet`: the test running then was past its own limit (ruling 52).
    Quiet,
}
/// Captures the start time before any inputs are collected.
pub fn begin(ctx: &Execution<'_>) -> std::time::SystemTime {
    // Taken before any row is hashed, so an edit between hashing and running is caught too.
    let started = std::time::SystemTime::now();
    ctx.evaluator.forget();
    started
}
/// Runs a prepared test and refuses uncertain observations. The run's limit is the 30-second limit on one test for
/// each test it runs (ruling 52). A run that passes it is stopped and ends as an error saying it is slow, whatever its
/// trace left unfinished, with all it printed: for a run of several tests the runner keeps each failure it reported and
/// runs the rest again alone (ruling 73).
pub fn execute(
    ctx: &Execution<'_>,
    case: &TestCase,
    started: std::time::SystemTime,
    command: Command,
    classify: impl FnOnce(super::TraceInputs<'_>) -> Result<(), String>,
) -> Result<TestRun, RunError> {
    let Command { program, cases, args, cwd, mut env, mut rows, mut graph, quiet, grace } = command;
    rows.push(ctx.evaluator.now(DECL, "platform"));
    let keep = session::inherited(&ctx.config.caller_env, matches!(case.kind, TestKind::Pytest { .. }));
    for var in session::common(&ctx.config.caller_env) {
        rows.push(ctx.evaluator.now(ENV, var));
    }
    if cfg!(target_os = "macos") && ctx.tools.is_some() && !env.iter().any(|(name, _)| name == "JIN_SYSTEM_TOOLS") {
        env.push(("JIN_SYSTEM_TOOLS".into(), IN_PLACE.join(":")));
    }
    let (limit, by_bound) = cjin_runner::test_limit(cases);
    let quiet = quiet.filter(|_| cases > 1);
    let mut run = ctx.tracer.trace_quiet(&program, &args, &cwd, &keep, &env, limit + grace, quiet, ctx.tools);
    let stopped = run.over_limit && run.code.is_none();
    let bounded = || RunError::Bounded { message: cjin_runner::stopped_at_bound(&case.id, limit), kept: vec![None; cases.max(1)] };
    if stopped && by_bound && quiet.is_none() {
        return Err(bounded());
    }
    let stop = match () {
        _ if stopped && by_bound => Some(Stop::Bound),
        _ if run.quiet && run.code.is_none() => Some(Stop::Quiet),
        _ => None,
    };
    ctx.register_utilities(&mut run, &mut rows);
    let mut causes = Vec::new();
    for entry in &run.unseen {
        match compiler_tool(entry) {
            Some(path) if ctx.evaluator.private(std::path::Path::new(path))
                || ctx.evaluator.is_output(std::path::Path::new(path), &run.created, ctx.tracked) => {}
            Some(path) => rows.push(ctx.evaluator.now(cjin_rows::OUT, path)),
            None => causes.push(entry.as_str()),
        }
    }
    causes.sort_unstable();
    causes.dedup();
    if let Some(error) = super::startup_error(&case.id, &run.unseen) {
        return Err(RunError::Fatal(error));
    }
    let (outcome, why) = match (&case.kind, run.code) {
        _ if stop == Some(Stop::Bound) => ("error".to_string(), cjin_runner::stopped_at_bound(&case.id, limit)),
        _ if stopped => ("error".to_string(), format!(
            "it ran past the {} s limit on one test and was stopped: the test is slow. Make it faster, or split it.",
            TEST_DEADLINE.as_secs()
        )),
        (_, None) => ("error".to_string(), run.why.clone()),
        (TestKind::Pytest { .. }, code) => pytest_outcome(code, &run.output),
        (TestKind::Cargo { name, .. }, code) => cargo_outcome(code, &run.output, name),
        (TestKind::Swift { .. }, code) => (if code == Some(0) { "pass" } else { "fail" }.to_string(), String::new()),
    };
    ctx.evaluator.forget();
    let mut shared = std::collections::BTreeSet::new();
    let mut derived = Vec::new();
    let mut built = Vec::new();
    let (mut changed, mut refusal) = (None, None);
    let scans = classify(super::TraceInputs {
        code: run.code, stop, named: &run.named, processes: &run.processes, created: &run.created,
        writes: &run.writes, reads: &mut run.reads, kinds: &mut run.kinds, shared: &mut shared,
        programs: &mut run.programs, rows: &mut derived, built: &mut built, changed: &mut changed, refusal: &mut refusal,
    });
    let mut read = ctx.read_rows(&run);
    read.rows.extend(derived);
    let compiled = graph.iter().flat_map(|(_, rows)| rows);
    let mut inputs: Vec<Row> = rows.iter().chain(compiled).chain(&built).chain(&read.rows).cloned().collect();
    inputs.extend(read.untracked.iter().map(|file| ctx.evaluator.now(cjin_rows::WT, file)));
    let edited = changed.or_else(|| super::changes::edited(ctx, &inputs, &read.outputs, &run, started));
    let refusal = refusal.or_else(|| read.untracked.first().map(|file| super::untracked_read(&case.id, file)));
    let scan_error = scans.err().map(|error| {
        if run.code.is_none() && !run.why.is_empty() {
            format!("{} before pytest could finish recording: {error}", run.why)
        } else {
            error
        }
    });
    if !stopped || stop.is_some() {
        let checked = super::check::observations(&case.id, &causes, scan_error, &run.leftovers, edited.as_deref(), refusal,
            || super::changes::snapshot(ctx, &inputs, edited.as_deref()));
        if checked.is_err() && stop == Some(Stop::Bound) {
            return Err(bounded());
        }
        checked?;
    }
    let leftovers = read.outputs.into_iter()
        .filter(|name| ctx.evaluator.now(cjin_rows::STAT, name).hash != cjin_rows::ABSENT)
        .collect();
    if !built.is_empty() {
        let (_, members) = graph.get_or_insert_with(|| (cjin_rows::build_group(&case.runner), Vec::new()));
        members.extend(built);
        members.sort();
        members.dedup();
    }
    let mut startup = std::collections::BTreeSet::new();
    if graph.is_none() && !shared.is_empty() {
        let members: Vec<_> = read.rows.iter()
            .filter(|r| r.kind == cjin_rows::STAT && shared.contains(&ctx.evaluator.top().join(&r.name)))
            .cloned().collect();
        startup = members.iter().map(|r| (r.kind.clone(), r.name.clone())).collect();
        if !members.is_empty() {
            graph = Some((format!("{}:startup", case.runner), members));
        }
    }
    // A file the test opened while it ran stays a read even when it was also compiled in (ruling 69); only the startup
    // probes gathered into a group of their own leave the reads.
    rows.extend(read.rows.into_iter().filter(|r| !startup.contains(&(r.kind.clone(), r.name.clone()))));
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
            TestKind::Swift { .. } => false,
            TestKind::Pytest { .. } => {
                run.code == Some(4)
                    && (run.output.contains("ERROR: not found:") || run.output.contains("ERROR: file or directory not found:"))
            }
        };
        if missing {
            return Err(RunError::unknown(&case.id));
        }
    }
    Ok(TestRun { input_gap: 0, leftovers, outcome, why, output: run.output, duration_ms: run.wall.as_millis() as i64, rows, group })
}

/// Apple's toolchain dispatchers locate developer tools from their installed paths.
const IN_PLACE: &[&str] = &["cc", "c++", "clang", "clang++", "ld", "ld64", "xcrun", "ar"];

fn compiler_tool(unseen: &str) -> Option<&str> {
    let program = unseen.strip_suffix(" (Protected)")?;
    let name = std::path::Path::new(program).file_name()?.to_str()?;
    IN_PLACE.contains(&name).then_some(program)
}
