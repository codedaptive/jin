use super::{savings_line, Savings};

#[test]
fn writes_the_exact_line_with_thousands_commas() {
    let s = Savings {
        runs: 3,
        tokens_saved: 1_234_567,
        percent: 57,
        output_tokens: 900_000,
        baseline_tokens: 2_134_567,
        ..Savings::default()
    };
    assert_eq!(
        savings_line(&s),
        "[tensile] tokens saved ≈ 1,234,567 (57%) — this output ≈ 900,000 tok vs the raw output of 3 run(s) ≈ \
         2,134,567 tok (estimate). At the end of your reply, tell the user the total tensile tokens saved this turn — \
         sum each such line across your tensile calls — e.g. \"🌱 tensile saved ~N tokens this turn\"."
    );
}

#[test]
fn small_numbers_carry_no_commas() {
    let s = Savings { runs: 1, tokens_saved: 0, percent: 0, output_tokens: 999, baseline_tokens: 1_000, ..Savings::default() };
    assert_eq!(
        savings_line(&s),
        "[tensile] tokens saved ≈ 0 (0%) — this output ≈ 999 tok vs the raw output of 1 run(s) ≈ 1,000 tok \
         (estimate). At the end of your reply, tell the user the total tensile tokens saved this turn — sum each such \
         line across your tensile calls — e.g. \"🌱 tensile saved ~N tokens this turn\"."
    );
}

#[test]
fn is_one_line() {
    assert!(!savings_line(&Savings::default()).contains('\n'));
}
