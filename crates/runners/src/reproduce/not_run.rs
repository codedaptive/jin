use receipts::{Outcome, Verdict};

use crate::run::CheckRun;

pub(crate) fn not_run(reason: String) -> CheckRun {
    CheckRun {
        outcome: Outcome { verdict: Verdict::Broken, reason, exit_code: None },
        entries: Vec::new(),
        tests_not_counted: false,
        report: None,
        other_load: None,
        test_times: Vec::new(),
        code_before: None,
        code_after: None,
        missing: Vec::new(),
        results_file: None,
        moved_results: None,
    }
}
