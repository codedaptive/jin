use super::compiler_tool::{compiler_tool, IN_PLACE};
use super::{Command, Execution, Refused, Stop};
use cjin_cases::{TestCase, TestKind};
use cjin_rows::{session, Row, DECL, ENV};
use cjin_runner::{RunError, TestRun};

pub fn execute(
    ctx: &Execution<'_>,
    case: &TestCase,
    started: std::time::SystemTime,
    command: Command,
    classify: impl FnOnce(super::TraceInputs<'_>) -> Result<(), String>,
    protected: &dyn Fn(&str),
    untraced: &dyn Fn(&str),
) -> Result<TestRun, Box<Refused>> {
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
    let told = stopped && cjin_runner::stop_requested();
    let interrupted = told || (stopped && by_bound);
    let message = || if told { cjin_runner::told_to_stop(&case.id) } else { cjin_runner::stopped_at_bound(&case.id, limit) };
    let bounded = || RunError::Bounded { message: message(), kept: vec![None; cases.max(1)] };
    if interrupted && quiet.is_none() {
        return Err(Box::new(Refused { error: bounded(), inputs: ctx.read_rows(&run).rows }));
    }
    let stop = match () {
        _ if told => Some(Stop::Signal),
        _ if interrupted => Some(Stop::Bound),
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
            None => causes.push(entry.clone()),
        }
    }
    causes.sort_unstable();
    causes.dedup();
    if let Some(error) = super::startup_error(&case.id, &run.unseen) {
        return Err(Box::new(Refused { error: RunError::Fatal(error), inputs: Vec::new() }));
    }
    let (outcome, why, reason) = super::verdict::verdict(case, &run, stopped, stop, limit);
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
        let checked = super::check::observations(&case.id, scan_error, &run.leftovers, edited.as_deref(), refusal,
            || super::changes::snapshot(ctx, &inputs, edited.as_deref()));
        if checked.is_err() && interrupted {
            return Err(Box::new(Refused { error: bounded(), inputs }));
        }
        if let Err(error) = checked {
            return Err(Box::new(Refused { error, inputs }));
        }
        for program in super::take_protected(&mut causes) {
            protected(&program);
        }
        for entry in causes {
            untraced(&entry);
        }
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
            TestKind::Pytest { .. } => match run.code {
                Some(4) => run.output.contains("ERROR: not found:") || run.output.contains("ERROR: file or directory not found:"),
                Some(5) => run.output.lines().rev().find(|l| l.contains(" in "))
                    .is_some_and(|l| l.contains(" deselected") && !l.contains("skipped") && !l.contains("error")),
                _ => false,
            },
        };
        if missing {
            return Err(Box::new(Refused { error: RunError::unknown(&case.id), inputs }));
        }
    }
    Ok(TestRun { reason, input_gap: 0, leftovers, outcome, why, output: run.output, duration_ms: run.wall.as_millis() as i64, rows, group })
}

#[cfg(test)]
#[path = "execute_tests.rs"]
mod tests;
