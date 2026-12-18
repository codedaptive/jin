use cjin_cases::TestCase;
use cjin_report::Report;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn ran_left_out(
    report: &mut Report,
    read: &[(TestCase, String)],
    files: &BTreeMap<String, String>,
) -> BTreeSet<String> {
    let mut taken = BTreeSet::new();
    for (case, path) in read {
        taken.insert(files.get(&case.id).cloned().unwrap_or_else(|| case.file()));
        report.left_out.push((case.id.clone(), path.clone()));
    }
    taken
}
