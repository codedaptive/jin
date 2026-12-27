// codechi:test zut
use crate::result_stop;
use cjin_report::{Report, StopKind};
use std::collections::BTreeSet;

#[test]
fn a_listing_result_ends_on_its_last_line_and_names_the_earlier_ones() {
    for (label, prior, known, text, stop, kind, findings) in [
        ("a one-line result", None, vec![], "a does not compile", "a does not compile", StopKind::Listing, vec![]),
        ("a multi-line result", None, vec![], "a/x.py is gone\nrestore it\na/x.py is gone\na does not compile",
            "a does not compile", StopKind::Listing, vec!["a/x.py is gone", "restore it"]),
        ("an existing real stop kept", Some(("b does not compile", StopKind::Listing)), vec![],
            "a/x.py is gone\na does not compile", "b does not compile", StopKind::Listing,
            vec!["a/x.py is gone", "a does not compile"]),
        ("a listing failure placed as the command's stop findings placed it", Some(("b does not compile", StopKind::Listing)),
            vec!["a/x.py is gone"], "a/x.py is gone\nb does not compile\na does not compile", "b does not compile",
            StopKind::Listing, vec!["a/x.py is gone", "a does not compile"]),
    ] {
        let mut report = Report {
            exit: 1,
            stop_line: prior.map(|(line, _)| line.to_owned()),
            stop_kind: prior.map(|(_, kind)| kind).into_iter().collect(),
            findings: known.into_iter().map(String::from).collect(),
            ..Report::default()
        };
        result_stop(&mut report, text);
        assert_eq!(report.stop_line.as_deref(), Some(stop), "{label}");
        assert_eq!(report.stop_kind, BTreeSet::from([kind]), "{label}");
        assert_eq!(report.findings, findings, "{label}");
        let shown = report.text();
        assert_eq!(shown.lines().last(), Some(stop), "{label}: {shown}");
    }
}
