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
    let Command { program, tests, cases, args, cwd, mut env, mut rows, mut graph, quiet, grace, mut untracked } = command;
    rows.push(ctx.evaluator.now(DECL, "platform"));
    let keep = session::inherited(&ctx.config.caller_env, true);
    for var in &ctx.config.caller_env {
        rows.push(ctx.evaluator.now(ENV, var));
    }
    let mut early_notes = Vec::new();
    if cfg!(target_os = "macos") {
        env.retain(|(name, _)| name != "JIN_SYSTEM_TOOLS" && name != "JIN_BUILT");
        env.push(("JIN_SYSTEM_TOOLS".into(), "*".into()));
        match super::built_folders::built_folders(
            ctx.evaluator.top(), ctx.state, &env, &|key| std::env::var_os(key),
        ) {
            Ok(folders) => env.push(("JIN_BUILT".into(), folders)),
            Err(folder) => early_notes.push(format!(
                "{} (inputs not known: JIN_BUILT cannot hold this folder): results cover every tracked file for {}",
                folder.display(), tests.join(", "),
            )),
        }
    }
    let (limit, by_bound) = cjin_runner::test_limit(cases);
    let quiet = quiet.filter(|_| cases > 1);
    let mut run = ctx.tracer.trace_quiet(&program, &args, &cwd, &keep, &env, limit + grace, quiet);
    ctx.register_utilities(&mut run, &mut rows);
    let (causes, untraced) = unseen::unseen(
        ctx, &run.unseen, &run.created, &mut rows, &case.runner, &tests,
        matches!(&case.kind, cjin_cases::TestKind::Cargo { kind, .. } if kind == "doc"), &mut early_notes,
    );
    if let Some(line) = &untraced { faulted(line); }
    let told = run.told;
    let stopped = (run.over_limit || told) && run.code.is_none();
    let by_bound = by_bound || told;
    let bounded = || RunError::Bounded {
        message: super::verdict::bound_message(&case.id, limit, told), kept: vec![None; cases.max(1)],
    };
    if stopped && by_bound && cases < 2 {
        return Err(Box::new(Refused { error: bounded(), inputs: ctx.read_rows(&run).rows, output: run.output, changed: Vec::new() }));
    }
    let stop = match () {
        _ if stopped && by_bound => Some(Stop::Bound),
        _ if run.quiet && run.code.is_none() => Some(Stop::Quiet),
        _ => None,
    };
    let (outcome, why, reason) = super::verdict::verdict(case, &run, stopped, stop, limit);
    let missing = super::missing_test::missing_test(case, &run, &outcome);
    ctx.evaluator.forget();
    let mut shared = std::collections::BTreeSet::new();
    let mut derived = Vec::new();
    let mut built = Vec::new();
    let (mut changed, mut refusal, mut notes) = (None, None, Vec::new());
    let scans = classify(super::TraceInputs {
        code: run.code, stop, named: &run.named, processes: &run.processes, unseen: &run.unseen, created: &run.created,
        writes: &run.writes, reads: &mut run.reads, kinds: &mut run.kinds, shared: &mut shared,
        rows: &mut derived, built: &mut built, changed: &mut changed, refusal: &mut refusal,
        inputs_not_known: &mut notes,
    });
    notes.extend(early_notes);
    if !notes.is_empty() || untraced.is_some() {
        built.extend(super::widest_cover::widest_cover(ctx));
    }
    let mut read = ctx.read_rows(&run);
    read.rows.extend(derived);
    let compiled = graph.iter().flat_map(|(_, rows)| rows);
    let mut inputs: Vec<Row> = rows.iter().chain(compiled).chain(&built).chain(&read.rows).cloned().collect();
    inputs.extend(read.untracked.iter().map(|file| ctx.evaluator.now(cjin_rows::WT, file)));
    let mut changed: Vec<_> = changed.into_iter().collect();
    for name in super::changes::edited(ctx, &inputs, &read.outputs, &run, started) {
        if !changed.contains(&name) { changed.push(name); }
    }
    let scan_error = scans.err().map(|error| {
        if run.code.is_none() && !run.why.is_empty() {
            format!("{} before pytest could finish recording: {error}", run.why)
        } else {
            error
        }
    });
    if !stopped || stop.is_some() {
        let checked = super::check::observations(&case.id, &causes, scan_error, changed.first().map(String::as_str), refusal);
        if checked.is_err() && stop == Some(Stop::Bound) {
            return Err(Box::new(Refused { error: bounded(), inputs, changed, output: run.output }));
        }
        match checked {
            Ok(Some(fault)) => faulted(&fault),
            Ok(None) => {}
            Err(error) => return Err(Box::new(Refused { error, inputs, changed, output: run.output })),
        }
        for program in super::take_protected(&mut causes.into_iter().map(String::from).collect()) {
            protected(&program);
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
    if missing {
        return Err(Box::new(Refused { error: RunError::gone(&case.id), inputs, changed: Vec::new(), output: run.output }));
    }
    for note in notes { inputs_not_known(&note); }
    untracked.extend(read.untracked);
    untracked.sort();
    untracked.dedup();
    Ok(TestRun { reason, input_gap: 0, leftovers, outcome, why, output: run.output, duration_ms: run.wall.as_millis() as i64, rows, group, untracked })
}

const IN_PLACE: &[&str] = &["cc", "c++", "clang", "clang++", "ld", "ld64", "xcrun", "ar"];

#[path = "unseen.rs"]
mod unseen;

#[cfg(test)]
#[path = "execute_tests.rs"]
pub(crate) mod tests;
