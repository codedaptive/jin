use super::{verdict_answers, Verdict};

#[test]
fn proven_and_failed_answer() {
    assert!(verdict_answers(Verdict::Proven));
    assert!(verdict_answers(Verdict::Failed));
}

#[test]
fn the_other_verdicts_never_answer() {
    for verdict in [Verdict::NoTests, Verdict::Hung, Verdict::Broken, Verdict::NotAvailable] {
        assert!(!verdict_answers(verdict), "{verdict:?}");
    }
}
