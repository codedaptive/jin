use super::{savings_from, RunCount, Savings};

fn count(check: &str, chars: u64, ran: bool) -> RunCount {
    RunCount { check: check.to_owned(), chars, ran, ..Default::default() }
}

fn timed(started_ms: u64, wall_seconds: Option<f64>, ran: bool) -> RunCount {
    RunCount { check: "c".to_owned(), started_ms, wall_seconds, ran, ..Default::default() }
}

#[test]
fn counts_a_worked_example_by_hand() {
    // 6,002 chars = 1,500.5 tok, half up 1,501; X = 100; N = 1,401; P = 140,100 / 1,501 = 93.3 -> 93.
    // Seconds: lint [0, 7 s] and doc [10 s, 21 s] are disjoint, 7 + 11 = 18; unit ran, so it counts nothing.
    let counts = [
        RunCount { started_ms: 0, wall_seconds: Some(30.0), ..count("unit", 4_000, true) },
        RunCount { started_ms: 0, wall_seconds: Some(7.0), ..count("lint", 2_000, false) },
        RunCount { started_ms: 10_000, wall_seconds: Some(11.0), ..count("doc", 2, false) },
    ];
    let s = savings_from(&counts, 400);
    assert_eq!(
        s,
        Savings {
            runs: 3,
            runs_made: 1,
            runs_answered: 2,
            baseline_chars: 6_002,
            output_chars: 400,
            baseline_tokens: 1_501,
            output_tokens: 100,
            tokens_saved: 1_401,
            percent: 93,
            seconds_saved: 18,
        }
    );
}

#[test]
fn saved_floors_at_zero_when_output_exceeds_baseline() {
    let s = savings_from(&[count("unit", 40, true)], 400);
    assert_eq!(s.baseline_tokens, 10);
    assert_eq!(s.output_tokens, 100);
    assert_eq!(s.tokens_saved, 0);
    assert_eq!(s.percent, 0);
}

#[test]
fn percent_is_zero_when_baseline_is_zero() {
    let s = savings_from(&[count("unit", 0, true)], 0);
    assert_eq!(s.baseline_tokens, 0);
    assert_eq!(s.percent, 0);
}

#[test]
fn percent_rounds_down() {
    // B = 300, X = 1, N = 299: 299 * 100 / 300 = 99.67 -> 99.
    let s = savings_from(&[count("unit", 1_200, true)], 4);
    assert_eq!(s.tokens_saved, 299);
    assert_eq!(s.percent, 99);
}

#[test]
fn seconds_saved_is_the_union_of_the_answered_walls() {
    let rows: [(&str, Vec<RunCount>, u64); 7] = [
        ("two disjoint walls sum", vec![timed(0, Some(5.0), false), timed(10_000, Some(3.0), false)], 8),
        ("two overlapping walls count once", vec![timed(0, Some(10.0), false), timed(5_000, Some(10.0), false)], 15),
        ("one wall inside another", vec![timed(0, Some(20.0), false), timed(5_000, Some(5.0), false)], 20),
        ("a wall not measured counts nothing", vec![timed(0, Some(4.0), false), timed(10_000, None, false)], 4),
        ("a run this call made counts nothing", vec![timed(0, Some(100.0), true), timed(200_000, Some(5.0), false)], 5),
        ("rounds once over the union", vec![timed(0, Some(1.4), false), timed(10_000, Some(1.4), false)], 3),
        ("rounds half up", vec![timed(0, Some(2.5), false)], 3),
    ];
    for (name, counts, expected) in rows {
        assert_eq!(savings_from(&counts, 0).seconds_saved, expected, "{name}");
    }
}

#[test]
fn no_counts_is_all_zero() {
    assert_eq!(savings_from(&[], 0), Savings::default());
}
