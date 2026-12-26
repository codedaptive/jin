use cjin_report::Report;

pub(crate) fn stop_kept(report: &mut Report, kept: bool) {
    report.stop_kept = report.ending_held().then_some(kept);
}
