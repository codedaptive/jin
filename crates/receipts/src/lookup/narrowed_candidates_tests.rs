use crate::receipt::{seal_receipt_built, StoredReceipt, Verdict};

use super::{fixture_stored, narrowed_candidates, Narrowing};

#[test]
fn narrowed_candidates_keeps_the_admitted_in_order() {
    let signed = |id: &str, build: &str| {
        let mut stored = fixture_stored(id, "linux-x86_64", 10, Verdict::Proven);
        stored.receipt = seal_receipt_built(stored.receipt, build).receipt;
        stored
    };
    let one = signed("a1", "build-one");
    let two = signed("a2", "build-two");
    let three = signed("a3", "build-one");
    let unsigned = fixture_stored("a4", "linux-x86_64", 40, Verdict::Proven);
    let candidates = vec![one.clone(), two.clone(), unsigned.clone(), three.clone()];
    // Each row: case, narrowing, the candidates kept.
    let rows: [(&str, Narrowing, Vec<StoredReceipt>); 3] = [
        ("defaults keep all", Narrowing::default(), candidates.clone()),
        ("another build dropped", Narrowing { build: Some("build-one".into()), ..Default::default() },
            vec![one.clone(), three.clone()]),
        ("unsigned dropped", Narrowing { require_signature: true, ..Default::default() }, vec![one, two, three]),
    ];
    for (case, narrowing, kept) in rows {
        assert_eq!(narrowed_candidates(&candidates, &narrowing), kept, "{case}");
    }
}
