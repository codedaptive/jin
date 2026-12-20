use super::*;
use cjin_cases::TestKind;

#[test]
fn separates_saved_cases_with_their_reasons_and_estimates() {
    let entry = |id: &str, why: &str| (TestCase {
        id: id.into(), runner: "py".into(), kind: TestKind::Pytest { node: id.into() },
    }, vec![why.to_string()]);
    let a = entry("a", "changed");
    let b = entry("b", "reached");
    let c = entry("c", "read");
    let cases = vec![a.clone(), b.clone(), c.clone()];
    let estimates = vec![Some(3), None, Some(7)];
    for (saved, expected) in [
        (vec![], [(cases.clone(), estimates.clone()), (vec![], vec![])]),
        (vec!["a", "c"], [(vec![b], vec![None]), (vec![a, c], vec![Some(3), Some(7)])]),
        (vec!["a", "b", "c"], [(vec![], vec![]), (cases.clone(), estimates.clone())]),
    ] {
        let saved = saved.into_iter().map(String::from).collect();
        assert_eq!(split_saved(cases.clone(), estimates.clone(), &saved), expected, "{saved:?}");
    }
}
