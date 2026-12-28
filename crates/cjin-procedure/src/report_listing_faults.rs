use cjin_report::{LateFault, Report};

pub(crate) fn report_listing_faults(report: &mut Report, refused: &cjin_discovery::Refused, launched: bool) {
    for line in cjin_discovery::unkept_lines(refused) {
        report.keep_first_unkept_line(line);
        report.add_finding(line.to_owned());
    }
    let met = cjin_runner::met_in_order(&refused.met_faults).into_iter().map(|m| (m, false));
    let around = cjin_discovery::went_around_in_order(refused).into_iter().map(|m| (m, true));
    let mut faults: Vec<_> = met.chain(around).collect();
    faults.sort_by_key(|(m, _)| m.met);
    for (m, went_around) in faults {
        if went_around {
            report.add_late_fault(LateFault { fault: m.fault.clone(), met: m.met });
            report.add_finding(m.cause.clone());
        } else {
            crate::add_met_faults::add_met_faults(report, [m.clone()], cjin_discovery::work_stopped_at(true), launched);
        }
    }
}
