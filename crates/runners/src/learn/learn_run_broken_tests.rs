use receipts::Verdict;

use super::LearnRun;

#[test]
fn broken_carries_reason_and_nothing_else() {
    let result = LearnRun::broken("could not make the run token /x: denied".to_string());
    assert_eq!(result.run.outcome.verdict, Verdict::Broken);
    assert_eq!(result.run.outcome.reason, "could not make the run token /x: denied");
    assert_eq!(result.run.outcome.exit_code, None);
    assert!(result.run.report.is_none());
    assert!(result.left_out.is_empty());
    assert!(result.ignored.is_empty());
    assert!(result.unseen.is_empty());
    assert_eq!(result.read_error, None);
}
