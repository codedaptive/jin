use crate::may_save::may_save;
use cjin_report::Report;

pub(crate) fn ending_kept(report: &Report, store_failed: bool, refused: bool) -> Option<bool> {
    let kept = may_save(report, store_failed, refused) && report.receipt_written != Some(false);
    finished(report, kept).then_some(kept)
}

fn finished(report: &Report, kept: bool) -> bool {
    report.receipt_written.is_some()
        || report.ran.iter().any(|ran| ran.outcome != "skipped" && (!kept || !ran.result_id.is_empty()))
}
