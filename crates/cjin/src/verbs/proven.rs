use crate::tool_fault::tool_fault;
use crate::context::open_context;
use ccsrv_db::OpenMode;
use cjin_procedure::World;
use cjin_report::Report;
use cjin_repo_git::Git;
use cjin_store_db::{open_store, store_path};
use cjin_ting_cli::CliTing;

pub(crate) fn proven(args: &[String]) -> i32 {
    let json = args.iter().any(|a| a == "--json");
    let mut report = Report::default();
    if let Err(e) = proven_inner(args, &mut report) {
        return super::problem(report, &e, json, true);
    }
    if json {
        println!("{}", report.json());
    } else {
        println!("{}", report.text());
    }
    report.exit
}

fn proven_inner(args: &[String], report: &mut Report) -> Result<(), String> {
    let usage = |cause: &str| tool_fault("usage", "cjin proven --help", cause);
    let (mut level, mut zone) = (None, None);
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--json" => {}
            "--level" => level = rest.next().filter(|w| !w.starts_with("--")).cloned(),
            "--zone" => zone = Some(rest.next().filter(|w| !w.starts_with("--")).cloned().ok_or_else(|| usage("--zone needs a zone of jin.toml."))?),
            other => return Err(usage(&format!("proven does not take {other}."))),
        }
    }
    let level = level.ok_or_else(|| usage("proven needs --level <word>, one of jin.toml's levels."))?;
    let ctx = open_context(false)?;
    if !ctx.config.levels.contains(&level) {
        return Err(crate::context::unknown_level(&ctx.config, &level));
    }
    if let Some(name) = zone.as_ref().filter(|name| !ctx.config.zones.iter().any(|z| z.name == **name)) {
        return Err(usage(&format!("jin.toml declares no zone {name}.")));
    }
    let empty = store_memory::Memory::default();
    let db;
    let store: &(dyn cjin_store::Store + Sync) = if store_path(&ctx.state_folder, &ctx.repo.id).exists() {
        db = open_store(&ctx.state_folder, &ctx.repo.id, OpenMode::ReadOnly).map_err(|e| format!("4:{e}"))?;
        &db
    } else {
        &empty
    };
    let events = |_| (Default::default(), false);
    let ting = CliTing::from_env(&ctx.repo.top);
    let runners = crate::runners::Runners::new(&ctx, store, &events, &ting, 1, true);
    let platform = cjin_evaluator::platform();
    let world = World {
        top: &ctx.repo.top, config: &ctx.config, store, ting: &ting, repo: &Git, runners: &runners,
        rows: &ctx.evaluator, platform: &platform, ready: &|_| false, fits: &|_| false, say: &|_| {},
    };
    cjin_procedure::proven(&world, &level, zone.as_deref(), report)?;
    if report.exit == 3 {
        return Err(tool_fault("listing-incomplete", "cjin prove --level <word> once the runner lists its tests whole",
            &report.refusal.take().unwrap_or_default()));
    }
    Ok(())
}
