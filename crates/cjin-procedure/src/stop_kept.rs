use cjin_report::{Report, StopKind};

pub(crate) fn stop_kept(report: &mut Report, kept: bool) {
    report.stop_kept = report.stop_kind.is_some_and(StopKind::is_ending).then_some(kept);
}
