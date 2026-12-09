use super::recorded_runs::*;
use super::stats_counts::stats_counts;
use crate::text::RunLog;

/// A row: its case, the output, and the (count, word) pairs expected.
type Row = (&'static str, String, Vec<(u64, &'static str)>);

#[test]
fn reads_each_count_of_each_stats_line() {
    let rows: Vec<Row> = vec![
        ("padded", ROWS_VERBOSE.to_string(), vec![(1, "failed"), (1, "passed"), (1, "skipped")]),
        ("through colour", ROWS_COLOUR.to_string(), vec![(1, "failed"), (1, "passed"), (1, "skipped")]),
        ("-q, no padding", PASS_QUIET.to_string(), vec![(1, "passed")]),
        ("xpassed and error", SETUP_ERROR_VERBOSE.to_string(), vec![(1, "passed"), (1, "xpassed"), (1, "error")]),
        ("no tests ran holds no count", NO_TESTS.to_string(), vec![]),
        ("a long run's clock", "===== 3 passed in 61.20s (0:01:01) =====\n".to_string(), vec![(3, "passed")]),
        (
            "two sessions",
            format!("{NO_TESTS}{SKIP_VERBOSE}{PASS_QUIET}"),
            vec![(1, "skipped"), (1, "passed")],
        ),
        ("prose with in", "waited in line for 2 hours\nmade 3 calls in 5s\n".to_string(), vec![]),
    ];
    for (case, output, expected) in rows {
        let expected: Vec<(u64, String)> = expected.into_iter().map(|(n, word)| (n, word.to_string())).collect();
        assert_eq!(stats_counts(&RunLog::text(&output)), expected, "{case}");
    }
}
