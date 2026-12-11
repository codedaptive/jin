use super::{summary_line, CheckReport, Verdict};
use receipts::Verdict as R;

fn with(verdicts: &[Verdict]) -> Vec<CheckReport> {
    verdicts.iter().map(|&verdict| CheckReport { verdict, ..CheckReport::default() }).collect()
}

#[test]
fn s5_summary() {
    let checks = with(&[Verdict::Receipt(R::Proven), Verdict::Receipt(R::Failed), Verdict::Receipt(R::NotAvailable)]);
    assert_eq!(summary_line(&checks), "3 checks: 1 proven, 1 failed, 1 not available");
}

#[test]
fn one_check_is_singular() {
    assert_eq!(summary_line(&with(&[Verdict::Receipt(R::Hung)])), "1 check: 1 hung");
    assert_eq!(summary_line(&with(&[Verdict::Receipt(R::Flaky)])), "1 check: 1 flaky");
}

#[test]
fn verdicts_in_verdict_order_whatever_the_check_order() {
    let checks = with(&[
        Verdict::Unproven,
        Verdict::Disputed,
        Verdict::Receipt(R::NotAvailable),
        Verdict::Receipt(R::Broken),
        Verdict::Receipt(R::Proven),
        Verdict::Receipt(R::Hung),
        Verdict::Receipt(R::NoTests),
        Verdict::Receipt(R::Failed),
        Verdict::Receipt(R::Flaky),
        Verdict::Receipt(R::Proven),
    ]);
    assert_eq!(
        summary_line(&checks),
        "10 checks: 2 proven, 1 failed, 1 flaky, 1 no tests, 1 hung, 1 broken, 1 not available, 1 disputed, 1 unproven"
    );
}
