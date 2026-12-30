use cjin_cases::TestCase;
use cjin_report::Report;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

pub(crate) fn ran_left_out(
    report: &mut Report,
    read: &mut [(TestCase, String, Instant)],
    files: &BTreeMap<String, String>,
) -> BTreeSet<String> {
    read.sort_by_key(|(_, _, met)| *met);
    let mut taken = BTreeSet::new();
    for (case, path, _) in read.iter() {
        taken.insert(files.get(&case.id).cloned().unwrap_or_else(|| case.file()));
        report.left_out.push((case.id.clone(), path.clone()));
    }
    taken
}
