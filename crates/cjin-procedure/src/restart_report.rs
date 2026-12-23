use cjin_report::Report;
use std::mem::take;

pub(crate) fn restart_report<T>(report: &mut Report, retry: impl FnOnce(&mut Report) -> T) -> T {
    let Report { faults, findings, slower_paths, .. } = take(report);
    let result = retry(report);
    for fault in faults.into_iter().chain(take(&mut report.faults)) {
        report.add_fault(fault);
    }
    for finding in findings.into_iter().chain(take(&mut report.findings)) {
        if !report.findings.contains(&finding) {
            report.findings.push(finding);
        }
    }
    for path in slower_paths.into_iter().chain(take(&mut report.slower_paths)) {
        report.add_slower_path(path.reason, path.met);
    }
    result
}
