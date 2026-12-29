use super::bound::Bound;
use cjin_report::{Report, StopKind};

impl Bound {
    pub(super) fn told(&self, stopped: usize, report: &mut Report) -> bool {
        if !(self.stopped)() && !report.stop_kind.contains(&StopKind::Told) {
            return false;
        }
        let wins = !(self.late() && report.bound_left_work());
        let line = crate::stop_line::stop_line(self.said, stopped);
        let said = line.is_some();
        let recorded = crate::told_finding::told_finding(report, line);
        if recorded && wins && report.exit != 1 {
            report.exit = crate::stop_exit::stop_exit(cjin_report::finish::exit_code(report), true);
            if said {
                crate::told_stop::told_stop(report);
            }
        }
        wins
    }

    fn late(&self) -> bool {
        self.within.zip((self.stop_requested_at)())
            .is_some_and(|(within, at)| at.checked_duration_since(self.started).is_some_and(|after| after >= within))
    }
}

#[cfg(test)]
#[path = "bound_told_tests.rs"]
mod tests;
