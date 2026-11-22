use super::test_signer::TestSigner;
use super::{verify_receipt, SignatureStatus, TrustedKeys};

const RECEIPT: &[u8] = b"{\"verdict\":\"proven\"}\n";

/// minisign 0.7.9's own legacy vector (its test `verify_det`): a signature over `b"test"` itself, not over its hash,
/// algorithm `Ed`, by the key `LEGACY_KEY`.
const LEGACY_KEY: &str = "RWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3";
const LEGACY_SIGNATURE: &str = "untrusted comment: signature from minisign secret key
RWQf6LRCGA9i59SLOFxz6NxvASXDJeRtuZykwQepbDEGt87ig1BNpWaVWuNrm73YiIiJbq71Wi+dP9eKL8OC351vwIasSSbXxwA=
trusted comment: timestamp:1555779966\tfile:test
QtKMXWyYcwdpZAlPF7tE2ENJkRd1ujvKjlj1m9RtHTBnZPa5WKU5uWRs5GoP5M/VqE81QFuMKI5k/SfNQUaOAA==";

#[test]
fn verify_receipt_answers_for_each_signature() {
    let (trusted, stranger) = (TestSigner::new(), TestSigner::new());
    let keys = TrustedKeys::from_key_file(&format!("{}\n", trusted.key_file_text())).unwrap();
    let no_keys = TrustedKeys::from_key_file("").unwrap();
    let legacy_keys = TrustedKeys::from_key_file(LEGACY_KEY).unwrap();
    let legacy = Some(LEGACY_SIGNATURE.as_bytes().to_vec());
    let signed = trusted.sign(RECEIPT);
    let rows = [
        ("signed by a trusted key", &keys, RECEIPT, Some(signed.clone()), Some(SignatureStatus::Valid)),
        ("no .minisig", &keys, RECEIPT, None, Some(SignatureStatus::Unsigned)),
        ("receipt changed by one byte", &keys, &b"{\"verdict\":\"proven\"}\r"[..], Some(signed.clone()), None),
        ("signed by another key", &keys, RECEIPT, Some(stranger.sign(RECEIPT)), Some(SignatureStatus::UntrustedKey)),
        ("garbage signature", &keys, RECEIPT, Some(b"not a signature\n".to_vec()), None),
        ("signature not UTF-8", &keys, RECEIPT, Some(vec![0xff, 0xfe, b'\n']), None),
        ("no trusted keys", &no_keys, RECEIPT, Some(signed), Some(SignatureStatus::UntrustedKey)),
        ("legacy signature by a trusted key", &legacy_keys, &b"test"[..], legacy, Some(SignatureStatus::Valid)),
    ];
    for (case, keys, receipt, signature, expected) in rows {
        let status = verify_receipt(keys, receipt, signature.as_deref());
        match expected {
            Some(expected) => assert_eq!(status, expected, "{case}"),
            None => assert!(matches!(status, SignatureStatus::Bad(_)), "{case}: {status:?}"),
        }
    }
}
