use crate::saved_ids::saved_ids;
use cjin_report::Report;

pub(crate) fn restart_report(report: &mut Report) -> Report {
    let old = std::mem::take(report);
    report.saved = saved_ids(&old);
    old
}
