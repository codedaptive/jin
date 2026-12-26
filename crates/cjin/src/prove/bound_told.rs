use super::bound::Bound;
use cjin_report::{Report, StopKind};

impl Bound {
    pub(super) fn told(&self, stopped: usize, report: &mut Report) -> bool {
        if !(self.stopped)() && !report.stop_kind.contains(&StopKind::Told) {
            return false;
        }
        let line = crate::stop_line::stop_line(self.said, stopped);
        let said = line.is_some();
        if crate::told_finding::told_finding(report, line) && report.exit != 1 {
            report.exit = crate::stop_exit::stop_exit(cjin_report::finish::exit_code(report), true);
            if said {
                crate::told_stop::told_stop(report);
            }
        }
        true
    }
}
