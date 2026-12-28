#[cfg(test)]
#[path = "ranked_tests.rs"]
mod tests;

use crate::{failure::Failure, stop_met::StopMet, Launch};
use cjin_cases::{ToolFault, NO_TEMP_FOLDER};
use cjin_report::Report;
use cjin_runner::{first_end, first_no, GateNo, RunFault, StopKind};
use std::time::Instant;

type Times = (Option<Instant>, Option<Instant>, Instant);

pub(super) fn ranked(
    launch: &mut Launch, report: &mut Report, met: &StopMet, stop: Option<StopKind>,
    failures: Vec<Failure>, (deadline, told, now): Times,
) -> Result<(), RunFault> {
    let mut outranked = None;
    let mut standing: Option<Failure> = None;
    for mut failure in failures {
        if let Some(fault) = failure.fault.take() { report.add_fault(fault); }
        let below = failure.at.and_then(|at| match first_no(Some(at), deadline, told, now) {
            Some(GateNo::End(kind)) => Some(kind),
            _ => None,
        });
        if let Some(kind) = below {
            outranked.get_or_insert(kind);
        } else if standing.as_ref().is_none_or(|kept| outranks(&failure, kept)) {
            standing = Some(failure);
        }
    }
    let Some(failure) = standing else {
        return outranked.or(stop).map_or(Ok(()), |kind| Err(met.fault(kind)));
    };
    launch.end = stop.filter(|kind| *kind != StopKind::PassedOver)
        .or_else(|| first_end(deadline, told, now))
        .or(stop)
        .map(|kind| met.fault(kind));
    Err(RunFault::Failed(failure.line))
}

fn outranks(failure: &Failure, kept: &Failure) -> bool {
    match (failure.at, kept.at) {
        (None, Some(_)) => true,
        (Some(at), Some(first)) => at < first
            || at == first && no_temp_folder(&failure.line) && !no_temp_folder(&kept.line),
        _ => false,
    }
}

fn no_temp_folder(line: &str) -> bool {
    ToolFault::from_text(line).is_some_and(|fault| fault.reason == NO_TEMP_FOLDER)
}
