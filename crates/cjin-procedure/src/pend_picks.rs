use cjin_cases::TestCase;
use cjin_report::Report;
use std::collections::BTreeSet;

pub(crate) fn pend_picks(picks: Vec<(TestCase, Vec<String>)>, report: &mut Report) {
    let mut named: BTreeSet<String> = report.pending.iter().map(|(case, _)| &case.id)
        .chain(report.answered.iter().map(|(case, _)| &case.id))
        .chain(report.left_out.iter().map(|(test, _)| test))
        .cloned().collect();
    report.pending.extend(picks.into_iter().filter(|(case, _)| named.insert(case.id.clone())));
}
