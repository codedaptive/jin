use super::SavingsLine;

const ASK: &str = " At the end of your reply, tell the user the total ccjin tokens saved this turn.";

#[test]
fn reads_the_line_with_thousands_commas_and_the_ask_after_it() {
    let line = format!(
        "[ccjin] tokens saved ≈ 526,660 (97%) — this output ≈ 13,592 tok vs the raw output of 2 run(s) ≈ 540,252 tok (estimate).{ASK}"
    );
    assert_eq!(SavingsLine::parse(&line), Some(SavingsLine { n: 526_660, p: 97, x: 13_592, k: 2, b: 540_252 }));
}

#[test]
fn reads_small_numbers() {
    let line = "[ccjin] tokens saved ≈ 0 (0%) — this output ≈ 12 tok vs the raw output of 1 run(s) ≈ 9 tok (estimate).";
    assert_eq!(SavingsLine::parse(line), Some(SavingsLine { n: 0, p: 0, x: 12, k: 1, b: 9 }));
}

#[test]
fn other_lines_are_none() {
    for line in [
        "",
        "demo  test  proven  2 tests",
        "[temperare] tokens saved ≈ 1 (5%) — this output ≈ 1 tok vs the raw output of 1 engine run(s) ≈ 2 tok (estimate).",
        "[ccjin] tokens saved ≈ 1 (5%) — this output ≈ 1 tok vs the raw output of 1 run(s) ≈ 2 tok",
        "[ccjin] tokens saved ≈ (5%) — this output ≈ 1 tok vs the raw output of 1 run(s) ≈ 2 tok (estimate).",
        "[ccjin] tokens saved ≈ ,1 (5%) — this output ≈ 1 tok vs the raw output of 1 run(s) ≈ 2 tok (estimate).",
    ] {
        assert_eq!(SavingsLine::parse(line), None, "{line}");
    }
}
