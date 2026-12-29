use crate::tool_fault::tool_fault;
use crate::context::{open_context, Context};
use crate::missing_reads::MissingReads;
use crate::store_call::StoreCall;
use crate::with_store::with_store;
use ccsrv_db::OpenMode;
use cjin_procedure::World;
use cjin_report::Report;
use cjin_repo_git::Git;
use cjin_runner::RunFault;
use cjin_ting_cli::CliTing;
use std::sync::atomic::AtomicBool;

pub(crate) fn proven(args: &[String]) -> i32 {
    let json = args.iter().any(|a| a == "--json");
    let mut report = Report::default();
    if let Err(e) = proven_inner(args, &mut report) {
        return super::problem(report, &e, json, true, &|_| {});
    }
    crate::named_fault::named_fault(&mut report);
    let started = *crate::STARTED.get_or_init(std::time::Instant::now);
    crate::tool_fault_log::meet_report(&crate::tool_fault_log::FAULTS_MET, &report, crate::call_elapsed::call_elapsed(), started);
    crate::tool_fault_log::log_before_ending(&mut report.findings);
    crate::answer::answer(&said_text(&report, json, &crate::STOP_SAID), report.exit)
}

fn said_text(report: &Report, json: bool, said: &AtomicBool) -> String {
    crate::ending_said::ending_said(report, said);
    format!("{}\n", if json { report.json() } else { report.text() })
}

fn proven_inner(args: &[String], report: &mut Report) -> Result<(), RunFault> {
    let usage = |cause: &str| tool_fault("usage", "cjin proven --help", cause);
    let (mut level, mut zone) = (None, None);
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--json" => {}
            "--level" => level = rest.next().filter(|w| !w.starts_with("--")).cloned(),
            "--zone" => zone = Some(rest.next().filter(|w| !w.starts_with("--")).cloned().ok_or_else(|| usage("--zone needs a zone of jin.toml."))?),
            other => return Err(usage(&format!("proven does not take {other}.")).into()),
        }
    }
    let level = level.ok_or_else(|| usage("proven needs --level <word>, one of jin.toml's levels."))?;
    proven_in(open_context(false)?, level, zone, report)
}

fn proven_in(ctx: Context, level: String, zone: Option<String>, report: &mut Report) -> Result<(), RunFault> {
    if !ctx.config.levels.contains(&level) {
        return Err(crate::context::unknown_level(&ctx.config, &level).into());
    }
    if let Some(name) = zone.as_ref().filter(|name| !ctx.config.zones.iter().any(|z| z.name == **name)) {
        return Err(tool_fault("usage", "cjin proven --help", &format!("jin.toml declares no zone {name}.")).into());
    }
    ctx.evaluator.set_up()?;
    let head = cjin_repo::Repository::head(&Git, &ctx.repo.top).map_err(cjin_procedure::git_fault)?;
    let call = StoreCall::new();
    let zone = zone.as_deref();
    match head.as_deref() {
        Some(commit) => with_store(&ctx, OpenMode::ReadOnly, &call, &mut |store| {
            proven_with(&ctx, store, &call, &level, zone, Some(commit), report)
        }),
        None => proven_with(
            &ctx, &store_memory::Memory::default().with_deadline(call.deadline()), &call, &level, zone, None, report,
        ),
    }
}

fn proven_with(
    ctx: &Context, store: &(dyn cjin_store::Store + Sync), call: &StoreCall,
    level: &str, zone: Option<&str>, commit: Option<&str>, report: &mut Report,
) -> Result<(), RunFault> {
    *report = Report::default();
    let reads = MissingReads::new(store, call, OpenMode::ReadOnly);
    let events = |_| cjin_rows::WatchedChanges::default();
    let ting = CliTing::from_env(&ctx.repo.top);
    let checks_passed = AtomicBool::new(false);
    let permit = crate::look_permit::look_permit();
    let runners = crate::runners::Runners::new(ctx, &ctx.evaluator, &reads, &events, Some(&ting), true, permit);
    let platform = cjin_evaluator::platform();
    let say = |line: &str| {
        call.heard(line);
    };
    let world = World {
        top: &ctx.repo.top, config: &ctx.config, store, ting: &ting, repo: &Git, runners: &runners,
        rows: &ctx.evaluator, platform: &platform, permit, checks_passed: &checks_passed, say: &say,
    };
    cjin_procedure::proven(&world, level, zone, commit, report)?;
    crate::refusal_fault::refusal_fault(report);
    Ok(())
}

#[cfg(test)]
#[path = "proven_tests.rs"]
mod tests;
