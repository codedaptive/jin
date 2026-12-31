// codechi:test zut
use crate::{Report, StopKind};
use std::collections::BTreeSet;

const TOLD: &str = "Jin was told to stop; it ended 1 run and launched nothing more.";
const BOUND: &str = "the bound passed. cut";

#[test]
fn a_real_stop_takes_the_line_from_nothing_or_a_told_or_bound_ending() {
    use StopKind::{Bound, Disputed, Failed, Listing, NotProven, Told};
    let dispute = "zone:a zut: the store refused its receipt: py:t is disputed: a run of the same code did not pass.";
    for (label, prior_line, prior_kind, findings, kind, offered, returned, line, stop_kind, expected_findings, exit, kept) in [
        ("an empty line is taken", None, None, vec![], Failed, "ran fail t", None, "ran fail t", vec![Failed], vec![], 5, None),
        ("a told line is displaced into findings", Some(TOLD), Some(Told), vec!["earlier"], Failed, "ran fail t", None,
            "ran fail t", vec![Told, Failed], vec!["earlier", TOLD], 1, None),
        ("a bound line is displaced into findings", Some(BOUND), Some(Bound), vec![], Listing, "a does not list", None,
            "a does not list", vec![Bound, Listing], vec![BOUND], 1, None),
        ("a body reading like the told line does not stand in for it", Some(TOLD), Some(Told), vec![TOLD], NotProven, "not proven", None,
            "not proven", vec![Told, NotProven], vec![TOLD, TOLD], 1, None),
        ("a dispute displaces a told line into findings", Some(TOLD), Some(Told), vec![], Disputed, dispute, None,
            dispute, vec![Told, Disputed], vec![TOLD], 1, None),
        ("a told kind with no line is displaced", None, Some(Told), vec![], Failed, "ran fail t", None,
            "ran fail t", vec![Told, Failed], vec![], 1, None),
        ("an earlier failure keeps the line", Some("ran fail u"), Some(Failed), vec![], Listing, "a does not list", Some("a does not list"),
            "ran fail u", vec![Failed], vec![], 5, Some(true)),
        ("an earlier listing keeps the line", Some("a does not list"), Some(Listing), vec![], NotProven, "not proven", Some("not proven"),
            "a does not list", vec![Listing], vec![], 5, Some(true)),
        ("a line with no kind is kept", Some("old stop"), None, vec![], Failed, "ran fail t", Some("ran fail t"),
            "old stop", vec![], vec![], 5, Some(true)),
    ] {
        let mut report = Report {
            exit: 5,
            stop_line: prior_line.map(String::from),
            stop_kind: prior_kind.into_iter().collect(),
            stop_kept: Some(true),
            findings: findings.into_iter().map(String::from).collect(),
            ..Report::default()
        };
        assert_eq!(report.real_stop(kind, offered.to_owned()).as_deref(), returned, "{label}");
        assert_eq!(report.stop_line.as_deref(), Some(line), "{label}");
        assert_eq!(report.stop_kind, BTreeSet::from_iter(stop_kind), "{label}");
        assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), expected_findings, "{label}");
        assert_eq!(report.exit, exit, "{label}");
        assert_eq!(report.stop_kept, kept, "{label}");
    }
}
