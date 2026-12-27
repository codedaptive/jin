use super::{repeat_line::repeat_line, ProveArgs};

#[test]
fn repeat_command() {
    let mut failures = Vec::new();
    for (words, remaining, total_unknown, roots, expected) in [
        (vec!["--level", "zut"], 2, false, vec![], Some("2 tests are left to run; repeat: cjin prove --level zut")),
        (vec!["--level", "zut", "--full", "--because", "new tool"], 3, false, vec![],
            Some("3 tests are left to run; repeat: cjin prove --level zut --full --because \"new tool\"")),
        (vec!["--level", "zut"], 0, false, vec!["py:b"], Some("how many tests are left to run is not yet known; repeat: cjin prove --level zut")),
        (vec!["--level", "zut"], 0, true, vec![], Some("how many tests are left to run is not yet known; repeat: cjin prove --level zut")),
        (vec!["--level", "zut"], 2, true, vec![], Some("how many tests are left to run is not yet known; repeat: cjin prove --level zut")),
        (vec!["--level", "zut"], 2, false, vec!["py:b"], Some("how many tests are left to run is not yet known; repeat: cjin prove --level zut")),
        (vec!["--level", "zut"], 0, false, vec![], None),
    ] {
        let args = ProveArgs { words: words.into_iter().map(String::from).collect(), ..Default::default() };
        let report = cjin_report::Report {
            remaining, total_unknown,
            bound_left: cjin_report::BoundLeft { roots: roots.into_iter().map(String::from).collect(), tests: vec![] },
            ..Default::default()
        };
        let actual = repeat_line(&args, &report);
        if actual.as_deref() != expected {
            failures.push(format!("remaining={remaining} total_unknown={total_unknown} bound_left={:?}: expected {expected:?}, got {actual:?}", report.bound_left));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
