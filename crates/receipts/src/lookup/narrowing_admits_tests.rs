use std::collections::BTreeMap;

use serde_json::Value;

use crate::platform::Here;

use crate::receipt::{
    receipt_id, seal_receipt, seal_receipt_built, DurationWord, Durations, OutsideEntry, OutsideState, Reach, Receipt,
    Verdict,
};

use super::{fixture_base, fixture_receipt, narrowing_admits, Narrowing};

const BUILD: &str = "build-one";

/// A reach receipt carrying `base_receipt`, sealed and signed by `BUILD`.
fn reach_on(base_receipt: Value) -> Receipt {
    let mut receipt = fixture_receipt("", "linux-x86_64", 10, Verdict::Proven);
    receipt.selection = "reach".into();
    receipt.reach = Some(Reach {
        base: "ba5e".into(),
        tests: Vec::new(),
        base_receipt,
        completeness: Vec::new(),
    });
    seal_receipt_built(receipt, BUILD).receipt
}

#[test]
fn narrowing_admits_by_build_and_signature() {
    let plain = fixture_receipt("a1", "linux-x86_64", 10, Verdict::Proven);
    let signed = seal_receipt_built(plain.clone(), BUILD);
    let unsigned_built = seal_receipt(Receipt { build: Some(BUILD.into()), ..plain.clone() }).receipt;
    let mut resealed = Receipt { machine: "m2".into(), ..signed.receipt.clone() };
    resealed.id = receipt_id(&resealed);
    let signed_base: Value = serde_json::from_str(&signed.text).unwrap();
    let mut words = plain.clone();
    words.durations = Some(Durations { wall: DurationWord::Pending, cpu: DurationWord::Measured, build: DurationWord::NotObserved });
    let words_base: Value = serde_json::from_str(&seal_receipt_built(words, BUILD).text).unwrap();
    let mut edited_base = signed_base.clone();
    edited_base["machine"] = "m2".into();
    let unsigned_base = fixture_base(plain.clone());
    let default = Narrowing::default();
    let build = |name: &str| Narrowing { build: Some(name.into()), ..Default::default() };
    let with_cargo = |platform: &str, version: &str| {
        let mut receipt = fixture_receipt("t1", platform, 10, Verdict::Proven);
        receipt.tools = BTreeMap::from([("cargo".into(), version.into())]);
        seal_receipt_built(receipt, BUILD).receipt
    };
    let here = Narrowing {
        here: Some(Here { platform: "linux-x86_64".into(), tools: BTreeMap::from([("cargo".into(), "1.80".into())]) }),
        ..Default::default()
    };
    let lab = |digest: &str| {
        vec![OutsideEntry { entry: "../lab".into(), state: OutsideState::Folder { digest: digest.into() } }]
    };
    let mut under_x = plain.clone();
    under_x.code.outside = lab("x");
    let under_x = seal_receipt_built(under_x, BUILD).receipt;
    let outside = |digest: &str| Narrowing { outside: Some(lab(digest)), ..Default::default() };
    // Each row: case, receipt, narrowing, admitted.
    let rows = [
        ("default: unsigned", plain.clone(), default.clone(), false),
        ("default: signature does not match", resealed.clone(), default.clone(), false),
        ("default: signed", signed.receipt.clone(), default.clone(), true),
        ("default: reach with an unsigned base", reach_on(unsigned_base), default.clone(), false),
        ("default: reach with a signed base", reach_on(signed_base), default.clone(), true),
        ("default: signed base with duration words", reach_on(words_base), default.clone(), true),
        ("default: reach with a signed base edited, id and signature kept", reach_on(edited_base), default.clone(), false),
        ("default: reach with a base that is no receipt", reach_on(Value::Null), default, false),
        ("build: the same build", signed.receipt.clone(), build(BUILD), true),
        ("build: another build", signed.receipt, build("build-two"), false),
        ("build: a receipt without a build", plain, build(BUILD), false),
        ("build: the same build, unsigned", unsigned_built, build(BUILD), false),
        ("build: the same build, member changed and id recomputed after signing", resealed, build(BUILD), false),
        ("here: platform and tools match", with_cargo("linux-x86_64", "1.80"), here.clone(), true),
        ("here: a tool at another version", with_cargo("linux-x86_64", "1.79"), here.clone(), false),
        ("here: platform differs", with_cargo("macos-arm64", "1.80"), here.clone(), false),
        ("here: another platform with other tool versions", with_cargo("macos-arm64", "1.79"), here, false),
        ("here None: whatever the tools", with_cargo("macos-arm64", "1.79"), Narrowing::default(), true),
        ("outside not asked: whatever the state", under_x.clone(), Narrowing::default(), true),
        ("outside: the asked state", under_x.clone(), outside("x"), true),
        ("outside: another state", under_x, outside("y"), false),
    ];
    for (case, receipt, narrowing, admitted) in rows {
        assert_eq!(narrowing_admits(&receipt, &narrowing), admitted, "{case}");
    }
}
