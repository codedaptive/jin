use crate::bound_line::bound_line;
use crate::later_stop::later_stop;
use crate::nothing_run::nothing_run;
use crate::stop_ending::stop_ending;
use crate::store_met_late::store_met_late;
use crate::store_not_ready::store_not_ready;
use cjin_discovery::MissingStore;
use cjin_report::{LateFault, Report, StopKind};
use std::time::{Duration, Instant};

const AFTER_STOP: &str = "The store was first found not ready after the stop.";

pub(crate) fn late_store(
    missing: &MissingStore, now: Duration, end: Option<Instant>, cut: Option<(bool, &[String], usize)>, report: &mut Report,
) -> bool {
    if missing.save_failed() {
        return false;
    }
    let Some(met) = missing.unusable_at().and_then(|latched| store_met_late(latched, now, Instant::now(), end)) else { return false };
    if let Some((saved, roots, ended)) = cut {
        end_on_first_stop(saved, roots, ended, report);
    }
    report.add_late_fault(LateFault { fault: store_not_ready(), met });
    if let Some(reason) = missing.unusable_reason() {
        report.add_finding(nothing_run(&reason));
    }
    true
}

fn end_on_first_stop(saved: bool, roots: &[String], ended: usize, report: &mut Report) {
    let bound_first = cjin_runner::deadline() == cjin_discovery::work_stopped_at(true);
    let kind = if bound_first { StopKind::Bound } else { StopKind::Told };
    stop_ending(kind, AFTER_STOP, roots, 0, ended, saved, report);
    if bound_first && saved {
        let line = bound_line(AFTER_STOP, 0, true, report);
        later_stop(report, StopKind::Bound, line);
        report.total_unknown = true;
    }
}
