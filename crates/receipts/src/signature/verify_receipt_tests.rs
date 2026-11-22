use super::test_signer::TestSigner;
use super::{verify_receipt, SignatureStatus, TrustedKeys};

const RECEIPT: &[u8] = b"{\"verdict\":\"proven\"}\n";

#[test]
fn verify_receipt_answers_for_each_signature() {
    let (trusted, stranger) = (TestSigner::new(), TestSigner::new());
    let keys = TrustedKeys::from_key_file(&format!("{}\n", trusted.key_file_text())).unwrap();
    let no_keys = TrustedKeys::from_key_file("").unwrap();
    let signed = trusted.sign(RECEIPT);
    let rows = [
        ("signed by a trusted key", &keys, RECEIPT, Some(signed.clone()), Some(SignatureStatus::Valid)),
        ("no .minisig", &keys, RECEIPT, None, Some(SignatureStatus::Unsigned)),
        ("receipt changed by one byte", &keys, &b"{\"verdict\":\"proven\"}\r"[..], Some(signed.clone()), None),
        ("signed by another key", &keys, RECEIPT, Some(stranger.sign(RECEIPT)), Some(SignatureStatus::UntrustedKey)),
        ("garbage signature", &keys, RECEIPT, Some(b"not a signature\n".to_vec()), None),
        ("signature not UTF-8", &keys, RECEIPT, Some(vec![0xff, 0xfe, b'\n']), None),
        ("no trusted keys", &no_keys, RECEIPT, Some(signed), Some(SignatureStatus::UntrustedKey)),
    ];
    for (case, keys, receipt, signature, expected) in rows {
        let status = verify_receipt(keys, receipt, signature.as_deref());
        match expected {
            Some(expected) => assert_eq!(status, expected, "{case}"),
            None => assert!(matches!(status, SignatureStatus::Bad(_)), "{case}: {status:?}"),
        }
    }
}
