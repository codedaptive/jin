// codechi:test zut
use crate::{met_in_order, MetFault};
use std::time::{Duration, Instant};

#[test]
fn met_in_order_sorts_and_keeps_the_first_printed_line() {
    let start = Instant::now();
    for (name, input, expected) in [
        ("time", vec![("a", "tool-failed", 9), ("b", "tool-failed", 2), ("c", "tool-failed", 5)],
            vec![("x: x: b", "tool-failed", 2), ("x: x: c", "tool-failed", 5), ("x: x: a", "tool-failed", 9)]),
        ("tie, temp second", vec![("c", "tool-failed", 2), ("b", "no-temp-folder", 2), ("a", "tool-missing", 2)],
            vec![("x: x: b", "no-temp-folder", 2), ("x: x: c", "tool-failed", 2), ("x: x: a", "tool-missing", 2)]),
        ("tie, temp first", vec![("b", "no-temp-folder", 2), ("a", "tool-failed", 2), ("c", "tool-missing", 2)],
            vec![("x: x: b", "no-temp-folder", 2), ("x: x: a", "tool-failed", 2), ("x: x: c", "tool-missing", 2)]),
        ("same line", vec![("boom", "tool-failed", 5), ("boom", "tool-failed", 2), ("boom", "tool-missing", 9)],
            vec![("x: x: boom", "tool-failed", 2), ("x: x: boom", "tool-missing", 9)]),
    ] {
        let faults: Vec<_> = input.into_iter().map(|(cause, reason, seconds)|
            MetFault::new("x", "x", cause, reason, start + Duration::from_secs(seconds))).collect();
        let actual: Vec<_> = met_in_order(&faults).into_iter()
            .map(|fault| (fault.cause.as_str(), fault.fault.reason.as_str(), fault.met)).collect();
        let expected: Vec<_> = expected.into_iter().map(|(cause, reason, seconds)|
            (cause, reason, start + Duration::from_secs(seconds))).collect();
        assert_eq!(actual, expected, "{name}");
    }
}
