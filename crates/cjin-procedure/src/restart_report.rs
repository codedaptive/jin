use cjin_report::{LateFault, Report};
use std::mem::take;

pub(crate) fn restart_report<T>(report: &mut Report, retry: impl FnOnce(&mut Report) -> T) -> T {
    let Report { faults, late_faults, findings, held_endings, slower_paths, .. } = take(report);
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
    let retried = (take(&mut report.findings), take(&mut report.held_endings));
    for (findings, held) in [(findings, held_endings), retried] {
        merge_findings(report, findings, held);
    }
    for path in slower_paths.into_iter().chain(take(&mut report.slower_paths)) {
        report.add_slower_path(path.reason, path.met);
    }
    result
}

fn merge_findings(report: &mut Report, findings: Vec<String>, mut held: Vec<(usize, String)>) {
    held.sort_by_key(|(at, _)| (*at).min(findings.len()));
    let mut held = held.into_iter().peekable();
    for (slot, finding) in findings.into_iter().enumerate() {
        while let Some((_, line)) = held.next_if(|(at, _)| *at == slot) {
            report.hold_ending(line);
        }
        report.add_finding(finding);
    }
    for (_, line) in held {
        report.hold_ending(line);
    }
}
