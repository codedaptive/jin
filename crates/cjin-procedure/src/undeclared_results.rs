use crate::scope::Scope;
use cjin_cases::TestCase;
use cjin_nodes::ROOT;
use cjin_report::{Answer, Ran};
use cjin_store::HeldTest;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn undeclared_results(scope: &Scope, level: &str, files: &BTreeMap<String, String>, ran: &[Ran],
    answered: &[(TestCase, Answer)]) -> Vec<HeldTest> {
    let mut seen = BTreeSet::new();
    let runs = ran.iter().map(|r| (&r.case.id, &r.result_id, &r.outcome));
    let answers = answered.iter().map(|(case, a)| (&case.id, &a.result_id, &a.outcome));
    runs.chain(answers).filter_map(|(test, result, outcome)| {
        let file = files.get(test)?;
        if outcome == "skipped" || !scope.undeclared.contains(file) || !scope.runs_undeclared(ROOT, level, file) || !seen.insert(test) {
            return None;
        }
        Some(HeldTest { test: test.clone(), result: result.clone(), outcome: outcome.clone() })
    }).collect()
}
