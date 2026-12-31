// codechi:test zut
use std::time::{Duration, Instant};

#[test]
fn orders_entries_by_moment() {
    let t = Instant::now();
    let mut failures = Vec::new();
    for (case, entries, expected) in [
        ("none", vec![], vec![]),
        ("timed in moment order", vec![(Some(t + Duration::from_secs(2)), "c"), (Some(t), "a"), (Some(t + Duration::from_secs(1)), "b")], vec!["a", "b", "c"]),
        ("a tie keeps the order given", vec![(Some(t), "y"), (Some(t), "x")], vec!["y", "x"]),
        ("no moment comes last, in the order given", vec![(None, "n1"), (Some(t + Duration::from_secs(1)), "b"), (None, "n2"), (Some(t), "a")], vec!["a", "b", "n1", "n2"]),
    ] {
        let checked = std::panic::catch_unwind(|| {
            let entries = entries.into_iter().map(|(moment, text)| (moment, text.to_owned()));
            assert_eq!(super::by_moment::by_moment(entries), expected, "{case}");
        });
        if checked.is_err() { failures.push(case); }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}
