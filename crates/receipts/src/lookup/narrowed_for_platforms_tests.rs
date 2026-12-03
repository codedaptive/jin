use std::collections::BTreeMap;

use crate::platform::Here;
use crate::receipt::{seal_receipt_built, StoredReceipt, Verdict};

use super::{answer_on_platform, fixture_key, fixture_stored, narrowed_for_platforms, CheckRules, Narrowing};

const A: &str = "linux-x86_64";
const B: &str = "macos-arm64";

type KeptRow = (&'static str, Vec<StoredReceipt>, &'static [&'static str], Vec<StoredReceipt>);
type AnswerRow<'a> = (&'a str, Vec<StoredReceipt>, Option<&'a StoredReceipt>, &'a [&'a str]);

/// A whole run on `platform` with `cargo` at `version`, sealed and signed by `build`.
fn with_cargo(id: &str, platform: &str, started_ms: u64, verdict: Verdict, version: &str, build: &str) -> StoredReceipt {
    let mut stored = fixture_stored(id, platform, started_ms, verdict);
    stored.receipt.tools = BTreeMap::from([("cargo".into(), version.into())]);
    stored.receipt = seal_receipt_built(stored.receipt, build).receipt;
    stored
}

/// This machine: platform A with cargo 1.80, asking for build-one's answer.
fn here() -> Narrowing {
    Narrowing {
        here: Some(Here { platform: A.into(), tools: BTreeMap::from([("cargo".into(), "1.80".into())]) }),
        build: Some("build-one".into()),
        ..Default::default()
    }
}

fn named(platforms: &[&str]) -> Vec<String> {
    platforms.iter().map(|p| (*p).into()).collect()
}

#[test]
fn narrowed_for_platforms_judges_named_other_platforms_as_recorded() {
    let a_match = with_cargo("a1", A, 10, Verdict::Proven, "1.80", "build-one");
    let a_mismatch = with_cargo("a2", A, 30, Verdict::Proven, "1.79", "build-one");
    let b_pass = with_cargo("b1", B, 20, Verdict::Proven, "1.79", "build-one");
    let b_other_build = with_cargo("b3", B, 40, Verdict::Failed, "1.79", "build-two");
    let mut b_unsigned = fixture_stored("b2", B, 40, Verdict::Failed);
    b_unsigned.receipt.tools = BTreeMap::from([("cargo".into(), "1.79".into())]);
    let third = with_cargo("w1", "windows-x86_64", 20, Verdict::Proven, "1.80", "build-one");
    // Each row: case, candidates, named platforms, candidates kept.
    let rows: Vec<KeptRow> = vec![
        ("named: B's proven kept although its tools differ", vec![a_match.clone(), b_pass.clone()], &[A, B],
            vec![a_match.clone(), b_pass.clone()]),
        ("named: an unnamed third platform's receipt dropped", vec![a_match.clone(), b_pass.clone(), third], &[A, B],
            vec![a_match.clone(), b_pass.clone()]),
        ("named: A's newer tool mismatch hides A's older match while B's is kept",
            vec![a_match.clone(), a_mismatch, b_pass.clone()], &[A, B], vec![b_pass.clone()]),
        ("named: B's newer unsigned receipt shadows B's older pass only",
            vec![a_match.clone(), b_pass.clone(), b_unsigned], &[A, B], vec![a_match.clone()]),
        ("named: B's signed receipt of another build kept", vec![a_match.clone(), b_other_build.clone()], &[A, B],
            vec![a_match.clone(), b_other_build]),
        ("none named: B dropped", vec![a_match.clone(), b_pass], &[], vec![a_match]),
    ];
    let wrong: Vec<_> = rows.into_iter().filter_map(|(case, candidates, platforms, kept)| {
        let got = narrowed_for_platforms(&candidates, &here(), &named(platforms));
        (got != kept).then_some((case, got, kept))
    }).collect();
    assert!(wrong.is_empty(), "wrong rows: {wrong:?}");
}

#[test]
fn a_run_here_answers_only_from_this_platform() {
    let a_match = with_cargo("a1", A, 10, Verdict::Proven, "1.80", "build-one");
    let b_pass = with_cargo("b1", B, 20, Verdict::Proven, "1.79", "build-one");
    let b_failure = with_cargo("b2", B, 30, Verdict::Failed, "1.79", "build-one");
    let rules = CheckRules { platforms: named(&[A, B]), fresh: false, flaky_ok: false };
    // Each row: case, candidates, the receipt that answers, platforms owed.
    let rows: Vec<AnswerRow<'_>> = vec![
        ("only B proven: nothing answers here, A owed", vec![b_pass.clone()], None, &[A]),
        ("A matching and B proven: A's receipt answers", vec![a_match.clone(), b_pass], Some(&a_match), &[]),
        ("A matching and B's newest failed: A's receipt answers", vec![a_match.clone(), b_failure],
            Some(&a_match), &[]),
    ];
    let wrong: Vec<_> = rows.into_iter().filter_map(|(case, candidates, answers, owed)| {
        let kept = narrowed_for_platforms(&candidates, &here(), &rules.platforms);
        let got = answer_on_platform(&kept, &fixture_key(), &rules, A);
        let got = (got.answer.map(|answer| answer.receipt.id), got.owed);
        let expected = (answers.map(|stored| stored.receipt.id.clone()), named(owed));
        (got != expected).then_some((case, got, expected))
    }).collect();
    assert!(wrong.is_empty(), "wrong rows: {wrong:?}");
}
