use super::libtest_section::LibtestSection;
use crate::TestOutcome::{Failed, Passed};

#[test]
fn settles_only_results_supported_by_the_list_or_counts() {
    let missing = Some("outcome not read: no test result counts for this binary");
    let mismatch = Some("outcome not read: the test result counts do not match the tests read");
    let both = [("a", (2, 0)), ("b", (2, 1))];
    let rows = [
        ("counts agree", Some(1), &both[..], Some((3, 1)), vec![], (3, 1),
            vec![("a", Passed, None, (2, 0)), ("b", Passed, None, (2, 1))]),
        ("listed failure", Some(2), &both, Some((2, 2)), vec!["a"], (2, 2),
            vec![("a", Failed, None, (2, 0)), ("b", Passed, None, (2, 1))]),
        ("no summary", None, &both, None, vec![], (1, 1),
            vec![("a", Failed, missing, (2, 0)), ("b", Failed, missing, (2, 1))]),
        ("counts off", Some(2), &both, Some((1, 2)), vec!["b"], (1, 2),
            vec![("a", Failed, mismatch, (2, 0)), ("b", Failed, None, (2, 1))]),
        ("zero failures in another stretch", Some(0), &both, None, vec![], (1, 1),
            vec![("a", Passed, mismatch, (2, 0)), ("b", Passed, mismatch, (2, 1))]),
        ("nothing waiting", None, &[], None, vec![], (1, 1), vec![]),
    ];
    for (label, binary_failed, waiting, summary, listed, counts, expected) in rows {
        let mut section = LibtestSection {
            summary,
            read: (1, 1),
            listed: listed.into_iter().map(str::to_owned).collect(),
            waiting: waiting.iter().map(|&(name, seen)| (name.to_owned(), seen)).collect(),
            ..LibtestSection::default()
        };
        let settled = section.settle(binary_failed);
        let got: Vec<_> = settled.iter().map(|(n, o, m, s)| (n.as_str(), *o, *m, *s)).collect();
        assert_eq!(got, expected, "{label}");
        assert_eq!(section.read, counts, "{label}");
        assert!(section.waiting.is_empty(), "{label}");
    }
}
