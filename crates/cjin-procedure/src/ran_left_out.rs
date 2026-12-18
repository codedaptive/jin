use crate::read_left_out::read_left_out;
use cjin_cases::TestCase;
use cjin_report::Report;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn take_left_out(
    report: &mut Report,
    from: usize,
    files: &BTreeMap<String, String>,
    left_out: &BTreeSet<String>,
) -> BTreeSet<String> {
    let file = |case: &TestCase| files.get(&case.id).cloned().unwrap_or_else(|| case.file());
    let mut paths = BTreeMap::new();
    for run in &report.ran[from..] {
        if let Some(path) = read_left_out(&run.reads, left_out) {
            paths.entry(file(&run.case)).or_insert(path);
        }
    }
    if paths.is_empty() {
        return BTreeSet::new();
    }
    for run in report.ran.split_off(from) {
        if let Some(path) = paths.get(&file(&run.case)) {
            report.left_out.push((run.case.id, path.clone()));
        } else {
            report.ran.push(run);
        }
    }
    paths.into_keys().collect()
}
