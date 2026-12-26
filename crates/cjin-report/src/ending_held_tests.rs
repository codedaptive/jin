// codechi:test zut
use crate::{Report, StopKind};

#[test]
fn an_ending_is_held_while_a_told_or_bound_kind_has_no_real_stop_over_it() {
    use StopKind::{Bound, Failed, Listing, Told};
    for (label, kinds, line, expected) in [
        ("bound with its line", vec![Bound], Some("the bound passed. cut"), true),
        ("told with its line", vec![Told], Some("told"), true),
        ("told and bound", vec![Told, Bound], Some("told"), true),
        ("bound with no line", vec![Bound], None, true),
        ("a failure took the line from told", vec![Told, Failed], Some("ran fail t"), false),
        ("a listing stop alone", vec![Listing], Some("a does not list"), false),
        ("a line with no kind", vec![], Some("old stop"), false),
        ("no stop at all", vec![], None, false),
    ] {
        let report = Report {
            stop_line: line.map(String::from), stop_kind: kinds.into_iter().collect(), ..Report::default()
        };
        assert_eq!(report.ending_held(), expected, "{label}");
    }
}
