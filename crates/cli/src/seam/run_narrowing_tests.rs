use std::collections::BTreeMap;
use std::path::Path;

use super::run_narrowing::run_narrowing;
use crate::args::RunArgs;
use crate::build_id::this_build;
use crate::record::adhoc_check;
use receipts::{
    seal_receipt, seal_receipt_built, CheckPart, CodePart, LogPart, Outcome, OutsideEntry, OutsideState, Receipt,
    RunScope, StoredReceipt, TestsPart, TimePart, Verdict,
};

fn receipt(started_ms: u64) -> Receipt {
    // Every field but `reach`, `build` and `signature` is set; the base fills those and keeps this literal building
    // when receipts adds a field.
    #[allow(clippy::needless_update)]
    let receipt = Receipt {
        id: String::new(),
        check: CheckPart {
            id: "demo".into(), kind: "command".into(), level: None,
            definition: Default::default(), definition_hash: "ab12".into(),
        },
        code: CodePart {
            before: "c0de".into(), after: "c0de".into(), cover: "whole".into(), paths: vec![],
            files: BTreeMap::new(), commit: None, clean: None, sealed: false,
            ..Default::default()
        },
        platform: "macos-aarch64".into(),
        tools: BTreeMap::new(),
        machine: "m1".into(),
        outcome: Outcome { verdict: Verdict::Proven, reason: String::new(), exit_code: Some(0) },
        tests: TestsPart {
            passed: 1, failed: 0, skipped: 0, failures: vec![], list: "00".into(), earlier_list: None, missing: vec![],
        },
        selection: "all".into(),
        time: TimePart { started_ms, wall_seconds: 1.0, cpu_seconds: 1.0, build_seconds: None, load: None },
        log: LogPart { chars: 0, hash: "00".into() },
        ..Default::default()
    };
    receipt
}

fn stored(receipt: Receipt) -> StoredReceipt {
    StoredReceipt { receipt, scope: RunScope::Whole, in_directory: true }
}

#[test]
fn run_narrowing_keeps_only_this_builds_signed_receipts() {
    let mut forged = seal_receipt_built(receipt(4), this_build()).receipt;
    forged.signature = Some("0".repeat(64));
    // Each row: case, the receipt, whether `ccjin run` may answer from it.
    let rows: [(&str, Receipt, bool); 4] = [
        ("this build, validly signed", seal_receipt_built(receipt(1), this_build()).receipt, true),
        ("another build, validly signed", seal_receipt_built(receipt(2), "another-build").receipt, false),
        ("unsigned", seal_receipt(receipt(3)).receipt, false),
        ("this build's id with a wrong signature", forged, false),
    ];
    // Under --anywhere no tool is asked.
    let check = adhoc_check(&["true".to_string()]);
    let anywhere = RunArgs { anywhere: true, ..RunArgs::default() };
    let narrowing = run_narrowing(&check, Path::new("/top"), &anywhere, Vec::new());
    for (case, receipt, kept) in rows {
        let id = receipt.id.clone();
        let narrowed = receipts::narrowed_candidates(&[stored(receipt)], &narrowing);
        let ids: Vec<&str> = narrowed.iter().map(|it| it.receipt.id.as_str()).collect();
        assert_eq!(ids, if kept { vec![id.as_str()] } else { vec![] }, "{case}");
    }
}

#[test]
fn run_narrowing_asks_any_platform_under_anywhere_and_always_the_outside_state() {
    let check = adhoc_check(&["true".to_string()]);
    let dep = OutsideEntry { entry: "../dep".into(), state: OutsideState::File { digest: "f1".into() } };
    // Each row: case, the options, the outside state the caller read, whether flaky counts for the call.
    let rows = [
        ("--anywhere", RunArgs { anywhere: true, ..RunArgs::default() }, vec![], false),
        ("--anywhere --flaky-ok", RunArgs { anywhere: true, flaky_ok: true, ..RunArgs::default() }, vec![], true),
        ("the outside state the caller read", RunArgs { anywhere: true, ..RunArgs::default() }, vec![dep], false),
    ];
    for (case, args, outside, flaky_ok) in rows {
        let expected = outside.clone();
        let narrowing = run_narrowing(&check, Path::new("/top"), &args, outside);
        assert_eq!(narrowing.here, None, "{case}");
        assert_eq!(narrowing.outside, Some(expected), "{case}: the narrowing asks the outside state it was given");
        assert_eq!(narrowing.build.as_deref(), Some(this_build()), "{case}");
        assert_eq!(narrowing.flaky_ok, flaky_ok, "{case}");
    }
}
