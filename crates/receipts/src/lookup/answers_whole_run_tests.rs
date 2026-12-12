use serde_json::json;

use crate::receipt::{Reach, RunScope, StoredReceipt, Verdict};

use super::answers_whole_run;
use super::fixture_stored;

const LINUX: &str = "linux-x86_64";

/// A proven receipt stored under `scope`.
fn stored_as(scope: RunScope) -> StoredReceipt {
    StoredReceipt { scope, ..fixture_stored("a1", LINUX, 10, Verdict::Proven) }
}

/// A proven receipt of a reach run stored under `scope`.
fn reach_stored_as(scope: RunScope) -> StoredReceipt {
    let mut stored = stored_as(scope);
    stored.receipt.selection = "reach".into();
    stored.receipt.reach = Some(Reach {
        base: "ba5e".into(),
        tests: Vec::new(),
        base_receipt: json!({}),
        completeness: Vec::new(),
    });
    stored
}

/// A proven receipt of an `--only` run stored under `scope`.
fn only_stored_as(scope: RunScope) -> StoredReceipt {
    let mut stored = stored_as(scope);
    stored.receipt.selection = "only".into();
    stored.receipt.only = Some(vec!["t::a".into()]);
    stored
}

#[test]
fn answers_whole_run_admits_only_a_whole_run_that_can_answer() {
    let mut other_key = stored_as(RunScope::Whole);
    other_key.receipt.check.definition_hash = "cd34".into();
    // Each row: case, the stored receipt, whether it answers a whole run.
    let rows = [
        ("a whole run counts", stored_as(RunScope::Whole), true),
        (
            "a run with no check file counts",
            StoredReceipt { scope: RunScope::NoCheckFile, ..fixture_stored("a1", LINUX, 10, Verdict::Failed) },
            true,
        ),
        ("a failed scope run does not count", stored_as(RunScope::Failed), false),
        ("a reproduce run does not count", stored_as(RunScope::Reproduce), false),
        ("a not available receipt does not count", fixture_stored("a1", LINUX, 10, Verdict::NotAvailable), false),
        ("a reach receipt stored as Reach does not count", reach_stored_as(RunScope::Reach), false),
        ("a reach receipt stored as Whole does not count", reach_stored_as(RunScope::Whole), false),
        ("an only receipt stored as Only does not count", only_stored_as(RunScope::Only), false),
        ("an only receipt stored as Whole does not count", only_stored_as(RunScope::Whole), false),
        ("an only receipt stored as NoCheckFile does not count", only_stored_as(RunScope::NoCheckFile), false),
        ("a whole run under another key still counts", other_key, true),
    ];
    for (case, stored, expected) in rows {
        assert_eq!(answers_whole_run(&stored), expected, "{case}");
    }
}
