use receipts::Verdict;

use super::fixture_receipt::receipt;
use super::run_count_of;
use crate::savings::RunCount;

/// The id `fixture_receipt::receipt` gives every receipt it builds.
const FIXTURE_ID: &str = "0123456789abcdef";

#[test]
fn run_count_of_counts_the_receipts_log_and_seconds() {
    let rows = [
        ("a run this call made", 41.4, 1234, true, RunCount { check: "unit".into(), chars: 1234, seconds: 41, ran: true, receipt: FIXTURE_ID.into() }),
        ("an answer, half rounds up", 2.5, 77, false, RunCount { check: "unit".into(), chars: 77, seconds: 3, ran: false, receipt: FIXTURE_ID.into() }),
        ("an empty log", 0.0, 0, false, RunCount { check: "unit".into(), chars: 0, seconds: 0, ran: false, receipt: FIXTURE_ID.into() }),
    ];
    for (name, wall, chars, ran, expected) in rows {
        assert_eq!(run_count_of(&receipt(Verdict::Proven, "", wall, chars), ran), expected, "{name}");
    }
}
