//! `cjin prove`.

use super::limits::{fitting, MAX_ESTIMATE_MS, MAX_TESTS};
use super::report::Report;
use super::run_planned::run_planned;
use super::feedback_of::{planned_feedback, ran_feedback, tests_per_package};
use super::{plan, ProveArgs};
use crate::context::open_context;
use crate::discover::discover_all;
use crate::repo::platform;
use crate::store::{is_recorded, open_store, save_invocation, set_recorded, Invocation};
use ccsrv_db::OpenMode;
use std::time::Instant;

/// Proves the worktree: discovers, plans, refuses what the rules refuse, runs what fits, and prints the report.
/// Returns the exit code.
pub fn prove(args: &ProveArgs) -> i32 {
    let started = Instant::now();
    match prove_inner(args, started) {
        Ok(report) => {
            println!("{}", if args.json { report.json() } else { report.text() });
            report.exit
        }
        Err(message) => {
            let (code, message) = match message.strip_prefix("4:") { Some(m) => (4, m.to_string()), None => (3, message) };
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
    let ctx_repo = crate::repo::open_repo(&std::env::current_dir().map_err(|e| format!("4:{e}"))?)?;
    let db = open_store(&ctx_repo.id, OpenMode::Write).map_err(|e| format!("4:{e}"))?;
    let kind = if args.record { "record" } else { "tool-changed" };
    crate::store::claim_batch(&db, kind)?;
    let result = prove_once(args, started);
    crate::store::release_batch(&db, kind)?;
    result
}

fn prove_once(args: &ProveArgs, started: Instant) -> Result<Report, String> {
    let mut ctx = open_context()?;
    ctx.watch = Some(crate::watch::Watch::start(&ctx.repo.top)?);
    let ctx = ctx;
    let db = open_store(&ctx.repo.id, OpenMode::Write).map_err(|e| format!("4:{e}"))?;
    if !args.record && !is_recorded(&db, &platform()).map_err(|e| format!("4:{e}"))? {
        return Err("This repository is not recorded on this machine. cjin prove --record.".into());
    }
    let (tests, _relisted) = discover_all(&ctx, &db)?;
    let inventory = tests.len();
    let per_package = tests_per_package(&tests);
    let mut planned = plan(&ctx, &db, tests)?;
    let mut report = Report { exit: 0, inventory, answered: std::mem::take(&mut planned.answered), ran: Vec::new(), remaining: 0, refusal: None, findings: Vec::new(), feedback: Vec::new() };
    if args.plan {
        for (case, why) in &planned.to_run {
            println!("would run {} ({})", case.id, why.join(", "));
        }
        report.remaining = planned.to_run.len();
        report.feedback = planned_feedback(&ctx, &db, &planned.to_run, &per_package)?;
        return Ok(report);
    }
    if planned.environment_only && !args.is_batch() {
        report.exit = 3;
        report.refusal = Some(format!("{} tests changed only outside the worktree (a tool or package). cjin prove --tool-changed --because \"<reason>\".", planned.to_run.len()));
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
            crate::discover::TestKind::Cargo { root, .. } => Some(root.clone()),
            _ => None,
        })
        .collect();
    crate::discover::prebuild_cargo(&ctx, &roots);
    let (ran, left, refusals) = run_planned(&ctx, &db, &cases, started)?;
    report.ran = ran;
    report.feedback = if batched { planned_feedback(&ctx, &db, &planned.to_run, &per_package)? } else { ran_feedback(&ctx, &db, &report.ran, &per_package)? };
    report.remaining = left + planned.to_run.len() - fit;
    recheck_answers(&ctx, &db, &mut report)?;
    report.exit = exit_code(&report, &refusals);
    if !refusals.is_empty() {
        report.refusal = Some(refusals.join(" "));
    }
    if args.record && report.remaining == 0 && refusals.is_empty() {
        set_recorded(&db, &platform(), inventory as i64)?;
    }
    let kind = if args.record { "record" } else if args.tool_changed { "tool-changed" } else { "prove" };
    let call = Invocation { caller: "cjin", kind, reason: args.because.as_deref().unwrap_or(""), picked: inventory as i64, answered: report.answered.len() as i64, ran: report.ran.len() as i64, refused: refusals.len() as i64, seconds: started.elapsed().as_secs() as i64 };
    save_invocation(&db, &call)?;
    Ok(report)
}

/// Before success, matches every test it answered or ran again, reading the tree afresh and the outcomes in a
/// fresh read: a file edited during the `prove` refuses it, and a failure or dispute another process recorded
/// meanwhile under a matching registration is seen.
fn recheck_answers(ctx: &crate::context::Context, db: &ccsrv_db::Db, report: &mut Report) -> Result<(), String> {
    ctx.evaluator.forget();
    let answered: Vec<_> = report.answered.iter().map(|(c, _)| c.clone()).collect();
    let ran: Vec<_> = report.ran.iter().map(|r| r.case.clone()).collect();
    let fresh = plan(ctx, db, answered.iter().chain(ran.iter()).cloned().collect())?;
    if let Some((case, why)) = fresh.to_run.first() {
        return Err(format!("{} changed while this prove ran ({} no longer matches). Prove again when nothing is editing the tree.", why.join(", "), case.id));
    }
    let ids: std::collections::BTreeSet<&String> = answered.iter().map(|c| &c.id).collect();
    report.answered = fresh.answered.into_iter().filter(|(c, _)| ids.contains(&c.id)).collect();
    Ok(())
}

fn exit_code(report: &Report, refusals: &[String]) -> i32 {
    // Work left comes first, so a failure in an early batch does not stop the batches; the last batch reports it.
    let bad = report.ran.iter().any(|r| r.outcome != "pass") || report.answered.iter().any(|(_, a)| a.outcome != "pass");
    if report.remaining > 0 && refusals.is_empty() { 5 } else if bad { 1 } else if !refusals.is_empty() { 3 } else { 0 }
}

/// Each changed file and how many planned tests read it, most first.
fn changed_files(to_run: &[(crate::discover::TestCase, Vec<String>)]) -> String {
    let mut counts: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    for (_, why) in to_run {
        for file in why {
            *counts.entry(file).or_default() += 1;
        }
    }
    let mut list: Vec<_> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1));
    list.iter().take(10).map(|(f, n)| format!("{f} ({n})")).collect::<Vec<_>>().join(", ")
}
