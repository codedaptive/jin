use super::compiler_tool::{compiler_tool, IN_PLACE};
use super::{Command, Execution, Refused, Stop};
use cjin_cases::TestCase;
use cjin_rows::{session, Row, DECL, ENV};
use cjin_runner::{MetFault, RunError, StopKind, TestRun};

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
    let Command { program, tool_run, cases, ids, file, args, cwd, mut env, mut rows, mut graph, grace, mut untracked, rewrites } = command;
    rows.push(ctx.evaluator.now(DECL, "platform"));
    let keep = session::inherited(&ctx.config.caller_env, true);
    rows.extend(ctx.config.caller_env.iter().map(|var| ctx.evaluator.now(ENV, var)));
    if cfg!(target_os = "macos") && ctx.tools.is_some() && !env.iter().any(|(name, _)| name == "JIN_SYSTEM_TOOLS") {
        env.push(("JIN_SYSTEM_TOOLS".into(), [IN_PLACE, &["*"]].concat().join(":")));
    }
    let (limit, by_bound) = cjin_runner::test_limit(cases);
    super::refuse_launch::refuse_launch(&case.id, &rows)?;
    let begun = std::time::Instant::now();
    let mut run = ctx.tracer.trace(&program, &args, &cwd, &keep, &env, limit + grace, ctx.tools);
    let ran = super::launched_run::launched_run(&run, started, begun, (std::time::SystemTime::now(), std::time::Instant::now()));
    if let Some(met) = super::no_temp_folder::no_temp_folder(&run) {
        return Err(super::not_started_fault::not_started_fault(met));
    }
    let not_started = run.fault.clone().filter(|_| run.code.is_none());
    if not_started.is_none() && !run.refused {
        ctx.permit.started();
    }
    let (launched, line) = (program.to_string_lossy(), [&[program.to_string_lossy().into_owned()], args.as_slice()].concat().join(" "));
    let (fault, bound_hit) = super::unfinished_fault::unfinished_fault(
        &mut run, (!by_bound).then(|| begun + limit), cjin_runner::deadline(), cjin_runner::stop_requested_at(), &launched, &line,
    );
    let ended = super::ended_kind::ended_kind(&run, by_bound).or(bound_hit.then_some(StopKind::Bound));
    let stopped = (run.over_limit || run.told || bound_hit) && run.code.is_none();
    let cut = ended.filter(|_| stopped && (by_bound || run.told || bound_hit));
    let late = super::late_start::late_start(not_started.as_ref(), cjin_runner::deadline(), &launched, &line);
    if let Some(start) = not_started.filter(|_| late.is_none() && !run.told) {
        return Err(super::not_started_fault::not_started_fault(MetFault::new(&launched, &line, &start.cause, &start.reason, start.met)));
    }
    if let Some(stop) = late.as_ref().map(|_| ended.unwrap_or(cjin_runner::StopKind::Bound)).or(cut.filter(|_| cases < 2 || run.refused)) {
        let error = super::stop_error::stop_error(&case.id, limit, stop, cases, run.refused, late);
        return Err(Box::new(Refused { error, inputs: ctx.read_rows(&run).rows, launched: Some(ran) }));
    }
    let stop = cut.map(Stop::Cut);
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
        code: run.code, stop, ended, output: &run.output, named: &run.named, processes: &run.processes, created: &run.created,
        writes: &run.writes, reads: &mut run.reads, failed_reads: &mut run.unresolved, kinds: &mut run.kinds, shared: &mut shared,
        programs: &mut run.programs, rows: &mut derived, built: &mut built, changed: &mut changed, refusal: &mut refusal,
        inputs_not_known: &mut notes,
    });
    run.unresolved.retain(|path| run.reads.contains(path));
    let unknown_bases = causes.iter().filter_map(|entry| entry.strip_suffix(" (UnknownBase)").map(std::path::Path::new));
    notes.extend(interpreters.iter().map(|image| image.as_path()).chain(unknown_bases).map(|image|
        super::interpreter_note::interpreter_note(image, &ids, &file, &ctx.config.feedback.per_case)));
    if !notes.is_empty() {
        built.extend(super::widest_cover::widest_cover(ctx).map_err(|fault| super::cover_fault::cover_fault(fault, Some(ran.clone())))?);
    }
    let mut read = ctx.read_rows(&run);
    read.rows.extend(derived);
    let compiled = graph.iter().flat_map(|(_, rows)| rows);
    let mut inputs: Vec<Row> = rows.iter().chain(compiled).chain(&built).chain(&read.rows).cloned().collect();
    inputs.extend(read.untracked.iter().map(|file| ctx.evaluator.now(cjin_rows::WT, file)));
    let (edit, mark) = super::changes::edited(ctx, &inputs, &read.outputs, &run, started, begun, rewrites.as_ref());
    let unkept = changed.map(cjin_runner::Unkept::Changed).or(edit);
    let refusal = refusal.or_else(|| mark.as_ref().map(|met| met.cause.clone()));
    let scan_error = super::scan_error::scan_error(&run, scans);
    let (untraced, held) = super::check::observations(&case.id, &ids, &launched, &causes, scan_error, unkept, refusal);
    if let Some(untraced) = untraced {
        faulted(&untraced);
    }
    for program in super::take_protected(&mut causes.into_iter().map(String::from).collect()).iter()
        .filter(|program| !interpreters.contains(std::path::Path::new(program))) {
        protected(program);
    }
    if let Some(error) = held.filter(|_| mark.is_some() || !stopped || stop.is_some()) {
        let error = super::held_error::held_error(&case.id, limit, cases, error, cut, fault, mark);
        return Err(Box::new(Refused { error, inputs, launched: Some(ran) }));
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
            graph = Some((format!("startup:{}", case.runner), members));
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
        return Err(Box::new(Refused { error: RunError::file_not_found(&case.id, &file), inputs, launched: Some(ran) }));
    }
    if missing {
        return Err(Box::new(Refused { error: RunError::gone(&case.id), inputs, launched: Some(ran) }));
    }
    for note in notes { inputs_not_known(&note); }
    untracked.extend(read.untracked);
    untracked.sort();
    untracked.dedup();
    Ok(TestRun {
        reason, fault, input_gap: 0, leftovers, outcome, why, output: run.output,
        duration_ms: i64::try_from(run.wall.as_millis()).ok(), file_duration_ms: None, rows, group, untracked, ..ran
    })
}

#[cfg(test)]
#[path = "execute_tests.rs"]
pub(crate) mod tests;
