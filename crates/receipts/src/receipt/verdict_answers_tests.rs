use super::{verdict_answers, Verdict};

#[test]
fn proven_failed_and_flaky_answer() {
    for verdict in [Verdict::Proven, Verdict::Failed, Verdict::Flaky] {
        assert!(verdict_answers(verdict), "{verdict:?}");
    }
}

#[test]
fn the_other_verdicts_never_answer() {
    for verdict in [Verdict::NoTests, Verdict::Hung, Verdict::Broken, Verdict::NotAvailable] {
        assert!(!verdict_answers(verdict), "{verdict:?}");
    }
}
