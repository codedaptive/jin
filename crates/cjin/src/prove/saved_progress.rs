use cjin_report::Report;

pub(super) fn saved_progress(report: &Report, listings_saved: usize) -> bool {
    listings_saved > 0 || report.ran.iter().any(|ran| ran.outcome != "skipped" && !ran.result_id.is_empty())
}
