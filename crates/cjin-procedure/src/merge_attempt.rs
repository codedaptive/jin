use crate::record_fault::record_fault;
use crate::wide_reason::TING;
use cjin_report::Report;

pub(crate) fn merge_attempt(mut met: Report, error: Option<String>, ok: bool, report: &mut Report) {
    if let Some(error) = error {
        match error.trim_start_matches(TING).strip_prefix("1:") {
            Some(build) if cjin_store::Unusable::of(build).is_none() => {
                met.build_failed = true;
                met.findings.push(cjin_report::bound_message(build.trim_start_matches(TING).trim()));
            }
            Some(_) => {}
            None => record_fault(&mut met, &error),
        }
    }
    for fault in std::mem::take(&mut report.faults) {
        met.add_fault(fault);
    }
    report.faults = met.faults;
    report.build_failed |= met.build_failed;
    for finding in met.findings {
        if !report.findings.contains(&finding) {
            report.findings.push(finding);
        }
    }
    if ok {
        report.exit = cjin_report::finish::exit_code(report);
    }
}
