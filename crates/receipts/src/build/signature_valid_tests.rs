use crate::receipt::{receipt_id, seal_receipt_built, Receipt};

use super::signature_valid;

#[test]
fn signature_valid_only_for_the_signature_its_build_made_over_the_id() {
    let signed = seal_receipt_built(Receipt { machine: "m1".into(), ..Default::default() }, "build-one").receipt;
    let changed = Receipt { machine: "m2".into(), ..signed.clone() };
    let rows = [
        ("valid", signed.clone(), true),
        ("member changed and id recomputed after signing", Receipt { id: receipt_id(&changed), ..changed }, false),
        ("id changed after signing", Receipt { id: "0123456789abcdef".into(), ..signed.clone() }, false),
        ("another build", Receipt { build: Some("build-two".into()), ..signed.clone() }, false),
        ("no build", Receipt { build: None, ..signed.clone() }, false),
        ("no signature", Receipt { signature: None, ..signed }, false),
    ];
    for (row, receipt, valid) in rows {
        assert_eq!(signature_valid(&receipt), valid, "{row}");
    }
}
