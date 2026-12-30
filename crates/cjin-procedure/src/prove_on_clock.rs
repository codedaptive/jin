use crate::bounded_rows::{BoundedRows, CHECK_BUDGET};
use crate::{Ask, Proved, World};
use cjin_report::Report;
use cjin_runner::RunFault;
use std::time::Duration;

pub fn prove_on_clock(
    world: &World, settlement: &(dyn cjin_store::RunSettlement + Sync), watcher: Option<&dyn cjin_rows::WatchJudge>,
    ask: &Ask, report: &mut Report, clock: &(dyn Fn() -> Duration + Sync),
) -> (Proved, Result<(), RunFault>) {
    crate::prove_within(world, settlement, watcher, ask, report, &BoundedRows::new(world.rows, clock, CHECK_BUDGET))
}
