use super::{flaky_counts, CheckRules, Narrowing};

#[test]
fn flaky_counts_when_the_check_or_the_caller_allows_it() {
    // Each row: the check's flaky_ok, the caller's --flaky-ok, whether flaky counts as proven.
    let rows = [(false, false, false), (true, false, true), (false, true, true), (true, true, true)];
    for (check, caller, expected) in rows {
        let rules = CheckRules { flaky_ok: check, ..Default::default() };
        let narrowing = Narrowing { flaky_ok: caller, ..Default::default() };
        assert_eq!(flaky_counts(&rules, &narrowing), expected, "check {check}, caller {caller}");
    }
}
