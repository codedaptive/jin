use super::feedback_of::ran_feedback;
use super::bound::Bound;
use super::ProveArgs;
use crate::context::{load_config, open_context_with, package_roots, Context};
use crate::missing_reads::MissingReads;
use crate::store_call::StoreCall;
use crate::tool_fault::tool_fault;
use crate::with_store::with_store;
use ccsrv_db::OpenMode;
use cjin_evaluator::platform;
use cjin_feedback::tests_per_package;
use cjin_procedure::{Ask, World};
use cjin_report::Report;
use cjin_repo_git::{open_repo, Git};
use cjin_store::{Store, Unusable};
use cjin_ting_cli::CliTing;
use notify::Watcher;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

pub(crate) fn prove(args: &ProveArgs) -> i32 {
    let mut report = Report::default();
    let started = *crate::STARTED.get_or_init(Instant::now);
    if let Some(within) = args.within {
        cjin_runner::bound_invocation(started + within);
    }
    let bound = Bound::new(args.within, started);
    if let Err(message) = prove_inner(args, &bound, &mut report) {
        let past = cjin_runner::deadline().is_some_and(|end| Instant::now() >= end);
        match super::bound_cut::bound_cut(message, past, bound.first.get().is_some()) {
            Ok(cause) => super::work_left::work_left(&mut report, cause, args),
            Err(message) => return crate::verbs::problem(report, &message, args.json, true),
        }
    }
    crate::answer::answer(&format!("{}\n", if args.json { report.json() } else { report.text() }), report.exit)
}

fn prove_inner(args: &ProveArgs, bound: &Bound, report: &mut Report) -> Result<(), String> {
    let cwd = std::env::current_dir().map_err(|e| format!("4:current folder: {e}"))?;
    let repo = open_repo(&cwd)?;
    let config = load_config(&repo.top)?;
    if !config.levels.iter().any(|word| word == &args.level) {
        return Err(crate::context::unknown_level(&config, &args.level));
    }
    if let Some(name) = &args.zone {
        if !config.zones.iter().any(|z| z.name == *name) {
            let names: Vec<&str> = config.zones.iter().map(|z| z.name.as_str()).collect();
            return Err(tool_fault("usage", "cjin prove --level <word> --zone <one of the zones listed>",
                &format!("jin.toml declares no zone {name} (zones: {}).", names.join(", "))));
        }
    }
    let base = match &args.base {
        Some(base) => base.clone(),
        None => default_base(&repo.top)?,
    };
    let config = package_roots(&repo.top, config)?;
    let ctx = open_context_with(!args.plan, Some(config))?;
    let call = StoreCall::new();
    with_store(&ctx, if args.plan { OpenMode::ReadOnly } else { OpenMode::Write }, &call, &mut |store| {
        *report = Report::default();
        prove_with(args, bound, base.clone(), report, &ctx, store, &call)
    })
}

fn prove_with(
    args: &ProveArgs, bound: &Bound, base: String, report: &mut Report, ctx: &Context,
    db: &(dyn Store + Sync), call: &StoreCall,
) -> Result<(), String> {
    let changes = cjin_evaluator::watch::Changes::new(&ctx.repo.top)?;
    let error = |e| format!("4:cannot watch {}: {e}", ctx.repo.top.display());
    let mut watch = notify::recommended_watcher(changes.clone()).map_err(error)?;
    if !args.plan {
        watch.watch(&ctx.repo.top, notify::RecursiveMode::Recursive).map_err(error)?;
    }
    let events = |started| changes.since(started);
    let ting = CliTing::from_env(&ctx.repo.top).with_deadline(args.within.map(|within| bound.started + within));
    let reads = MissingReads::new(db, call);
    let runners = crate::runners::Runners::new(ctx, &reads, &events, &ting, args.jobs, args.plan);
    let ready = |need| bound.ready(need);
    let fits = |need| bound.fits(need);
    let say = |line: &str| {
        if Unusable::of(line).is_some() {
            call.missing(line);
        } else {
            eprintln!("cjin: {line}");
        }
    };
    let platform = platform();
    let call_id = if args.plan {
        None
    } else {
        let started_ms = SystemTime::now().checked_sub(bound.started.elapsed())
            .and_then(|start| start.duration_since(UNIX_EPOCH).ok())
            .and_then(|duration| i64::try_from(duration.as_millis()).ok())
            .unwrap_or(0);
        call.or_missing(|| db.start_call(std::process::id(), started_ms).map(Some))?
    };
    let world = World {
        call: call_id,
        top: &ctx.repo.top, config: &ctx.config, store: db, ting: &ting, repo: &Git, runners: &runners,
        rows: &ctx.evaluator, platform: &platform, ready: &ready, fits: &fits, say: &say,
    };
    let ask = Ask {
        level: args.level.clone(), zone: args.zone.clone(), base,
        plan: args.plan, full: args.full, because: args.because.clone().unwrap_or_default(), jobs: args.jobs,
        include_ignored: args.include_ignored,
    };
    let proved = cjin_procedure::prove(&world, &ask, report)?;
    crate::refusal_fault::refusal_fault(report);
    if args.plan {
        return Ok(());
    }
    bound.close(args, proved.launched, proved.stopped, report);
    if let Some(because) = &args.because {
        call.or_missing(|| db.save_finding("full run", "", &[], because))?;
    }
    let tests: Vec<_> = report.answered.iter().map(|(case, _)| case.clone()).chain(report.ran.iter().map(|r| r.case.clone())).collect();
    report.feedback = call.or_missing(|| ran_feedback(ctx, db, &report.ran, &tests_per_package(&tests)))?;
    call.or_missing(|| super::finish::repeats(db, &proved.faults, report))?;
    call.or_missing(|| super::finish::save_invocation(db, report, report.pending.len(), bound.started))
}

fn default_base(top: &std::path::Path) -> Result<String, String> {
    let first = |args: &[&str]| cjin_repo_git::git_lines(top, args)?.into_iter().next()
        .filter(|line| !line.is_empty()).ok_or_else(|| format!("git {}: empty answer", args.join(" ")));
    let upstream = match first(&["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{upstream}"]) {
        Ok(name) => name,
        Err(error) => return base_error(error, None),
    };
    first(&["merge-base", "HEAD", "@{upstream}"]).or_else(|error| base_error(error, Some(&upstream)))
}

#[cfg(test)]
#[path = "bound_cut_tests.rs"]
mod bound_cut_tests;

fn base_error(error: String, upstream: Option<&str>) -> Result<String, String> {
    if cjin_runner::ended_by_stop(&error) {
        return Err(error);
    }
    match upstream {
        None if error.contains(": fatal: no upstream configured for branch ") => Ok("HEAD".into()),
        Some(name) if error.trim_end() == "git merge-base HEAD @{upstream}:" => Err(tool_fault(
            "git", "the same command with --base <revision>",
            &format!("{error}HEAD's upstream is {name}, but git finds no merge-base with it. Fetch the history that joins them or give --base <revision>."),
        )),
        _ => Err(tool_fault("git", "the same command once git answers", &error)),
    }
}
