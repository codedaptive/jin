//! `cjin prove`.

use super::feedback_of::{planned_feedback, ran_feedback};
use super::finish::{alive, changed_files, exit_code, recheck_answers};
use super::run_planned::run_planned;
use super::{plan, ProveArgs};
use crate::context::open_context;
use ccsrv_db::OpenMode;
use cjin_discovery::discover_all;
use cjin_execution::platform;
use cjin_feedback::tests_per_package;
use cjin_limits::{fitting, MAX_ESTIMATE_MS, MAX_TESTS};
use cjin_report::Report;
use cjin_store::*;
use cjin_store_db::open_store;
use std::time::Instant;

/// Proves the worktree: discovers, plans, refuses what the rules refuse, runs what fits, and prints the report.
/// Returns the exit code.
pub(crate) fn prove(args: &ProveArgs) -> i32 {
    let started = Instant::now();
    match prove_inner(args, started) {
        Ok(report) => {
            println!("{}", if args.json { report.json() } else { report.text() });
            report.exit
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
            code
        }
    }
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
    let mut ctx = open_context()?;
    ctx.watch = Some(cjin_execution::Watch::start(&ctx.repo.top)?);
    let db = open_store(&ctx.repo.id, OpenMode::Write).map_err(|e| format!("4:{e}"))?;
    if !args.record && !db.is_recorded(&platform()).map_err(|e| format!("4:{e}"))? {
        return Err("This repository is not recorded on this machine. cjin prove --record.".into());
    }
    let runners = crate::runners::Runners::new(&ctx);
    let (tests, _relisted) = discover_all(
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
    let fit = fitting(&planned.estimate_ms);
    // A change over the limits runs in batches (spec section 9): this invocation runs the first batch of the
    // selection, computed afresh, and says how big the change is and why.
    let batched = fit < planned.to_run.len() && !args.is_batch();
    if batched {
        let minutes = planned.estimate_ms.iter().sum::<i64>() as f64 / 60000.0;
        let batches = planned.to_run.len().div_ceil(MAX_TESTS.max(fit.max(1)));
        println!("This change needs {} tests, about {minutes:.1} min, in {batches} batches of at most {MAX_TESTS} tests and {} min: {}.", planned.to_run.len(), MAX_ESTIMATE_MS / 60000, changed_files(&planned.to_run));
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
    recheck_answers(&ctx, &db, &mut report)?;
    report.exit = exit_code(&report, &refusals);
    if !refusals.is_empty() {
        report.refusal = Some(refusals.join(" "));
    }
    if args.record && report.remaining == 0 && refusals.is_empty() {
        db.set_recorded(&platform(), inventory as i64)?;
    }
    let kind = if args.record {
        "record"
    } else if args.tool_changed {
        "tool-changed"
    } else {
        "prove"
    };
    let call = Invocation {
        caller: "cjin",
        kind,
        reason: args.because.as_deref().unwrap_or(""),
        picked: inventory as i64,
        answered: report.answered.len() as i64,
        ran: report.ran.len() as i64,
        refused: refusals.len() as i64,
        seconds: started.elapsed().as_secs() as i64,
    };
    db.save_invocation(&call)?;
    Ok(report)
}
