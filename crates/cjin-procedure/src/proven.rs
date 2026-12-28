use cjin_discovery::MissingStore;
use crate::bounded_rows::{BoundedRows, CHECK_BUDGET};
use crate::late_ending::late_ending;
use crate::World;
use cjin_report::Report;
use cjin_runner::{RunFault, StopKind as RunStop};

pub fn proven(world: &World, level: &str, zone: Option<&str>, commit: Option<&str>, report: &mut Report) -> Result<(), RunFault> {
    let started = std::time::Instant::now();
    proven_on_clock(world, level, zone, commit, report, started, &move || started.elapsed())
}

pub fn proven_on_clock(
    world: &World, level: &str, zone: Option<&str>, commit: Option<&str>, report: &mut Report,
    base: std::time::Instant, clock: &(dyn Fn() -> std::time::Duration + Sync),
) -> Result<(), RunFault> {
    cjin_runner::set_limits(world.config.limits.test, world.config.limits.build);
    let Some(commit) = commit else {
        return crate::unproven_without_commit::unproven_without_commit(world, level, zone, report);
    };
    let missing = MissingStore::on_clock(world.store, clock);
    let bounded = BoundedRows::new(world.rows, clock, CHECK_BUDGET);
    let world = &World { store: &missing, rows: &bounded, ..*world };
    let result = crate::check_receipts::check_receipts(world, level, zone, commit, report, base, &bounded, &missing);
    let unproven = report.exit == 1;
    let cut = !unproven && matches!(result, Err(RunFault::Stopped(RunStop::Ended | RunStop::Refused, _)));
    report.told |= cut || cjin_runner::stop_requested();
    let result = if cut { Ok(()) } else { result };
    if let Some(met) = missing.unusable_at() {
        report.add_slower_path(cjin_report::SlowerReason::StoreUnusable, met);
    }
    if let Some(met) = bounded.fired_at() {
        report.add_slower_path(cjin_report::SlowerReason::CheckDeadline, met);
    }
    report.check_deadline = bounded.deadline();
    let leaves_ending = report.told
        && crate::store_leaves_ending::store_leaves_ending(&missing, clock(), cjin_discovery::work_stopped_at(true), report);
    match missing.unusable_reason().filter(|_| !leaves_ending) {
        Some(reason) if unproven && result.is_ok() => {
            report.add_fault(crate::store_not_ready::store_not_ready());
            report.findings.push(crate::nothing_run::nothing_run(&reason));
        }
        Some(_) => return crate::store_ready_fault::store_ready_fault(&missing, report).map_err(RunFault::Failed),
        None => {}
    }
    if result.is_ok() { late_ending(report, unproven); }
    result
}
