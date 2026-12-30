#[cfg(test)]
#[path = "ranked_tests.rs"]
mod tests;

use crate::{failure::Failure, stop_met::StopMet, Launch};
use cjin_cases::{ToolFault, NO_TEMP_FOLDER};
use cjin_report::{LateFault, Report};
use cjin_runner::{first_end, first_no, GateNo, RunFault, StopKind};
use std::time::Instant;

type Times = (Option<Instant>, Option<Instant>, Instant);

pub(super) fn ranked(
    launch: &mut Launch, report: &mut Report, met: &StopMet, stop: Option<StopKind>,
    failures: Vec<Failure>, (deadline, told, now): Times,
) -> Result<(), RunFault> {
    let mut ordered: Vec<_> = failures.into_iter().map(|failure| (failure, None)).collect();
    ordered.extend(launch.pending_faults.iter().map(|m| {
        let failure = Failure { line: m.fault.error(&m.cause), at: Some(m.met), fault: Some(m.fault.clone()) };
        (failure, Some(&m.cause))
    }));
    ordered.sort_by_key(|(failure, _)| (failure.at, !no_temp_folder(&failure.line)));
    let mut outranked = None;
    let mut standing = None;
    for (failure, pending) in ordered {
        if let Some(cause) = pending { report.add_finding(cause.clone()); }
        if let Some((kind, at)) = failure.at.and_then(|at| match first_no(Some(at), deadline, told, now) {
            Some(GateNo::End(kind)) => Some((kind, at)),
            _ => None,
        }) {
            if let Some(fault) = failure.fault { report.add_late_fault(LateFault { fault, met: at }); }
            outranked.get_or_insert(kind);
            continue;
        }
        if let Some(fault) = failure.fault { report.add_fault(fault); }
        standing.get_or_insert((failure.line, pending.is_some()));
    }
    let Some((line, pending)) = standing else {
        return outranked.or(stop).map_or(Ok(()), |kind| Err(met.fault(kind)));
    };
    let end = stop.filter(|kind| *kind != StopKind::PassedOver)
        .or_else(|| first_end(deadline, told, now))
        .or(stop)
        .map(|kind| met.fault(kind));
    if pending { return end.map_or(Ok(()), Err); }
    launch.end = end;
    Err(RunFault::Failed(line))
}

fn no_temp_folder(line: &str) -> bool {
    ToolFault::from_text(line).is_some_and(|fault| fault.reason == NO_TEMP_FOLDER)
}
