use cjin_report::{LateFault, Report};
use std::mem::take;

pub(crate) fn restart_report<T>(report: &mut Report, retry: impl FnOnce(&mut Report) -> T) -> T {
    let Report { faults, late_faults, findings, slower_paths, .. } = take(report);
    let result = retry(report);
    let retried = (take(&mut report.faults), take(&mut report.late_faults));
    for (faults, marks) in [(faults, late_faults), retried] {
        for fault in faults {
            match marks.iter().find(|mark| mark.fault.reason == fault.reason) {
                Some(mark) => report.add_late_fault(LateFault { fault, met: mark.met }),
                None => report.add_fault(fault),
            }
        }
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
