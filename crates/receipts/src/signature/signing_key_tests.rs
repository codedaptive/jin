use std::fs;

use tempfile::tempdir;

use super::{verify_receipt, SignatureStatus, SigningKey, SigningKeyError, TrustedKeys};

#[test]
fn load() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("signing.key");
    let missing = dir.path().join("missing.key");
    let pair = minisign::KeyPair::generate_encrypted_keypair(Some("correct password".into())).unwrap();
    fs::write(&path, pair.sk.to_box(None).unwrap().into_string()).unwrap();
    let keys = TrustedKeys::from_key_file(&pair.pk.to_base64()).unwrap();
    let rows = [
        ("right password", &path, "correct password", None),
        ("wrong password", &path, "incorrect", Some(SigningKeyError::WrongPassword { path: path.clone() })),
        ("missing file", &missing, "correct password", Some(SigningKeyError::Missing { path: missing.clone() })),
    ];
    for (case, file, password, expected) in rows {
        match (SigningKey::load(file, password), expected) {
            (Ok(key), None) => {
                let bytes = b"receipt bytes";
                let signature = minisign::sign(None, &key.secret, &bytes[..], None, None).unwrap().into_string();
                assert_eq!(verify_receipt(&keys, bytes, Some(signature.as_bytes())), SignatureStatus::Valid, "{case}");
            }
            (Err(error), Some(expected)) => assert_eq!(error, expected, "{case}"),
            (result, _) => panic!("{case}: unexpected result {result:?}"),
        }
    }
}
