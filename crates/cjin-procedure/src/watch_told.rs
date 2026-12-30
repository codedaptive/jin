use cjin_report::{told_not_kept_line, Report, StopKind};

pub(crate) fn watch_told(report: &mut Report, ended: usize) {
    report.told = true;
    report.stop_kind.insert(StopKind::Told);
    report.receipt_written = Some(false);
    report.hold_ending(told_not_kept_line(ended));
    let exit = report.exit;
    report.told_ending(ended);
    if matches!(exit, 1 | 4) {
        report.exit = exit;
    }
}
