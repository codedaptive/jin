use crate::record_fault::record_fault;
use crate::wide_reason::TING;
use cjin_report::Report;

pub(crate) fn merge_attempt(mut met: Report, error: Option<String>, ok: bool, unlistable: bool, report: &mut Report) {
    let mut build_failed = false;
    if let Some(error) = error {
        match error.trim_start_matches(TING).strip_prefix("1:") {
            Some(build) if cjin_store::Unusable::of(build).is_none() => {
                build_failed = true;
                met.stop_line = Some(cjin_report::bound_message(build.trim_start_matches(TING).trim()));
            }
            Some(_) => {}
            None => record_fault(&mut met, &error),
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
    report.stop_line = report.stop_line.take().or(met.stop_line);
    if let Some(first) = met.refusal {
        report.refusal = Some(match report.refusal.take() {
            Some(second) if first != second => format!("{first}\n{second}"),
            _ => first,
        });
    }
    for finding in met.findings {
        if !report.findings.contains(&finding) {
            report.findings.push(finding);
        }
    }
    report.total_unknown |= unlistable;
    if ok {
        report.exit = if unlistable || build_failed || report.exit == 1 { 1 } else { cjin_report::finish::exit_code(report) };
    }
}
