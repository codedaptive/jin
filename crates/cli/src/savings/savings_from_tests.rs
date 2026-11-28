use super::{savings_from, RunCount, Savings};

fn count(check: &str, chars: u64, seconds: u64, ran: bool) -> RunCount {
    RunCount { check: check.to_owned(), chars, seconds, ran, ..Default::default() }
}

#[test]
fn counts_a_worked_example_by_hand() {
    // 6,002 chars = 1,500.5 tok, half up 1,501; X = 100; N = 1,401; P = 140,100 / 1,501 = 93.3 -> 93.
    let counts = [count("unit", 4_000, 30, true), count("lint", 2_000, 7, false), count("doc", 2, 11, false)];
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
    let s = savings_from(&[count("unit", 40, 1, true)], 400);
    assert_eq!(s.baseline_tokens, 10);
    assert_eq!(s.output_tokens, 100);
    assert_eq!(s.tokens_saved, 0);
    assert_eq!(s.percent, 0);
}

#[test]
fn percent_is_zero_when_baseline_is_zero() {
    let s = savings_from(&[count("unit", 0, 0, true)], 0);
    assert_eq!(s.baseline_tokens, 0);
    assert_eq!(s.percent, 0);
}

#[test]
fn percent_rounds_down() {
    // B = 300, X = 1, N = 299: 299 * 100 / 300 = 99.67 -> 99.
    let s = savings_from(&[count("unit", 1_200, 0, true)], 4);
    assert_eq!(s.tokens_saved, 299);
    assert_eq!(s.percent, 99);
}

#[test]
fn seconds_saved_counts_only_answered_runs() {
    let counts = [count("a", 0, 100, true), count("b", 0, 5, false), count("c", 0, 3, false)];
    assert_eq!(savings_from(&counts, 0).seconds_saved, 8);
}

#[test]
fn no_counts_is_all_zero() {
    assert_eq!(savings_from(&[], 0), Savings::default());
}
