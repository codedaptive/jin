//! `cjin prove`.

use super::feedback_of::{planned_feedback, ran_feedback};
use super::finish::alive;
use super::{plan, ProveArgs};
use crate::context::open_context;
use ccsrv_db::OpenMode;
use cjin_discovery::discover_all;
use cjin_evaluator::platform;
use cjin_batch::Batch;
use cjin_feedback::tests_per_package;
use cjin_limits::{batch_message, batch_totals, fitting, TEST_DEADLINE, WALL};
use cjin_plan::recheck_answers;
use cjin_report::finish::{changed_files, exit_code, file_counts};
use cjin_report::Report;
use cjin_rows::RowSource;
use cjin_store::*;
use cjin_store_db::open_store;
use notify::Watcher;
use std::time::Instant;

/// Proves the worktree: discovers, plans, refuses what the rules refuse, runs what fits, and prints the report.
/// Returns the exit code.
pub(crate) fn prove(args: &ProveArgs) -> i32 {
    let mut report = Report::default();
    if let Err(message) = prove_inner(args, Instant::now(), &mut report) {
        return crate::verbs::problem(report, &message, args.json, true);
    }
    println!("{}", if args.json { report.json() } else { report.text() });
    report.exit
}

fn prove_inner(args: &ProveArgs, started: Instant, report: &mut Report) -> Result<(), String> {
    let ctx = open_context()?;
    let db = open_store(&ctx.state_folder, &ctx.repo.id, OpenMode::Write).map_err(|e| format!("4:{e}"))?;
    let kind = if args.record { "record" } else { "tool-changed" };
    let pid = std::process::id() as i64;
    let claim = args.is_batch() && !args.plan;
    if claim {
        db.claim_batch(kind, pid, &alive)?;
    }
    let mut batch = Batch::default();
    let result = prove_once(args, started, report, &ctx, &db, &mut batch);
    let history = if args.plan { Ok(()) } else { super::finish::repeats(&db, &batch.faults, report) };
    let release = if claim { db.release_batch(kind, pid) } else { Ok(()) };
    result.and(history).and(release)
}

fn prove_once(
    args: &ProveArgs, started: Instant, report: &mut Report, ctx: &crate::context::Context,
    db: &cjin_store_db::Database, batch: &mut Batch,
) -> Result<(), String> {
    let changes = cjin_evaluator::watch::Changes::new(&ctx.repo.top)?;
    let error = |e| format!("4:cannot watch {}: {e}", ctx.repo.top.display());
    let mut watch = notify::recommended_watcher(changes.clone()).map_err(error)?;
    watch.watch(&ctx.repo.top, notify::RecursiveMode::Recursive).map_err(error)?;
    if !args.record && !db.is_recorded(&platform()).map_err(|e| format!("4:{e}"))? {
        return Err("3:This repository is not recorded on this machine. ccjin prove --record.".into());
    }
    let events = || changes.take();
    let mut runners = crate::runners::Runners::new(ctx, db, &events);
    let (tests, _relisted, ignored) = discover_all(
        &ctx.config.runners,
        &|kind| runners.select(kind),
        &|roots| runners.cargo.prebuild_cargo(roots),
        &|r| ctx.evaluator.current(r),
        db,
    )?;
    report.inventory = tests.len();
    let per_package = tests_per_package(&tests);
    let mut planned = plan(&|row| ctx.evaluator.current(row), db, tests)?;
    report.answered = std::mem::take(&mut planned.answered);
    report.pending = std::mem::take(&mut planned.held);
    let held = report.pending.len();
    report.remaining = planned.to_run.len() + held;
    if !args.plan && !planned.retired.is_empty() {
        db.clear_pending(&planned.retired.iter().map(String::as_str).collect::<Vec<_>>())?;
    }
    if let Some(message) = ignored {
        db.save_finding("ignored", "", &[], &message)?;
        report.findings.push(message);
    }
    let fit = fitting(&planned.estimate_ms);
    let batched = fit < planned.to_run.len();
    let announce = !args.is_batch()
        && !planned.to_run.is_empty()
        && (!planned.environment_only || args.plan)
        && (batched || db.continuing_proof().map_err(|e| format!("4:{e}"))?);
    if args.json && (announce || (args.is_batch() && batched)) {
        let (minutes, count) = batch_totals(&planned.estimate_ms);
        report.batches = Some(cjin_report::Batches { tests: planned.to_run.len(), minutes, count, files: file_counts(&planned.to_run) });
    } else if !args.json && announce {
        let changed = changed_files(&file_counts(&planned.to_run));
        if let Some(message) = batch_message(&planned.estimate_ms, &changed) {
            println!("{message}");
        }
    }
    if args.plan {
        runners.cargo.finish_builds();
        if !args.json {
            for (case, why) in &planned.to_run {
                println!("would run {} ({})", case.id, why.join(", "));
            }
        }
        report.feedback = planned_feedback(&runners.cargo, ctx, db, &planned.to_run, &per_package)?;
        report.pending.extend(planned.to_run);
        return Ok(());
    }
    if !args.is_batch() {
        if let Some(message) = planned.environment_refusal() {
            report.exit = 3;
            report.refusal = Some(message);
            report.pending.extend(planned.to_run);
            return Ok(());
        }
    }
    let cases = &planned.to_run[..fit];
    runners.cargo.prebuild_selected(cases)?;
    let result = batch.run(db, &platform(), cases, report, || started.elapsed() + TEST_DEADLINE <= WALL, |case| {
        let config = ctx.config.runner(&case.runner).ok_or_else(|| format!("no runner {}", case.runner))?;
        runners.select(&config.kind).run(case)
    });
    runners.cargo.finish_builds();
    report.pending.extend_from_slice(&planned.to_run[fit..]);
    report.remaining = report.pending.len();
    result?;
    report.feedback = if batched && !args.is_batch() {
        planned_feedback(&runners.cargo, ctx, db, &planned.to_run, &per_package)?
    } else {
        ran_feedback(&runners.cargo, ctx, db, &report.ran, &batch.imports, &per_package)?
    };
    ctx.evaluator.forget();
    if let Err(error) = recheck_answers(&|r| ctx.evaluator.current(r), db, report) {
        match (&mut report.refusal, error.strip_prefix("3:")) {
            (Some(local), Some(change)) => local.push_str(&format!("\n{change}")),
            _ => return Err(error),
        }
    }
    if held > 0 && report.remaining == held {
        report.refusal = Some(report.pending.iter().flat_map(|(_, why)| why.iter().cloned()).collect::<Vec<_>>().join("\n"));
    }
    report.exit = exit_code(report, batch.tracer_fault);
    if args.record && report.remaining == 0 {
        db.set_recorded(&platform(), report.inventory as i64)?;
    }
    super::finish::save_invocation(db, args, report, batch.refused, started)
}
