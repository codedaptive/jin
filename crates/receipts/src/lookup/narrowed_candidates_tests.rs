use std::collections::BTreeMap;

use crate::platform::Here;
use crate::receipt::{seal_receipt_built, StoredReceipt, Verdict};

use super::{answer_on_platform, fixture_base, fixture_key, fixture_reach, fixture_receipt, fixture_stored,
    narrowed_candidates, CheckRules, Narrowing};

#[test]
fn narrowed_candidates_keeps_the_admitted_in_order() {
    let signed = |id: &str, platform: &str, started: u64, verdict, build: &str| {
        let mut stored = fixture_stored(id, platform, started, verdict);
        stored.receipt = seal_receipt_built(stored.receipt, build).receipt;
        stored
    };
    let one = signed("a1", "linux-x86_64", 10, Verdict::Proven, "build-one");
    let two = signed("a2", "linux-x86_64", 10, Verdict::Proven, "build-two");
    let three = signed("a3", "linux-x86_64", 10, Verdict::Proven, "build-one");
    let unsigned = fixture_stored("a4", "linux-x86_64", 40, Verdict::Proven);
    let candidates = vec![one.clone(), two.clone(), unsigned, three.clone()];
    let build = Narrowing { build: Some("build-one".into()), ..Default::default() };
    let later_failure = signed("failure", "linux-x86_64", 20, Verdict::Failed, "build-two");
    let not_available = signed("unavailable", "linux-x86_64", 20, Verdict::NotAvailable, "build-two");
    let other_platform = signed("mac", "macos-arm64", 20, Verdict::Failed, "build-two");
    let base = fixture_base(fixture_receipt("base", "linux-x86_64", 1, Verdict::Proven));
    let mut reach = fixture_reach("reach", "linux-x86_64", 20, Verdict::Failed, base);
    reach.receipt = seal_receipt_built(reach.receipt, "build-two").receipt;
    let with_cargo = |id: &str, started: u64, verdict, build: &str, version: &str| {
        let mut stored = fixture_stored(id, "linux-x86_64", started, verdict);
        stored.receipt.tools = BTreeMap::from([("cargo".into(), version.into())]);
        stored.receipt = seal_receipt_built(stored.receipt, build).receipt;
        stored
    };
    let here_pass = with_cargo("h1", 10, Verdict::Proven, "build-one", "1.80");
    let elsewhere_failure = with_cargo("h2", 20, Verdict::Failed, "build-two", "1.79");
    let here_failure = with_cargo("h3", 20, Verdict::Failed, "build-two", "1.80");
    let here = Here { platform: "linux-x86_64".into(), tools: BTreeMap::from([("cargo".into(), "1.80".into())]) };
    let here_build = Narrowing { here: Some(here), build: Some("build-one".into()), ..Default::default() };
    // Each row: case, candidates, narrowing, candidates kept.
    let rows: Vec<(&str, Vec<StoredReceipt>, Narrowing, Vec<StoredReceipt>)> = vec![
        ("defaults keep all", candidates.clone(), Narrowing::default(), candidates.clone()),
        ("later unsigned shadows earlier same-platform receipts", candidates.clone(), build.clone(), vec![]),
        ("require signature: later unsigned shadows earlier receipts", candidates,
            Narrowing { require_signature: true, ..Default::default() }, vec![]),
        ("other-build failure shadows admitted pass", vec![one.clone(), later_failure], build.clone(), vec![]),
        ("not available has no class", vec![one.clone(), not_available], build.clone(), vec![one.clone()]),
        ("another platform does not shadow", vec![one.clone(), other_platform], build.clone(), vec![one.clone()]),
        ("reach does not shadow whole", vec![one.clone(), reach], build, vec![one]),
        ("here: refused not made here shadows nothing", vec![here_pass.clone(), elsewhere_failure], here_build.clone(),
            vec![here_pass.clone()]),
        ("here: refused made here shadows", vec![here_pass, here_failure], here_build, vec![]),
    ];
    let wrong: Vec<_> = rows.into_iter().filter_map(|(case, candidates, narrowing, kept)| {
        let got = narrowed_candidates(&candidates, &narrowing);
        (got != kept).then_some((case, got, kept))
    }).collect();
    assert!(wrong.is_empty(), "wrong rows: {wrong:?}");
}

#[test]
fn narrowed_candidates_followed_by_lookup_uses_newest_attempt() {
    let signed = |id, started, verdict, build| {
        let mut stored = fixture_stored(id, "linux-x86_64", started, verdict);
        stored.receipt = seal_receipt_built(stored.receipt, build).receipt;
        stored
    };
    let mut older = signed("older", 10, Verdict::Proven, "build-one");
    older.in_directory = false;
    let refused = signed("later", 20, Verdict::Failed, "build-two");
    let admitted = signed("later", 20, Verdict::Failed, "build-one");
    let admitted_id = admitted.receipt.id.clone();
    let rows = [
        ("later other build: no answer", vec![older.clone(), refused], None),
        ("later same build: failure answers", vec![older, admitted], Some(admitted_id)),
    ];
    let narrowing = Narrowing { build: Some("build-one".into()), ..Default::default() };
    let rules = CheckRules { platforms: vec![], fresh: false };
    let wrong: Vec<_> = rows.into_iter().filter_map(|(case, candidates, expected)| {
        let kept = narrowed_candidates(&candidates, &narrowing);
        let got = answer_on_platform(&kept, &fixture_key(), &rules, "linux-x86_64").answer.map(|a| a.receipt.id);
        (got != expected).then_some((case, got, expected))
    }).collect();
    assert!(wrong.is_empty(), "wrong rows: {wrong:?}");
}
