use crate::wide_reason::TING;
use cjin_cases::ToolFault;
use cjin_report::Report;

pub(crate) fn merge_attempt(mut met: Report, error: Option<String>, ok: bool, report: &mut Report) {
    let mut build_failed = false;
    if let Some(error) = error.filter(|e| cjin_store::Unusable::of(e).is_none()) {
        let text = error.trim_start_matches(TING);
        if let Some(build) = text.strip_prefix("1:") {
            build_failed = true;
            met.findings.push(cjin_report::bound_message(build.trim_start_matches(TING).trim()));
        } else {
            met.add_fault(ToolFault::from_text(text).unwrap_or_else(ToolFault::internal));
            let cause = text.strip_prefix("4:").unwrap_or(text);
            if let Some(line) = cause.trim_start_matches(TING).lines().next() {
                met.findings.push(line.to_owned());
            }
        }
    }
    for fault in std::mem::take(&mut report.faults) {
        met.add_fault(fault);
    }
    for path in std::mem::take(&mut report.slower_paths) {
        met.add_slower_path(path.reason, path.met);
    }
    report.slower_paths = met.slower_paths;
    report.faults = met.faults;
    for finding in met.findings {
        if !report.findings.contains(&finding) {
            report.findings.push(finding);
        }
    }
    if ok {
        report.exit = if build_failed { 1 } else { cjin_report::finish::exit_code(report) };
    }
}
