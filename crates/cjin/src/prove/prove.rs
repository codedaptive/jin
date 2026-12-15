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
use cjin_limits::{TEST_DEADLINE, WALL};
use cjin_plan::recheck_answers;
use cjin_report::{finish::exit_code, Report};
use cjin_rows::RowSource;
use cjin_store::*;
use cjin_store_db::open_store;
use notify::Watcher;
use std::time::Instant;
/// Prove the worktree, print the report and return its exit code.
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
    if claim { db.claim_batch(kind, pid, &alive)?; }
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
    let jobs = super::jobs::jobs(args.record)?;
    let changes = cjin_evaluator::watch::Changes::new(&ctx.repo.top)?;
    let error = |e| format!("4:cannot watch {}: {e}", ctx.repo.top.display());
    let mut watch = notify::recommended_watcher(changes.clone()).map_err(error)?;
    watch.watch(&ctx.repo.top, notify::RecursiveMode::Recursive).map_err(error)?;
    if !args.record && !db.is_recorded(&platform()).map_err(|e| format!("4:{e}"))? {
        if !db.registrations_index()?.is_empty() {
            return Err("3:Recording is incomplete on this machine. Resume with ccjin prove --record.".into());
        }
        return Err("3:This repository is not recorded on this machine. ccjin prove --record.".into());
    }
    let events = |started| changes.since(started);
    let mut runners = crate::runners::Runners::new(ctx, db, &events);
    let (tests, _, ignored, refused) = discover_all(
        &ctx.config.runners, &|kind| runners.select(kind), &|roots| runners.cargo.prebuild_cargo(roots),
        &|r| ctx.evaluator.current(r), db,
    )?;
    if !refused.messages.is_empty() {
        batch.tracer_fault = refused.tracer_fault;
        batch.refused += refused.messages.len();
        report.refusal = Some(refused.messages.join("\n"));
    }
    let gone = !refused.findings.is_empty();
    report.findings.extend(refused.findings);
    report.pending = refused.pending;
    report.inventory = tests.len() + report.pending.len();
    let per_package = tests_per_package(&tests);
    let mut planned = plan(&|row| ctx.evaluator.current(row), db, tests)?;
    report.findings.extend(planned.upgrade_notice());
    report.answered = std::mem::take(&mut planned.answered);
    let listings = report.pending.len();
    report.pending.append(&mut planned.held);
    let blocked = report.pending.len();
    report.remaining = planned.to_run.len() + blocked;
    if !args.plan && !planned.retired.is_empty() {
        db.clear_pending(&planned.retired.iter().map(String::as_str).collect::<Vec<_>>())?;
    }
    if let Some(message) = ignored {
        db.save_finding("ignored", "", &[], &message)?;
        report.findings.push(message);
    }
    let fit = super::jobs::prefix(batch, &runners.cargo, ctx, &mut planned, args.record, jobs)?;
    let batched = fit < planned.to_run.len();
    super::finish::announce(args, report, || db.continuing_proof(), &planned, batched)?;
    if args.plan {
        runners.cargo.finish_builds();
        if !args.json {
            for (case, why) in &planned.to_run {
                println!("would run {} ({})", case.id, why.join(", "));
            }
        }
        report.feedback = planned_feedback(&runners.cargo, ctx, db, &planned.to_run, &per_package)?;
        report.pending.extend(planned.to_run);
        if report.refusal.is_some() || gone {
            report.exit = if report.refusal.is_none() { 1 } else { exit_code(report, batch.tracer_fault) };
        }
        return Ok(());
    }
    if !args.is_batch() {
        if let Some(message) = planned.environment_refusal() {
            let refusal = report.refusal.get_or_insert_with(String::new);
            if !refusal.is_empty() { refusal.push('\n'); }
            refusal.push_str(&message);
            report.exit = exit_code(report, batch.tracer_fault);
            report.pending.extend(planned.to_run);
            return Ok(());
        }
    }
    let cases = &planned.to_run[..fit];
    batch.exclusive = runners.cargo.prebuild_selected(cases, jobs)?;
    let result = batch.run(db, &platform(), cases, report, jobs, || started.elapsed() + TEST_DEADLINE <= WALL, |unit| {
        let case = unit[0];
        let config = ctx.config.runner(&case.runner).ok_or_else(|| format!("no runner {}", case.runner))?;
        runners.select(&config.kind).run_file(unit)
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
    ctx.evaluator.refresh_python();
    ctx.evaluator.forget();
    if let Err(error) = recheck_answers(&|r| ctx.evaluator.current(r), db, report) {
        match (&mut report.refusal, error.strip_prefix("3:")) {
            (Some(local), Some(change)) => local.push_str(&format!("\n{change}")),
            _ => return Err(error),
        }
    }
    if blocked > listings && report.remaining == blocked {
        let held = report.pending[listings..].iter().flat_map(|(_, why)| why.iter().cloned());
        report.refusal = Some(report.refusal.take().into_iter().chain(held).collect::<Vec<_>>().join("\n"));
    }
    report.exit = if gone && report.refusal.is_none() { 1 } else { exit_code(report, batch.tracer_fault) };
    if args.record && report.remaining == 0 && report.refusal.is_none() && !gone {
        db.set_recorded(&platform(), report.inventory as i64)?;
    }
    super::finish::save_invocation(db, args, report, batch.refused, started)
}
