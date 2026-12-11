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

type Values = BTreeMap<String, Option<String>>;

fn stored(receipt: Receipt) -> StoredReceipt {
    StoredReceipt { receipt, scope: RunScope::Whole, in_directory: true }
}

#[test]
fn run_narrowing_keeps_only_this_builds_signed_receipts() {
    let mut forged = seal_receipt_built(receipt(4), this_build()).receipt;
    forged.signature = Some("0".repeat(64));
    let rows: [(&str, Receipt, bool); 4] = [
        ("this build, validly signed", seal_receipt_built(receipt(1), this_build()).receipt, true),
        ("another build, validly signed", seal_receipt_built(receipt(2), "another-build").receipt, false),
        ("unsigned", seal_receipt(receipt(3)).receipt, false),
        ("this build's id with a wrong signature", forged, false),
    ];
    let check = adhoc_check(&["true".to_string()]);
    let anywhere = RunArgs { anywhere: true, ..RunArgs::default() };
    let narrowing = run_narrowing(&check, Path::new("/top"), &anywhere, Vec::new(), BTreeMap::new());
    for (case, receipt, kept) in rows {
        let id = receipt.id.clone();
        let narrowed = receipts::narrowed_candidates(&[stored(receipt)], &narrowing);
        let ids: Vec<&str> = narrowed.iter().map(|it| it.receipt.id.as_str()).collect();
        assert_eq!(ids, if kept { vec![id.as_str()] } else { vec![] }, "{case}");
    }
}

#[test]
fn run_narrowing_asks_the_outside_state_and_the_callers_values_unless_anywhere() {
    let check = adhoc_check(&["true".to_string()]);
    let dep = OutsideEntry { entry: "../dep".into(), state: OutsideState::File { digest: "f1".into() } };
    let model = || BTreeMap::from([("MODEL_DIR".to_string(), Some("ea6c0f25f505d654".to_string()))]);
    let anywhere = || RunArgs { anywhere: true, ..RunArgs::default() };
    type Row = (&'static str, RunArgs, Vec<OutsideEntry>, Values, bool, bool, Option<Values>);
    let rows: [Row; 6] = [
        ("--anywhere", anywhere(), vec![], model(), false, false, None),
        ("--anywhere --flaky-ok", RunArgs { flaky_ok: true, ..anywhere() }, vec![], BTreeMap::new(), true, false, None),
        ("the outside state the caller read", anywhere(), vec![dep], BTreeMap::new(), false, false, None),
        ("default: the caller's values", RunArgs::default(), vec![], model(), false, true, Some(model())),
        ("default: names none", RunArgs::default(), vec![], BTreeMap::new(), false, true, Some(BTreeMap::new())),
        ("default: unset", RunArgs::default(), vec![], BTreeMap::from([("MODEL_DIR".to_string(), None)]), false, true,
            Some(BTreeMap::from([("MODEL_DIR".to_string(), None)]))),
    ];
    for (case, args, outside, caller_env, flaky_ok, here, expected_caller_env) in rows {
        let expected = outside.clone();
        let narrowing = run_narrowing(&check, Path::new("/top"), &args, outside, caller_env);
        assert_eq!(narrowing.here.is_some(), here, "{case}");
        assert_eq!(narrowing.outside, Some(expected), "{case}");
        assert_eq!(narrowing.caller_env, expected_caller_env, "{case}");
        assert_eq!(narrowing.build.as_deref(), Some(this_build()), "{case}");
        assert_eq!(narrowing.flaky_ok, flaky_ok, "{case}");
    }
}
