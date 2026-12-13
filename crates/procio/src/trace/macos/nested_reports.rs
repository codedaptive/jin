//! A surrounding Jin trace keeps the reports of its whole process tree.
use super::report_record::ReportRecord;
use super::run_traced_macos::read_reports;
use std::collections::BTreeSet;
use std::path::Path;

/// Reads only this run's process tree from the outer trace. A missing start record still means unseen.
/// The outer run retains every report, including those used by this run.
pub(super) fn nested_reports(root: u32) -> Vec<(u32, Vec<ReportRecord>)> {
    let Some(dir) = std::env::var_os("JIN_TRACE_DIR") else { return Vec::new() };
    let mut reports = read_reports(Path::new(&dir));
    let parent = std::process::id();
    let started = reports
        .iter()
        .any(|(pid, records)| *pid == root && matches!(records.first(), Some(ReportRecord::Start {ppid, ..}) if *ppid == parent));
    if !started {
        return Vec::new();
    }
    let mut selected = BTreeSet::from([root]);
    loop {
        let size = selected.len();
        for (pid, records) in &reports {
            if records.iter().any(|record| matches!(record, ReportRecord::Start { ppid, .. } if selected.contains(ppid))) {
                selected.insert(*pid);
            }
            if selected.contains(pid) {
                for record in records {
                    if let ReportRecord::Exec { pid: child, .. } = record {
                        selected.insert(*child);
                    }
                }
            }
        }
        if selected.len() == size {
            break;
        }
    }
    reports.retain(|(pid, _)| selected.contains(pid));
    reports
}
