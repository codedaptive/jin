use super::{Command, Execution, Refused, Stop};
use cjin_cases::TestCase;
use cjin_rows::{session, Row, DECL, ENV};
use cjin_runner::{Ending, RunError, StopKind, TestRun};

pub fn execute(
    ctx: &Execution<'_>,
    case: &TestCase,
    started: std::time::SystemTime,
    command: Command,
    classify: impl FnOnce(super::TraceInputs<'_>) -> Result<(), String>,
    protected: &dyn Fn(&str),
    inputs_not_known: &dyn Fn(&str),
    faulted: &dyn Fn(&str),
) -> Result<TestRun, Box<Refused>> {
    let Command { program, tool_run, cases, ids, file, args, cwd, mut env, mut rows, mut graph, quiet, grace, mut untracked, rewrites } = command;
    rows.push(ctx.evaluator.now(DECL, "platform"));
    let keep = session::inherited(&ctx.config.caller_env, true);
    rows.extend(ctx.config.caller_env.iter().map(|var| ctx.evaluator.now(ENV, var)));
    if cfg!(target_os = "macos") && ctx.tools.is_some() && !env.iter().any(|(name, _)| name == "JIN_SYSTEM_TOOLS") {
        env.push(("JIN_SYSTEM_TOOLS".into(), [IN_PLACE, &["*"]].concat().join(":")));
    }
    let (limit, by_bound) = cjin_runner::test_limit(cases);
    super::refuse_launch::refuse_launch(&case.id, &rows)?;
    let quiet = quiet.filter(|_| cases > 1);
    let begun = std::time::Instant::now();
    let mut run = ctx.tracer.trace_quiet(&program, &args, &cwd, &keep, &env, limit + grace, quiet, ctx.tools);
    if let Some(met) = super::no_temp_folder::no_temp_folder(&run) {
        let mut error = RunError::from(Ending::Fatal(met.fault.error(&met.cause))).with_fault(Some(met));
        error.started = false;
        return Err(Box::new(Refused { error, inputs: Vec::new() }));
    }
    let (launched, line) = (program.to_string_lossy(), [&[program.to_string_lossy().into_owned()], args.as_slice()].concat().join(" "));
    let (fault, bound_hit) = super::unfinished_fault::unfinished_fault(
        &mut run, (!by_bound).then(|| begun + limit), cjin_runner::deadline(), cjin_runner::stop_requested_at(), &launched, &line,
    );
    let ended = super::ended_kind::ended_kind(&run, by_bound).or(bound_hit.then_some(StopKind::Bound));
    let stopped = (run.over_limit || run.told || bound_hit) && run.code.is_none();
    let cut = ended.filter(|_| stopped && (by_bound || run.told || bound_hit));
    let late = super::late_start::late_start(run.fault.as_ref(), cjin_runner::deadline(), &launched, &line);
    if let Some(stop) = late.as_ref().map(|_| ended.unwrap_or(cjin_runner::StopKind::Bound)).or(cut.filter(|_| cases < 2 || run.refused)) {
        let error = super::stop_error::stop_error(&case.id, limit, stop, cases, run.refused, late);
        return Err(Box::new(Refused { error, inputs: ctx.read_rows(&run).rows }));
    }
    let stop = match cut {
        Some(kind) => Some(Stop::Cut(kind)),
        None if run.quiet && run.code.is_none() => Some(Stop::Quiet),
        None => None,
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
    let interpreters = super::interpreters::interpreters(ctx, &run, program.as_ref(), tool_run, &mut causes);
    causes.sort_unstable();
    causes.dedup();
    let (outcome, why, reason) = super::verdict::verdict(case, &run, stopped, stop, limit, cases < 2);
    let missing = super::missing_test::missing_test(case, &run, &outcome);
    let lost = super::missing_file::missing_file(case, &file, &run, &outcome);
    ctx.evaluator.forget();
    let (mut shared, mut derived, mut built) = (std::collections::BTreeSet::new(), Vec::new(), Vec::new());
    let (mut changed, mut refusal, mut notes) = (None, None, Vec::new());
    let scans = classify(super::TraceInputs {
        code: run.code, stop, ended, named: &run.named, processes: &run.processes, created: &run.created,
        writes: &run.writes, reads: &mut run.reads, kinds: &mut run.kinds, shared: &mut shared,
        programs: &mut run.programs, rows: &mut derived, built: &mut built, changed: &mut changed, refusal: &mut refusal,
        inputs_not_known: &mut notes,
    });
    notes.extend(interpreters.iter().map(|image|
        super::interpreter_note::interpreter_note(image, &ids, &file, &ctx.config.feedback.per_case)));
    if !notes.is_empty() {
        built.extend(super::widest_cover::widest_cover(ctx));
    }
    let mut read = ctx.read_rows(&run);
    read.rows.extend(derived);
    let compiled = graph.iter().flat_map(|(_, rows)| rows);
    let mut inputs: Vec<Row> = rows.iter().chain(compiled).chain(&built).chain(&read.rows).cloned().collect();
    inputs.extend(read.untracked.iter().map(|file| ctx.evaluator.now(cjin_rows::WT, file)));
    let edited = changed.or_else(|| super::changes::edited(ctx, &inputs, &read.outputs, &run, started, rewrites.as_ref()));
    let scan_error = super::scan_error::scan_error(&run, scans);
    let (untraced, held) = super::check::observations(&case.id, &ids, &launched, &causes, scan_error, edited.as_deref(), refusal);
    if let Some(untraced) = untraced {
        faulted(&untraced);
    }
    for program in super::take_protected(&mut causes.into_iter().map(String::from).collect()).iter()
        .filter(|program| !interpreters.contains(std::path::Path::new(program))) {
        protected(program);
    }
    if let Some(error) = held.filter(|_| !stopped || stop.is_some()) {
        let error = cut.map_or(error, |stop| super::stop_error::stop_error(&case.id, limit, stop, cases, false, None));
        return Err(Box::new(Refused { error, inputs }));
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
    if let Some(file) = lost {
        return Err(Box::new(Refused { error: RunError::file_not_found(&case.id, &file), inputs }));
    }
    if missing {
        return Err(Box::new(Refused { error: RunError::gone(&case.id), inputs }));
    }
    for note in notes { inputs_not_known(&note); }
    untracked.extend(read.untracked);
    untracked.sort();
    untracked.dedup();
    Ok(TestRun { reason, fault, input_gap: 0, leftovers, outcome, why, output: run.output, duration_ms: run.wall.as_millis() as i64, rows, group, untracked })
}

const IN_PLACE: &[&str] = &["cc", "c++", "clang", "clang++", "ld", "ld64", "xcrun", "ar"];

fn compiler_tool(unseen: &str) -> Option<&str> {
    let program = unseen.strip_suffix(" (Protected)")?;
    let name = std::path::Path::new(program).file_name()?.to_str()?;
    IN_PLACE.contains(&name).then_some(program)
}

#[cfg(test)]
#[path = "execute_tests.rs"]
pub(crate) mod tests;
