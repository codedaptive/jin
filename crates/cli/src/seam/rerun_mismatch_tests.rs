use std::collections::BTreeMap;

use receipts::{
    key_of, seal_receipt_built, Here, Mismatch, Narrowing, Receipt, ReceiptKey, RunScope, StoredReceipt, Verdict,
};

use super::rerun_mismatch::rerun_mismatch;

const MAC: &str = "macos-arm64";
const LINUX: &str = "linux-x86_64";

/// A proven whole-run receipt of one key, made on `platform` with cargo at `cargo`, started at `started_ms`, signed.
fn stored(platform: &str, cargo: &str, started_ms: u64) -> StoredReceipt {
    stored_with_verdict(platform, cargo, started_ms, Verdict::Proven)
}

fn stored_with_verdict(platform: &str, cargo: &str, started_ms: u64, verdict: Verdict) -> StoredReceipt {
    let mut receipt = Receipt { platform: platform.into(), ..Receipt::default() };
    receipt.check.id = "unit".into();
    receipt.check.definition_hash = "ab12".into();
    receipt.code.before = "c0de".into();
    receipt.code.after = "c0de".into();
    receipt.outcome.verdict = verdict;
    receipt.time.started_ms = started_ms;
    receipt.tools = BTreeMap::from([("cargo".into(), cargo.into())]);
    let receipt = seal_receipt_built(receipt, "build-one").receipt;
    StoredReceipt { receipt, scope: RunScope::Whole, in_directory: true }
}

#[test]
fn rerun_mismatch_names_what_kept_the_newest_receipt_from_answering() {
    let here = Narrowing {
        here: Some(Here { platform: MAC.into(), tools: BTreeMap::from([("cargo".into(), "1.80".into())]) }),
        ..Narrowing::default()
    };
    let anywhere = Narrowing::default();
    let older_tools = stored(MAC, "1.79", 20);
    let key: ReceiptKey = key_of(&older_tools.receipt);
    let tool = Mismatch::Tool { name: "cargo".into(), recorded: "1.79".into(), current: Some("1.80".into()) };
    let platform = Mismatch::Platform { recorded: LINUX.into(), current: MAC.into() };
    let rows: [(&str, Vec<StoredReceipt>, &Narrowing, Option<Mismatch>); 6] = [
        ("--anywhere", vec![older_tools.clone()], &anywhere, None),
        ("newest here, other tools", vec![stored(MAC, "1.80", 10), older_tools.clone()], &here, Some(tool)),
        ("only another platform's", vec![stored(LINUX, "1.80", 10)], &here, Some(platform)),
        (
            "only broken receipt",
            vec![stored_with_verdict(MAC, "1.78", 30, Verdict::Broken)],
            &here,
            None,
        ),
        (
            "broken newest leaves the older proven mismatch",
            vec![older_tools.clone(), stored_with_verdict(MAC, "1.78", 30, Verdict::Broken)],
            &here,
            Some(Mismatch::Tool { name: "cargo".into(), recorded: "1.79".into(), current: Some("1.80".into()) }),
        ),
        ("newest here matches", vec![older_tools, stored(MAC, "1.80", 30)], &here, None),
    ];
    for (case, all, narrowing, expected) in rows {
        assert_eq!(rerun_mismatch(&all, &key, narrowing), expected, "{case}");
    }
}
