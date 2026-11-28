use std::path::Path;

use crate::build::signature_valid;

use super::fixture_receipt::fixture_receipt;
use super::{id_matches_text, receipt_from_bytes, receipt_id, seal_receipt_built, DurationWord, Durations, Receipt};

/// The first 16 hex of `shasum -a 256` of `FIXTURE_TEXT` with `"build":"b1",` put first.
const BUILT_ID: &str = "78d7482ae82b50fa";
/// `printf '%s' 78d7482ae82b50fa | openssl dgst -sha256 -mac HMAC -macopt hexkey:<key>`, the key being
/// `printf 'ccjin build key v1\0b1' | shasum -a 256`: the signature is made over the id.
const BUILT_SIGNATURE: &str = "120f14b476f6c7786e317307bf3fd9210b43ef663855aa9092826ebb9f153892";

#[test]
fn seal_receipt_built_sets_build_then_id_then_signature() {
    let stale = Receipt { signature: Some("stale".into()), ..fixture_receipt() };
    let mut words = fixture_receipt();
    words.time.wall_seconds = 9.0;
    words.durations = Some(Durations { wall: DurationWord::Pending, cpu: DurationWord::Measured, build: DurationWord::NotObserved });
    for (row, receipt, wall, old) in [("unsigned", fixture_receipt(), 1.5, true), ("carrying an old signature", stale, 1.5, true), ("pending wall", words, 0.0, false)] {
        let sealed = seal_receipt_built(receipt, "b1");
        assert_eq!(sealed.receipt.build.as_deref(), Some("b1"), "{row}");
        assert_eq!(sealed.receipt.time.wall_seconds, wall, "{row}");
        assert_eq!(receipt_id(&sealed.receipt), sealed.receipt.id, "{row}");
        assert!(id_matches_text(&serde_json::from_str(&sealed.text).unwrap()), "{row}");
        if old {
            assert_eq!(sealed.receipt.id, BUILT_ID, "{row}");
            assert_eq!(sealed.receipt.signature.as_deref(), Some(BUILT_SIGNATURE), "{row}");
        }
        assert!(signature_valid(&sealed.receipt), "{row}");
        assert!(sealed.text.ends_with("}\n") && !sealed.text.ends_with("\n\n"), "{row}");
        let back: Receipt = serde_json::from_str(&sealed.text).unwrap();
        assert_eq!(back, sealed.receipt, "{row}");
        let file = format!("{}.json", sealed.receipt.id);
        assert_eq!(receipt_from_bytes(Path::new(&file), sealed.text.as_bytes()).unwrap(), sealed.receipt, "{row}");
    }
}
