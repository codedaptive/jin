use cjin_report::Report;
use cjin_store::Receipt;
use std::collections::BTreeSet;

pub(crate) fn held_carried(report: &mut Report, id: &str, level: &str, rid: &str,
    old: Option<&Receipt>, new: Option<&Receipt>) {
    let count = new.map_or(0, |receipt| receipt.tests.len());
    if count == 0 {
        report.findings.push(format!("{id} {level} holds with no test: none ran here and none holds a result; receipt {} written.", &rid[..12]));
        return;
    }
    report.findings.push(format!("{id} {level} holds; receipt {} written ({count} tests).", &rid[..12]));

    let (Some(old), Some(new)) = (old, new) else { return };
    let mut candidates: BTreeSet<&str> = old.tests.iter().map(|test| test.test.as_str()).collect();
    for case in report.ran.iter().map(|run| &run.case).chain(report.answered.iter().map(|(case, _)| case)) {
        candidates.remove(case.id.as_str());
    }
    let carried = new.tests.iter().filter(|test| candidates.contains(test.test.as_str())).count();
    if carried > 0 {
        let stands = if new.complete { "every test" } else { "the tests it holds" };
        report.receipts.push(format!("{id} {level}: receipt {} holds ({stands}, {count} tests).", &rid[..12]));
        report.held += carried;
    }
}
