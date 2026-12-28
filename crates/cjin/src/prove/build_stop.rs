pub(super) fn build_stop(plan: bool, report: &cjin_report::Report) -> bool {
    !plan && report.stop_kind.contains(&cjin_report::StopKind::Listing)
}
