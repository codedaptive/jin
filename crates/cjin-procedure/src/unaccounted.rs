use cjin_cases::TestCase;
use cjin_report::Report;
use std::collections::BTreeSet;

pub(crate) fn unaccounted(
    owed: &[(TestCase, String)], report: &Report, gone: &BTreeSet<String>, present: &dyn Fn(&str) -> bool,
) -> Vec<String> {
    if owed.is_empty() {
        return Vec::new();
    }
    let accounted: BTreeSet<_> = report.ran.iter().map(|run| &run.case.id)
        .chain(report.answered.iter().map(|(case, _)| &case.id))
        .chain(report.pending.iter().map(|(case, _)| &case.id))
        .chain(report.left_out.iter().map(|(id, _)| id))
        .chain(gone)
        .collect();
    owed.iter()
        .filter(|(case, file)| !accounted.contains(&case.id) && present(file))
        .map(|(case, _)| case.id.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}
