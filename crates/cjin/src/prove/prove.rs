//! `cjin prove`.

use super::feedback_of::{planned_feedback, ran_feedback};
use super::finish::alive;
use super::run_planned::run_planned;
use super::{plan, ProveArgs};
use crate::context::open_context;
use ccsrv_db::OpenMode;
use cjin_discovery::discover_all;
use cjin_evaluator::platform;
use cjin_feedback::tests_per_package;
use cjin_limits::{batch_message, fitting};
use cjin_plan::recheck_answers;
use cjin_report::finish::{changed_files, exit_code};
use cjin_report::Report;
use cjin_rows::RowSource;
use cjin_store::*;
use cjin_store_db::open_store;
use notify::Watcher;
use std::time::Instant;

/// Proves the worktree: discovers, plans, refuses what the rules refuse, runs what fits, and prints the report.
/// Returns the exit code.
pub(crate) fn prove(args: &ProveArgs) -> i32 {
    let started = Instant::now();
    let report = match prove_inner(args, started) {
        Ok(report) => report,
        Err(message) if message.starts_with("1:") => {
            Report { exit: 1, findings: vec![message[2..].into()], ..Report::default() }
        }
        Err(message) => {
            let (code, message) = match message.strip_prefix("4:") {
                Some(m) => (4, m.to_string()),
                None => (3, message),
            };
            if args.json {
                println!("{}", serde_json::json!({"exit": code, "refusal": message}));
            } else {
                eprintln!("cjin: {message}");
            }
            return code;
        }
    };
    println!("{}", if args.json { report.json() } else { report.text() });
    report.exit
}

fn prove_inner(args: &ProveArgs, started: Instant) -> Result<Report, String> {
    if !args.is_batch() || args.plan {
        return prove_once(args, started);
    }
    let ctx_repo = cjin_repo_git::open_repo(&std::env::current_dir().map_err(|e| format!("4:{e}"))?)?;
    let db = open_store(&ctx_repo.id, OpenMode::Write).map_err(|e| format!("4:{e}"))?;
    let kind = if args.record { "record" } else { "tool-changed" };
    let pid = std::process::id() as i64;
    db.claim_batch(kind, pid, &alive)?;
    let result = prove_once(args, started);
    db.release_batch(kind, pid)?;
    result
}

fn prove_once(args: &ProveArgs, started: Instant) -> Result<Report, String> {
    let ctx = open_context()?;
    let changes = cjin_evaluator::watch::Changes::new(&ctx.repo.top)?;
    let error = |e| format!("4:cannot watch {}: {e}", ctx.repo.top.display());
    let mut watch = notify::recommended_watcher(changes.clone()).map_err(error)?;
    watch.watch(&ctx.repo.top, notify::RecursiveMode::Recursive).map_err(error)?;
    let db = open_store(&ctx.repo.id, OpenMode::Write).map_err(|e| format!("4:{e}"))?;
    if !args.record && !db.is_recorded(&platform()).map_err(|e| format!("4:{e}"))? {
        return Err("This repository is not recorded on this machine. cjin prove --record.".into());
    }
    let events = || changes.take();
    let runners = crate::runners::Runners::new(&ctx, &events);
    let (tests, _relisted, ignored) = discover_all(
        &ctx.config.runners,
        &|kind| runners.select(kind),
        &|roots| runners.cargo.prebuild_cargo(roots),
        &|r| ctx.evaluator.current(r),
        &db,
    )?;
    let inventory = tests.len();
    let per_package = tests_per_package(&tests);
    let mut planned = plan(&|row| ctx.evaluator.current(row), &db, tests)?;
    let mut report = Report { inventory, answered: std::mem::take(&mut planned.answered), ..Report::default() };
    if let Some(message) = ignored {
        db.save_finding("ignored", "", &[], &message)?;
        report.findings.push(message);
    }
    let fit = fitting(&planned.estimate_ms);
    let batched = !args.is_batch() && fit < planned.to_run.len();
    if !args.json && !args.is_batch() && !planned.to_run.is_empty() && (!planned.environment_only || args.plan)
        && (batched || db.continuing_proof().map_err(|e| format!("4:{e}"))?)
    {
        if let Some(message) = batch_message(&planned.estimate_ms, &changed_files(&planned.to_run)) {
            println!("{message}");
        }
    }
    if args.plan {
        for (case, why) in &planned.to_run {
            println!("would run {} ({})", case.id, why.join(", "));
        }
        report.remaining = planned.to_run.len();
        report.feedback = planned_feedback(&runners.cargo, &ctx, &db, &planned.to_run, &per_package)?;
        return Ok(report);
    }
    if planned.environment_only && !args.is_batch() {
        report.exit = 3;
        report.refusal = Some(format!(
            "{} tests changed only outside the worktree (a tool or package). cjin prove --tool-changed --because \"<reason>\".",
            planned.to_run.len()
        ));
        return Ok(report);
    }
    let cases: Vec<_> = planned.to_run.iter().take(fit).cloned().collect();
    let roots: Vec<String> = cases
        .iter()
        .filter_map(|(c, _)| match &c.kind {
            cjin_cases::TestKind::Cargo { root, .. } => Some(root.clone()),
            _ => None,
        })
        .collect();
    runners.cargo.prebuild_cargo(&roots);
    let (ran, left, refusals) = run_planned(&runners, &ctx, &db, &cases, started)?;
    report.ran = ran;
    report.feedback = if batched {
        planned_feedback(&runners.cargo, &ctx, &db, &planned.to_run, &per_package)?
    } else {
        ran_feedback(&runners.cargo, &ctx, &db, &report.ran, &per_package)?
    };
    report.remaining = left + planned.to_run.len() - fit;
    ctx.evaluator.forget();
    recheck_answers(&|r| ctx.evaluator.current(r), &db, &mut report)?;
    report.exit = exit_code(&report, &refusals);
    if !refusals.is_empty() {
        report.refusal = Some(refusals.join(" "));
    }
    if args.record && report.remaining == 0 && refusals.is_empty() {
        db.set_recorded(&platform(), inventory as i64)?;
    }
    super::finish::save_invocation(&db, args, &report, refusals.len(), started)?;
    Ok(report)
}
