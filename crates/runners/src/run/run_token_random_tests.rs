use super::run_token_random::random;

#[test]
fn run_token_random_differs_between_calls() {
    let rows: [(&str, u128, u128); 2] = [
        ("two successive random(0) calls", random(0), random(0)),
        ("random(0) and random(1)", random(0), random(1)),
    ];
    for (row, first, second) in rows {
        assert_ne!(first, second, "{row}");
    }
}
