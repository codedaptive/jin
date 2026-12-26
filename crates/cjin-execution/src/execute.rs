use super::{Command, Execution, Refused, Stop};
use cjin_cases::TestCase;
use cjin_rows::{session, Row, DECL, ENV};
use cjin_runner::{RunError, TestRun};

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
    let Command { program, tool_run, cases, ids, args, cwd, mut env, mut rows, mut graph, quiet, grace, mut untracked, rewrites } = command;
    rows.push(ctx.evaluator.now(DECL, "platform"));
    let keep = session::inherited(&ctx.config.caller_env, true);
    rows.extend(ctx.config.caller_env.iter().map(|var| ctx.evaluator.now(ENV, var)));
    if cfg!(target_os = "macos") && ctx.tools.is_some() && !env.iter().any(|(name, _)| name == "JIN_SYSTEM_TOOLS") {
        env.push(("JIN_SYSTEM_TOOLS".into(), [IN_PLACE, &["*"]].concat().join(":")));
    }
    let (limit, by_bound) = cjin_runner::test_limit(cases);
    let quiet = quiet.filter(|_| cases > 1);
    let mut run = ctx.tracer.trace_quiet(&program, &args, &cwd, &keep, &env, limit + grace, quiet, ctx.tools);
    let (told, refused) = (run.told, run.refused);
    let stopped = (run.over_limit || told) && run.code.is_none();
    let by_bound = by_bound || told;
    let bounded = || RunError::Bounded {
        message: super::verdict::bound_message(&case.id, limit, told, refused), kept: vec![None; cases.max(1)], fault: None,
    };
    if stopped && by_bound && cases < 2 {
        return Err(Box::new(Refused { error: bounded(), inputs: ctx.read_rows(&run).rows }));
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
    let interpreters = super::interpreters::interpreters(ctx, &run, &causes, program.as_ref(), tool_run);
    let (outcome, why, reason) = super::verdict::verdict(case, &run, stopped, stop, limit, cases < 2);
    let missing = super::missing_test::missing_test(case, &run, &outcome);
    let lost = super::missing_file::missing_file(case, &run, &outcome);
    ctx.evaluator.forget();
    let (mut shared, mut derived, mut built) = (std::collections::BTreeSet::new(), Vec::new(), Vec::new());
    let (mut changed, mut refusal, mut notes) = (None, None, Vec::new());
    let scans = classify(super::TraceInputs {
        code: run.code, stop, named: &run.named, processes: &run.processes, created: &run.created,
        writes: &run.writes, reads: &mut run.reads, kinds: &mut run.kinds, shared: &mut shared,
        programs: &mut run.programs, rows: &mut derived, built: &mut built, changed: &mut changed, refusal: &mut refusal,
        inputs_not_known: &mut notes,
    });
    notes.extend(interpreters.iter().map(|image|
        format!("{} (inputs not known): results cover every tracked file for {}", image.display(), ids.join(", "))));
    if !notes.is_empty() {
        built.extend(super::widest_cover::widest_cover(ctx));
    }
    let mut read = ctx.read_rows(&run);
    read.rows.extend(derived);
    let compiled = graph.iter().flat_map(|(_, rows)| rows);
    let mut inputs: Vec<Row> = rows.iter().chain(compiled).chain(&built).chain(&read.rows).cloned().collect();
    inputs.extend(read.untracked.iter().map(|file| ctx.evaluator.now(cjin_rows::WT, file)));
    let edited = changed.or_else(|| super::changes::edited(ctx, &inputs, &read.outputs, &run, started, rewrites.as_ref()));
    let scan_error = scans.err().map(|error| {
        if run.code.is_none() && !run.why.is_empty() {
            format!("{} before pytest could finish recording: {error}", run.why)
        } else {
            error
        }
    });
    if !stopped || stop.is_some() {
        let launched = program.to_string_lossy();
        let (untraced, held) =
            super::check::observations(&case.id, &launched, &causes, scan_error, edited.as_deref(), refusal);
        if let Some(untraced) = untraced {
            faulted(&untraced);
        }
        match held {
            Some(_) if stop == Some(Stop::Bound) => return Err(Box::new(Refused { error: bounded(), inputs })),
            Some(error) => return Err(Box::new(Refused { error, inputs })),
            None => {}
        }
        for program in super::take_protected(&mut causes.into_iter().map(String::from).collect()).iter()
            .filter(|program| !interpreters.contains(std::path::Path::new(program))) {
            protected(program);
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
    Ok(TestRun { reason, input_gap: 0, leftovers, outcome, why, output: run.output, duration_ms: run.wall.as_millis() as i64, rows, group, untracked })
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
