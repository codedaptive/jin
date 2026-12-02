//! show_fixture: a test fixture, not product code. The receipts the `ccjin show` tests print: one failed, one proven
//! with every optional fact left out.
use std::collections::BTreeMap;

use receipts::{CheckPart, CodePart, FailingTest, LogPart, Outcome, Receipt, TestsPart, TimePart, Verdict};
use serde_json::json;

/// The proven receipt when `proven`, else the failed one.
pub(crate) fn show_fixture(proven: bool) -> Receipt {
    if proven {
        proven_receipt()
    } else {
        failed()
    }
}

/// The spec's example: a failed receipt with two failing tests (one without a message) and gone tests.
// Every field is set today; the base keeps this literal building when receipts adds a field.
#[allow(clippy::needless_update)]
fn failed() -> Receipt {
    Receipt {
        id: "8b21d04c7e11a3f2".into(),
        check: CheckPart {
            id: "search-unit".into(),
            kind: "test".into(),
            level: Some("unit".into()),
            definition: json!({"run": ["cargo", "test"]}),
            definition_hash: "ab12".into(),
        },
        code: CodePart {
            before: "c0de".into(),
            after: "c0de".into(),
            cover: "declared".into(),
            paths: vec!["search/".into(), "Cargo.lock".into()],
            files: BTreeMap::new(),
            commit: Some("abc123".into()),
            clean: Some(true),
            sealed: false,
            ..Default::default()
        },
        platform: "macos-arm64".into(),
        tools: BTreeMap::from([("rustc".to_owned(), "1.80.0".to_owned()), ("cargo".to_owned(), "1.80.0".to_owned())]),
        machine: "m-1a2b".into(),
        outcome: Outcome { verdict: Verdict::Failed, reason: "2 tests failed".into(), exit_code: Some(101) },
        tests: TestsPart {
            passed: 86,
            failed: 2,
            skipped: 0,
            failures: vec![
                FailingTest {
                    name: "test_date_range_is_inclusive".into(),
                    place: "search/tests/test_filters.py:57".into(),
                    message: "assert 3 == 4".into(),
                },
                FailingTest { name: "t_quiet".into(), place: "search/lib.rs:9".into(), message: String::new() },
            ],
            list: "0011".into(),
            earlier_list: Some("0010".into()),
            missing: vec!["t_old".into(), "t_older".into()],
        },
        selection: "all".into(),
        time: TimePart { started_ms: 1, wall_seconds: 1.0, cpu_seconds: 1.0, build_seconds: None, load: None },
        log: LogPart { chars: 5120, hash: "ffee".into() },
        ..Default::default()
    }
}

/// A proven receipt with no level, reason, exit code, commit, clean state, paths, tools or command words, whose
/// code moved during the run.
// The rest keeps this CodePart literal building when CodePart gains a field.
#[allow(clippy::needless_update)]
fn proven_receipt() -> Receipt {
    let mut r = failed();
    r.id = "0123456789abcdef".into();
    r.check.level = None;
    r.check.definition = json!({"run": "cargo test"});
    r.code = CodePart {
        before: "c0de".into(),
        after: "beef".into(),
        cover: "whole".into(),
        paths: vec![],
        files: BTreeMap::new(),
        commit: None,
        clean: None,
        sealed: true,
        ..Default::default()
    };
    r.tools = BTreeMap::new();
    r.outcome = Outcome { verdict: Verdict::Proven, reason: String::new(), exit_code: None };
    r.tests = TestsPart {
        passed: 3,
        failed: 0,
        skipped: 1,
        failures: vec![],
        list: "0011".into(),
        earlier_list: None,
        missing: vec![],
    };
    r.log.chars = 0;
    r
}
