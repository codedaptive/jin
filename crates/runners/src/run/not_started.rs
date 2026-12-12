use receipts::Outcome;

use super::CheckRun;

pub(crate) fn not_started(outcome: Outcome, code_before: Option<String>) -> CheckRun {
    CheckRun {
        outcome,
        entries: Vec::new(),
        tests_not_counted: false,
        report: None,
        other_load: None,
        test_times: Vec::new(),
        code_before,
        code_after: None,
        missing: Vec::new(),
        results_file: None,
        moved_results: None,
    }
}
