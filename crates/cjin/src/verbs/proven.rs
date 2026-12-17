//! `cjin proven`: whether receipts hold, with nothing run and nothing written.
use crate::context::open_context;
use ccsrv_db::OpenMode;
use cjin_procedure::World;
use cjin_report::Report;
use cjin_repo_git::Git;
use cjin_store_db::{open_store, store_path};
use cjin_ting_cli::CliTing;

/// `proven --level <word> [--zone <name>] [--json]`: exit 0 when every node asked for holds by a receipt that matches
/// its code, 1 when one does not, 3 for a flag or word not understood, 4 when Jin cannot read.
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
    let (mut level, mut zone) = (None, None);
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--json" => {}
            "--level" => level = rest.next().filter(|w| !w.starts_with("--")).cloned(),
            "--zone" => zone = Some(rest.next().filter(|w| !w.starts_with("--")).cloned().ok_or("3:--zone needs a zone of jin.toml.")?),
            other => return Err(format!("3:proven does not take {other}.")),
        }
    }
    let level = level.ok_or("3:proven needs --level <word>, one of jin.toml's levels.")?;
    let ctx = open_context(false)?;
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
    cjin_procedure::proven(&world, &level, zone.as_deref(), report)
}
