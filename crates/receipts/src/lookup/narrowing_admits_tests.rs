use serde_json::Value;

use crate::receipt::{receipt_id, seal_receipt, seal_receipt_built, DurationWord, Durations, Reach, Receipt, Verdict};

use super::{fixture_base, fixture_receipt, narrowing_admits, Narrowing};

const BUILD: &str = "build-one";

/// A reach receipt carrying `base_receipt`, sealed and signed by `BUILD`.
fn reach_on(base_receipt: Value) -> Receipt {
    let mut receipt = fixture_receipt("", "linux-x86_64", 10, Verdict::Proven);
    receipt.selection = "reach".into();
    receipt.reach = Some(Reach { base: "ba5e".into(), tests: Vec::new(), base_receipt });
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
    ];
    for (case, receipt, narrowing, admitted) in rows {
        assert_eq!(narrowing_admits(&receipt, &narrowing), admitted, "{case}");
    }
}
