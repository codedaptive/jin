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
