use receipts::Verdict;

use super::CheckRun;

#[test]
fn default_is_a_run_with_no_verdict() {
    let run = CheckRun::default();
    assert_eq!(run.outcome.verdict, Verdict::Broken);
    assert_eq!(run.outcome.reason, "");
    assert_eq!(run.outcome.exit_code, None);
    assert!(run.entries.is_empty());
    assert!(run.report.is_none());
    assert_eq!(run.code_before, None);
    assert_eq!(run.code_after, None);
    assert!(run.missing.is_empty());
    assert_eq!(run.results_file, None);
    assert_eq!(run.moved_results, None);
}
