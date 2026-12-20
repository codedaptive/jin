use cjin_cases::TestCase;
use cjin_report::Report;
use std::collections::BTreeSet;

pub(crate) fn ran_left_out(
    report: &mut Report,
    read: &[(TestCase, String)],
) -> BTreeSet<String> {
    let mut taken = BTreeSet::new();
    for (case, path) in read {
        taken.insert(path.clone());
        report.left_out.push((case.id.clone(), path.clone()));
    }
    taken
}
