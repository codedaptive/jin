use super::old_enough;

/// A case: its name, the time it was made, now, the age, and whether it is old enough to go.
struct Row {
    case: &'static str,
    at_ms: u64,
    now_ms: u64,
    max_age_ms: u64,
    expected: bool,
}

#[test]
fn old_enough_is_true_only_past_the_age() {
    let rows = [
        Row { case: "just under the age", at_ms: 1_000, now_ms: 1_999, max_age_ms: 1_000, expected: false },
        Row { case: "exactly at the age", at_ms: 1_000, now_ms: 2_000, max_age_ms: 1_000, expected: false },
        Row { case: "just over the age", at_ms: 1_000, now_ms: 2_001, max_age_ms: 1_000, expected: true },
        Row { case: "at 0 is no time", at_ms: 0, now_ms: 5_000, max_age_ms: 1_000, expected: false },
        Row { case: "a time after now", at_ms: 3_000, now_ms: 2_000, max_age_ms: 0, expected: false },
        Row { case: "age 0, made a ms ago", at_ms: 1_999, now_ms: 2_000, max_age_ms: 0, expected: true },
        Row { case: "age 0, made now", at_ms: 2_000, now_ms: 2_000, max_age_ms: 0, expected: false },
    ];
    for row in rows {
        assert_eq!(old_enough(row.at_ms, row.now_ms, row.max_age_ms), row.expected, "{}", row.case);
    }
}
