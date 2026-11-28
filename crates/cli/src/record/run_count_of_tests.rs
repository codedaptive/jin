use receipts::{DurationWord, Durations, Receipt, Verdict};

use super::fixture_receipt::receipt;
use super::run_count_of;
use crate::savings::RunCount;

/// The id `fixture_receipt::receipt` gives every receipt it builds.
const FIXTURE_ID: &str = "0123456789abcdef";

/// `fixture_receipt::receipt` with durations whose wall is `wall` and whose other times are not observed.
fn with_wall(wall: DurationWord, wall_seconds: f64, chars: u64) -> Receipt {
    let durations = Durations { wall, cpu: DurationWord::NotObserved, build: DurationWord::NotObserved };
    Receipt { durations: Some(durations), ..receipt(Verdict::Proven, "", wall_seconds, chars) }
}

#[test]
fn run_count_of_counts_the_receipts_log_start_and_wall() {
    let expected = |chars, wall_seconds, ran| RunCount {
        check: "unit".into(),
        chars,
        started_ms: 1,
        wall_seconds,
        ran,
        receipt: FIXTURE_ID.into(),
    };
    let rows = [
        ("no durations: the wall is measured", receipt(Verdict::Proven, "", 41.4, 1234), true, expected(1234, Some(41.4), true)),
        ("an empty log", receipt(Verdict::Proven, "", 0.0, 0), false, expected(0, Some(0.0), false)),
        ("wall not observed", with_wall(DurationWord::NotObserved, 9.0, 77), false, expected(77, None, false)),
        ("wall pending", with_wall(DurationWord::Pending, 9.0, 77), false, expected(77, None, false)),
    ];
    for (name, receipt, ran, expected) in rows {
        assert_eq!(run_count_of(&receipt, ran), expected, "{name}");
    }
}
