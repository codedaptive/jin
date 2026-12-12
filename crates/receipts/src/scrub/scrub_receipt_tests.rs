use std::collections::BTreeMap;
use std::path::PathBuf;

use serde_json::json;

use crate::receipt::{
    CheckPart, CodePart, FailingTest, LogPart, Outcome, OutsideEntry, OutsideState, Reach, Receipt, TestsPart, TimePart,
    Verdict,
};

use super::{scrub_receipt, ScrubContext};

const TOKEN_NAME: &str = "token=ghp_16C7e42F292c6912E7710c838347Ae178B4a";
// printf '%s' "$TOKEN_NAME" | shasum -a 256, first 16 hex.
const TOKEN_NAME_HASH: &str = "secret-d444f7a93c01db1a";
// printf '%s' 'password=hunter2' | shasum -a 256, first 16 hex.
const PASSWORD_NAME_HASH: &str = "secret-42c842031e73fa74";

fn ctx() -> ScrubContext {
    ScrubContext {
        repo_root: PathBuf::from("/work/repo"),
        host_name: "buildbox-7".into(),
        env_values: vec!["s3cr3tvalue".into()],
    }
}

/// A receipt whose every scrubbed field, and some it must leave alone, holds something the scrub takes out.
fn unscrubbed() -> Receipt {
    Receipt {
        id: String::new(),
        check: CheckPart {
            id: "unit".into(),
            kind: "test".into(),
            level: None,
            definition: json!({"command": "/Users/someone/run.sh buildbox-7"}),
            definition_hash: "ab12".into(),
        },
        code: CodePart {
            before: "c0de".into(),
            after: "beef".into(),
            cover: "whole".into(),
            paths: vec!["src".into()],
            files: BTreeMap::from([("src/a.rs".to_owned(), "d1".to_owned())]),
            commit: Some("a1b2c3d4e5f6a7b8c9d0a1b2c3d4e5f6a7b8c9d0".into()),
            clean: Some(true),
            sealed: false,
            outside: Vec::new(),
            ..Default::default()
        },
        platform: "linux-x86_64".into(),
        tools: BTreeMap::from([("cargo".to_owned(), "1.80.0 (/Users/someone/.cargo/bin/cargo)".to_owned())]),
        machine: "buildbox-7".into(),
        outcome: Outcome { verdict: Verdict::Failed, reason: "1 failed on buildbox-7".into(), exit_code: Some(101) },
        tests: TestsPart {
            passed: 3,
            failed: 1,
            skipped: 0,
            failures: vec![FailingTest {
                name: TOKEN_NAME.into(),
                place: "/work/repo/src/a.rs:3".into(),
                message: "read /Users/someone/x with s3cr3tvalue".into(),
            }],
            list: "0011".into(),
            earlier_list: Some("0022".into()),
            missing: vec!["tests::fine".into(), "password=hunter2".into()],
        },
        flaky: vec![FailingTest {
            name: TOKEN_NAME.into(),
            place: "/work/repo/src/flaky.rs:7".into(),
            message: "read /Users/someone/y with s3cr3tvalue".into(),
        }],
        selection: "all".into(),
        reach: None,
        only: None,
        time: TimePart { started_ms: 1000, wall_seconds: 1.5, cpu_seconds: 0.25, build_seconds: None, load: None, other_load: None },
        durations: None,
        log: LogPart { chars: 10, hash: "ffee".into() },
        build: None,
        signature: None,
    }
}

#[test]
fn failures_flaky_missing_names_reason_and_tools_are_scrubbed_and_nothing_else() {
    let mut expected = unscrubbed();
    expected.tests.failures = vec![FailingTest {
        name: TOKEN_NAME_HASH.into(),
        place: "src/a.rs:3".into(),
        message: "read [path] with [env]".into(),
    }];
    expected.flaky = vec![FailingTest {
        name: TOKEN_NAME_HASH.into(),
        place: "src/flaky.rs:7".into(),
        message: "read [path] with [env]".into(),
    }];
    expected.tests.missing = vec!["tests::fine".into(), PASSWORD_NAME_HASH.into()];
    expected.outcome.reason = "1 failed on [host]".into();
    expected.tools = BTreeMap::from([("cargo".to_owned(), "1.80.0 ([path])".to_owned())]);

    assert_eq!(scrub_receipt(unscrubbed(), &ctx()), expected);
}

#[test]
fn the_definition_machine_and_hashes_stay_as_given() {
    let scrubbed = scrub_receipt(unscrubbed(), &ctx());
    assert_eq!(scrubbed.check.definition, json!({"command": "/Users/someone/run.sh buildbox-7"}));
    assert_eq!(scrubbed.machine, "buildbox-7");
    assert_eq!(scrubbed.code.commit.as_deref(), Some("a1b2c3d4e5f6a7b8c9d0a1b2c3d4e5f6a7b8c9d0"));
    assert_eq!(scrubbed.check.definition_hash, "ab12");
    assert_eq!(scrubbed.code.before, "c0de");
}

#[test]
fn outside_entries_and_their_states_stay_as_given() {
    let outside = vec![OutsideEntry {
        entry: "../lab".into(),
        state: OutsideState::Checkout { commit: "a1b2c3d4".into(), changes_digest: "e3".into() },
    }];
    let mut receipt = unscrubbed();
    receipt.code.outside = outside.clone();
    assert_eq!(scrub_receipt(receipt, &ctx()).code.outside, outside);
}

#[test]
fn a_long_reason_is_cut() {
    let mut receipt = unscrubbed();
    receipt.outcome.reason = "x ".repeat(1500);
    assert_eq!(scrub_receipt(receipt, &ctx()).outcome.reason, format!("{}…", "x ".repeat(1000)));
}

#[test]
fn reach_test_names_and_completeness_are_scrubbed_but_base_and_base_receipt_stay_as_given() {
    let base_receipt = json!({"machine": "buildbox-7", "tests": {"missing": [TOKEN_NAME]}});
    let mut receipt = unscrubbed();
    receipt.reach = Some(Reach {
        base: "a1b2c3d4e5f6a7b8c9d0a1b2c3d4e5f6a7b8c9d0".into(),
        tests: vec!["tests/a.rs".into(), TOKEN_NAME.into()],
        base_receipt: base_receipt.clone(),
        completeness: vec!["/Users/someone/x unreadable".into(), "s3cr3tvalue".into()],
    });
    let expected = Reach {
        base: "a1b2c3d4e5f6a7b8c9d0a1b2c3d4e5f6a7b8c9d0".into(),
        tests: vec!["tests/a.rs".into(), TOKEN_NAME_HASH.into()],
        base_receipt,
        completeness: vec!["[path] unreadable".into(), "[env]".into()],
    };
    assert_eq!(scrub_receipt(receipt, &ctx()).reach, Some(expected));
}

#[test]
fn an_only_runs_test_names_are_scrubbed() {
    let mut receipt = unscrubbed();
    receipt.selection = "only".into();
    receipt.only = Some(vec!["tests::fine".into(), TOKEN_NAME.into(), "password=hunter2".into()]);
    let expected = vec!["tests::fine".to_owned(), TOKEN_NAME_HASH.to_owned(), PASSWORD_NAME_HASH.to_owned()];
    assert_eq!(scrub_receipt(receipt, &ctx()).only, Some(expected));
}
