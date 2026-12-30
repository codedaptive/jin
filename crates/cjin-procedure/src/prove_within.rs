use crate::listing_settlement::listing_settlement;
use crate::{Ask, BoundedRows, Proved, World};
use cjin_cases::WatchCall;
use cjin_discovery::MissingStore;
use cjin_nodes::ROOT;
use cjin_report::Report;
use cjin_runner::RunFault;
use cjin_store::Store;
use std::collections::BTreeSet;
use std::time::Instant;

pub fn prove_within(
    world: &World, settlement: &(dyn cjin_store::RunSettlement + Sync), watcher: Option<crate::TableWatch>,
    ask: &Ask, report: &mut Report, bound: &BoundedRows,
) -> (Proved, Result<(), RunFault>) {
    let runs_from = cjin_runner::runs_ended();
    cjin_runner::set_limits(world.config.limits.test, world.config.limits.build);
    let now = || bound.now();
    let started_roots = std::sync::OnceLock::new();
    let missing = MissingStore::on_clock(world.store, &now);
    let resolved = world.config.watch.resolve(WatchCall::Prove);
    let (missing, watch, table) = if listing_settlement(resolved.mode, ask.plan) {
        let Some(table) = watcher.filter(|table| table.judge.mode() == resolved.mode) else {
            let fault = cjin_cases::ToolFault::new("cannot-watch", "Start the configured watch before proving");
            report.exit = 4;
            report.add_fault(fault.clone());
            return (Proved::default(), Err(RunFault::Failed(fault.error("the requested watch is not running"))));
        };
        let missing = missing.with_settlement(settlement).with_listing_rows(world.rows)
            .with_listing_watch(table.roots, &started_roots);
        let watch = (table.judge, std::time::Duration::from_millis(resolved.settle_ms));
        (missing, Some(watch), Some((table, &started_roots)))
    } else {
        (missing, None, None)
    };
    let mut work = crate::watch_work::WatchWork::default();
    let node = ask.zone.as_ref().map_or_else(|| ROOT.to_string(), |z| format!("zone:{z}"));
    bound.at(&node, &ask.level);
    let world = &World { store: &missing, rows: bound, ..*world };
    let mut unlistable = false;
    let mut names = BTreeSet::new();
    let (paths, read) = crate::sparse_paths::sparse_paths(world.repo, world.top, cjin_runner::deadline());
    let asked = Instant::now();
    let until = cjin_runner::ting_wait_end(Some(asked.checked_sub(bound.elapsed()).unwrap_or(asked)));
    let waited = read.map(|()| world.ting.await_ready(until, &paths.left_out));
    let (proved, result) = crate::with_store::with_store(world, &missing, ask, bound, runs_from, report, |report, proved, unlisted| {
        let mut state = crate::attempt_state::AttemptState {
            proved, settlement, watch, table, work: &mut work, runs_from, unlistable: &mut unlistable, left_out_names: &mut names, paths: &paths, until,
            listed: BTreeSet::new(), refused: BTreeSet::new(), told: None, placement_causes: Vec::new(), unlisted, call_scope: crate::call_scope::call_scope(&world.config.zones, ask, None),
        };
        let first = crate::first_attempt::first_attempt(&waited, world, &missing, bound, ask, report, &mut state);
        let ended = crate::ting_result::ting_result(first, world, &missing, bound, ask, report, &mut state);
        let told = state.told.is_some() || matches!(ended, Err(RunFault::Stopped(
            cjin_runner::StopKind::Ended | cjin_runner::StopKind::Refused, _
        )));
        let settled = state.work.settle(watch, world, &missing, state.proved, report, told);
        crate::name_told::name_told(
            state.told.take().map(|(_, told)| told), crate::runs_ended_since::runs_ended_since(state.runs_from), ended.is_ok(), report,
        );
        ended.and(settled)
    });
    if work.told {
        crate::watch_told::watch_told(report, crate::runs_ended_since::runs_ended_since(runs_from));
    }
    crate::finish_left_out::finish_left_out(report, names);
    report.default_base = ask.default_base.line(&ask.base);
    report.check_deadline = bound.deadline();
    report.set_aside = missing.set_aside().map(|s| (s.old, s.new));
    world.runners.finish();
    report.findings.extend(world.runners.notes());
    if let Some(met) = missing.unusable_at() {
        report.add_slower_path(cjin_report::SlowerReason::StoreUnusable, met);
    }
    if let Some(met) = bound.fired_at() {
        report.add_slower_path(cjin_report::SlowerReason::CheckDeadline, met);
    }
    report.remaining = report.pending.len();
    if unlistable && !matches!(result, Err(RunFault::Failed(_))) {
        report.total_unknown = true;
        report.exit = 1;
    }
    if crate::exit_one::exit_one(report) {
        report.exit = 1;
    }
    let result = crate::drain_faults_left::drain_faults_left(world, report, result, ask.plan);
    report.told = work.told || cjin_runner::stop_requested();
    (proved, result)
}
