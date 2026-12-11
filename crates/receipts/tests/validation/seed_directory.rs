use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use receipts::{
    check_dir, key_of, open_store, seal_receipt, test_list_hash, CheckPart, CodePart, LogPart, Outcome, Receipt,
    ReceiptKey, RunScope, SealedReceipt, TestsPart, TimePart, Verdict,
};
use serde_json::json;
use tempfile::TempDir;

use crate::store::publish_fixture;

pub(crate) const CHECKS: usize = 100;
pub(crate) const PER_CHECK: usize = 20;

/// Fills `<repo>/validation/jin/` with 2,000 receipts written by receipts' own writer: 100 checks
/// (`v1-check-000` to `v1-check-099`) of 20 proven receipts each, every receipt of a check on one key. Returns
/// check `v1-check-000`'s key and the id of its newest receipt (`started_ms` 1_019), the one expected to answer.
///
/// Each check is published into a staging repository of its own and its directory folder copied into `repo`:
/// publishing (`Store::publish_staged`) reads every store copy again and checks every directory file's stamp after
/// every write, so 2,000 publishes into one repository would cost time quadratic in the receipts.
pub fn seed_directory(repo: &Path) -> (ReceiptKey, String) {
    let mut expected = None;
    for c in 0..CHECKS {
        let check = format!("v1-check-{c:03}");
        let staging = TempDir::new().unwrap();
        let mut store = open_store(staging.path()).unwrap();
        for (i, started_ms) in (0..PER_CHECK).zip(1_000..) {
            let (sealed, names) = receipt(&check, i, started_ms);
            let (sealed, published) = publish_fixture(&mut store, &sealed, &names, RunScope::Whole, b"", &json!({})).unwrap();
            assert!(published.shared);
            if c == 0 && i == PER_CHECK - 1 {
                expected = Some((key_of(&sealed.receipt), sealed.receipt.id.clone()));
            }
        }
        let target = check_dir(repo, &check);
        fs::create_dir_all(&target).unwrap();
        for entry in fs::read_dir(check_dir(staging.path(), &check)).unwrap() {
            let entry = entry.unwrap();
            fs::copy(entry.path(), target.join(entry.file_name())).unwrap();
        }
    }
    expected.unwrap()
}

/// Receipt `i` of `check`, proven, started at `started_ms`. Each has a platform of its own, so no publish removes
/// another of the check's 20 receipts, whatever their signatures. The code and
/// the definition hash are fixed, so all of a check's receipts share one key; `seed_directory` passes `started_ms`
/// 1_000 + `i`, which keeps the ids distinct and makes receipt 19 the newest.
fn receipt(check: &str, i: usize, started_ms: u64) -> (SealedReceipt, Vec<String>) {
    let names = vec!["suite::one".to_owned(), "suite::two".to_owned()];
    let receipt = Receipt {
        id: String::new(),
        check: CheckPart {
            id: check.into(),
            kind: "test".into(),
            level: Some("unit".into()),
            definition: json!({"command": "test"}),
            definition_hash: "abcd".into(),
        },
        code: CodePart {
            before: "1234".into(),
            after: "1234".into(),
            cover: "whole".into(),
            paths: vec!["src".into()],
            files: BTreeMap::new(),
            commit: None,
            clean: None,
            sealed: false,
            outside: Vec::new(),
            ..Default::default()
        },
        platform: format!("v1-platform-{i:02}"),
        tools: BTreeMap::new(),
        machine: "test-machine".into(),
        outcome: Outcome { verdict: Verdict::Proven, reason: "completed".into(), exit_code: Some(0) },
        tests: TestsPart {
            passed: 2,
            failed: 0,
            skipped: 0,
            failures: Vec::new(),
            list: test_list_hash(&names),
            earlier_list: None,
            missing: Vec::new(),
        },
        flaky: Vec::new(),
        selection: "all".into(),
        reach: None,
        only: None,
        time: TimePart { started_ms, wall_seconds: 1.0, cpu_seconds: 0.5, build_seconds: None, load: None, other_load: None },
        durations: None,
        log: LogPart { chars: 3, hash: "abcd".into() },
        build: None,
        signature: None,
    };
    (seal_receipt(receipt), names)
}
