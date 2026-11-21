use super::{summary_line, CheckReport, Verdict};

fn with(verdicts: &[Verdict]) -> Vec<CheckReport> {
    verdicts.iter().map(|&verdict| CheckReport { verdict, ..CheckReport::default() }).collect()
}

#[test]
fn s5_summary() {
    let checks = with(&[Verdict::Proven, Verdict::Failed, Verdict::NotAvailable]);
    assert_eq!(summary_line(&checks), "3 checks: 1 proven, 1 failed, 1 not available");
}

#[test]
fn one_check_is_singular() {
    assert_eq!(summary_line(&with(&[Verdict::Hung])), "1 check: 1 hung");
}

#[test]
fn verdicts_in_verdict_order_whatever_the_check_order() {
    let checks = with(&[
        Verdict::Unproven,
        Verdict::NotAvailable,
        Verdict::Broken,
        Verdict::Proven,
        Verdict::Hung,
        Verdict::NoTests,
        Verdict::Failed,
        Verdict::Proven,
    ]);
    assert_eq!(
        summary_line(&checks),
        "8 checks: 2 proven, 1 failed, 1 no tests, 1 hung, 1 broken, 1 not available, 1 unproven"
    );
}
