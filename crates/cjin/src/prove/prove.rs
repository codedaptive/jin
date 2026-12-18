use super::feedback_of::ran_feedback;
use super::bound::Bound;
use super::told_to_stop::told_to_stop;
use super::ProveArgs;
use crate::context::{load_config, open_context_with, package_roots, Context};
use ccsrv_db::OpenMode;
use cjin_evaluator::platform;
use cjin_feedback::tests_per_package;
use cjin_procedure::{Ask, World};
use cjin_report::Report;
use cjin_repo_git::{open_repo, Git};
use cjin_store::Store;
use cjin_store_db::{open_store, store_path};
use cjin_ting::{Ting, TingError};
use cjin_ting_cli::CliTing;
use notify::Watcher;
use std::time::Instant;

pub(crate) fn prove(args: &ProveArgs) -> i32 {
    let mut report = Report::default();
    let started = *crate::STARTED.get_or_init(Instant::now);
    if let Some(within) = args.within {
        cjin_runner::bound_invocation(started + within);
    }
    if let Err(message) = prove_inner(args, started, &mut report) {
        if !cjin_runner::stop_requested() {
            return crate::verbs::problem(report, &message, args.json, true);
        }
        let ended = message.contains("Jin was told to stop");
        let (prefix, detail) = message.split_once(':')
            .filter(|(code, _)| !code.is_empty() && code.bytes().all(|b| b.is_ascii_digit()))
            .map_or((None, message.as_str()), |(code, text)| (code.parse().ok(), text));
        report.exit = if cjin_report::finish::exit_code(&report, false) == 1 {
            crate::stop_exit::stop_exit(1, true, "")
        } else {
            crate::stop_exit::stop_exit(prefix.filter(|_| !ended).unwrap_or(5), true, &message)
        };
        report.findings.push(detail.to_owned());
        told_to_stop(&mut report, usize::from(ended));
    }
    println!("{}", if args.json { report.json() } else { report.text() });
    report.exit
}

fn prove_inner(args: &ProveArgs, started: Instant, report: &mut Report) -> Result<(), String> {
    let cwd = std::env::current_dir().map_err(|e| format!("4:current folder: {e}"))?;
    let repo = open_repo(&cwd)?;
    let config = load_config(&repo.top)?;
    if !config.levels.iter().any(|word| word == &args.level) {
        let listed = if config.levels.is_empty() { "none".to_string() } else { config.levels.join(", ") };
        return Err(format!("3:{} is not one of the levels in jin.toml (levels: {listed}).", args.level));
    }
    if let Some(name) = &args.zone {
        if !config.zones.iter().any(|z| z.name == *name) {
            let names: Vec<&str> = config.zones.iter().map(|z| z.name.as_str()).collect();
            return Err(format!("3:jin.toml declares no zone {name} (zones: {}).", names.join(", ")));
        }
    }
    let base = match &args.base {
        Some(base) => base.clone(),
        None => default_base(&repo.top)?,
    };
    let end = args.within.map(|within| started + within);
    let ting = CliTing::from_env(&repo.top).with_deadline(end);
    match ting.check_fresh() {
        Ok(()) | Err(TingError::NoIndex(_) | TingError::NotFound) => {}
        Err(TingError::Other(msg)) if msg.contains("because Jin was told to stop") => return Err(msg),
        Err(TingError::Other(msg)) if !msg.contains("was stopped at the bound") => {
            return Err(format!("3:Ting's answer cannot be used ({msg}). Run ccting sync {}, then prove again.", repo.top.display()));
        }
        Err(other) => return Err(crate::ting_refusal::ting_refusal(other)),
    }
    let config = package_roots(&repo.top, config)?;
    let ctx = open_context_with(!args.plan, Some(config))?;
    if args.plan {
        if store_path(&ctx.state_folder, &ctx.repo.id).exists() {
            let db = open_store(&ctx.state_folder, &ctx.repo.id, OpenMode::ReadOnly).map_err(|e| format!("4:{e}"))?;
            return prove_with(args, started, base, report, &ctx, &db);
        }
        return prove_with(args, started, base, report, &ctx, &store_memory::Memory::default());
    }
    let db = open_store(&ctx.state_folder, &ctx.repo.id, OpenMode::Write).map_err(|e| format!("4:{e}"))?;
    prove_with(args, started, base, report, &ctx, &db)
}

fn prove_with<S: Store + Sync>(args: &ProveArgs, started: Instant, base: String, report: &mut Report, ctx: &Context, db: &S) -> Result<(), String> {
    let changes = cjin_evaluator::watch::Changes::new(&ctx.repo.top)?;
    let error = |e| format!("4:cannot watch {}: {e}", ctx.repo.top.display());
    let mut watch = notify::recommended_watcher(changes.clone()).map_err(error)?;
    if !args.plan {
        watch.watch(&ctx.repo.top, notify::RecursiveMode::Recursive).map_err(error)?;
    }
    let events = |started| changes.since(started);
    let end = args.within.map(|within| started + within);
    let ting = CliTing::from_env(&ctx.repo.top).with_deadline(end);
    let runners = crate::runners::Runners::new(ctx, db, &events, &ting, args.jobs, args.plan);
    let bound = Bound::new(args.within, started);
    let ready = |need| bound.ready(need);
    let fits = |need| bound.fits(need);
    let say = |line: &str| eprintln!("cjin: {line}");
    let platform = platform();
    let world = World {
        top: &ctx.repo.top, config: &ctx.config, store: db, ting: &ting, repo: &Git, runners: &runners,
        rows: &ctx.evaluator, platform: &platform, ready: &ready, fits: &fits, say: &say,
    };
    let ask = Ask {
        level: args.level.clone(), zone: args.zone.clone(), base,
        plan: args.plan, full: args.full, because: args.because.clone().unwrap_or_default(), jobs: args.jobs,
        include_ignored: args.include_ignored,
    };
    let proved = cjin_procedure::prove(&world, &ask, report)?;
    if args.plan {
        return Ok(());
    }
    bound.close(args, proved.launched, proved.stopped, report);
    if let Some(because) = &args.because {
        db.save_finding("full run", "", &[], because)?;
    }
    let tests: Vec<_> = report.answered.iter().map(|(case, _)| case.clone()).chain(report.ran.iter().map(|r| r.case.clone())).collect();
    report.feedback = ran_feedback(ctx, db, &report.ran, &tests_per_package(&tests))?;
    super::finish::repeats(db, &proved.faults, report)?;
    super::finish::save_invocation(db, report, usize::from(report.refusal.is_some()), started)
}

/// The revision a change is taken against when `--base` is not given (ruling 66): the merge-base of `HEAD` with its
/// upstream branch, or `HEAD` when there is none. Refused (`3:`) when there is an upstream but git finds no merge-base
/// with it: taking the change against `HEAD` then would leave out every commit not yet pushed.
fn default_base(top: &std::path::Path) -> Result<String, String> {
    let first = |args: &[&str]| cjin_repo_git::git_lines(top, args).ok().and_then(|lines| lines.into_iter().next()).filter(|l| !l.is_empty());
    let Some(upstream) = first(&["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{upstream}"]) else {
        return Ok("HEAD".into());
    };
    first(&["merge-base", "HEAD", "@{upstream}"]).ok_or_else(|| format!(
        "3:HEAD's upstream is {upstream}, but git finds no merge-base with it (a shallow clone, or histories that do not meet), \
         so the change cannot be taken against it. Fix: fetch the history that joins them (git fetch --unshallow), or give \
         --base <revision>."
    ))
}
