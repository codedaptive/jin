use cjin_report::Report;

pub(crate) fn report_listing_faults(report: &mut Report, refused: &cjin_discovery::Refused) {
    for (_, line, _) in &refused.unkept {
        report.keep_first_unkept_line(line);
        report.findings.push(line.clone());
    }
    crate::add_met_faults::add_met_faults(report, refused.met_faults.iter().cloned(), cjin_discovery::work_stopped_at(true));
}
