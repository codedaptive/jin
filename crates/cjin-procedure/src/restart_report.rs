use cjin_report::Report;
use std::collections::HashSet;

pub(crate) fn saved_ids(report: &Report) -> Vec<String> {
    let mut seen = HashSet::new();
    report.saved.iter()
        .chain(report.ran.iter().map(|run| &run.result_id).filter(|id| !id.is_empty()))
        .filter(|id| seen.insert(id.as_str()))
        .cloned()
        .collect()
}

pub(crate) fn restart_report(report: &mut Report) -> Report {
    let old = std::mem::take(report);
    report.saved = saved_ids(&old);
    old
}
