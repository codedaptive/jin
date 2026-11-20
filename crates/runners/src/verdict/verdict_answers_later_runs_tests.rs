use super::Verdict;

#[test]
fn proven_and_failed_answer_later_runs() {
    assert!(Verdict::Proven.answers_later_runs());
    assert!(Verdict::Failed.answers_later_runs());
}

#[test]
fn the_inconclusive_verdicts_do_not() {
    let inconclusive = [
        Verdict::NoTests,
        Verdict::Hung,
        Verdict::Broken { reason: "No space left on device".to_string() },
        Verdict::NotAvailable { tool: "cargo".to_string() },
    ];
    for verdict in inconclusive {
        assert!(!verdict.answers_later_runs(), "{verdict:?}");
    }
}
