use crate::World;
use cjin_cases::{ToolFault, NO_TEMP_FOLDER};
use cjin_report::Report;
use cjin_runner::{MetFault, RunFault};
use std::time::Instant;

pub(crate) fn drain_faults_left(
    world: &World, report: &mut Report, result: Result<(), RunFault>, plan: bool, launched: bool,
) -> Result<(), RunFault> {
    let stopped_at = cjin_discovery::work_stopped_at(
        report.remaining > 0 || report.total_unknown || report.bound_left_work(),
    );
    let faults = world.config.runners.iter().flat_map(|config| world.runners.runner(&config.kind).faults_left());
    finish_faults(report, result, faults, stopped_at, plan, launched)
}

fn finish_faults(
    report: &mut Report, mut result: Result<(), RunFault>, faults: impl Iterator<Item = MetFault>,
    stopped_at: Option<Instant>, plan: bool, launched: bool,
) -> Result<(), RunFault> {
    let carry = report.ran.is_empty() && result.is_ok() && !crate::exit_one::exit_one(report)
        && report.stop_kind.is_empty() && report.stop_line.is_none();
    let mut named = report.faults.iter().any(|fault| fault.reason == NO_TEMP_FOLDER)
        || matches!(&result, Err(RunFault::Failed(text)) if ToolFault::from_text(text).is_some_and(|f| f.reason == NO_TEMP_FOLDER));
    let faults: Vec<_> = faults.collect();
    let remaining = cjin_runner::met_in_order(&faults).into_iter().filter(|met| {
        if plan || met.fault.reason != NO_TEMP_FOLDER { return true; }
        if named { return false; }
        named = true;
        if !carry || !cjin_discovery::met_before_stop(met.met, stopped_at) { return true; }
        result = Err(RunFault::Failed(met.fault.error(&met.cause)));
        false
    }).cloned();
    crate::add_met_faults::add_met_faults(report, remaining, stopped_at, launched);
    report.exit = if crate::ends_failed::ends_failed(report, &result) { 1 } else { cjin_report::finish::exit_code(report) };
    result
}

#[cfg(test)]
#[path = "drain_faults_left_tests.rs"]
mod tests;
