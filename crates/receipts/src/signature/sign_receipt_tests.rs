use std::fs;

use tempfile::tempdir;

use crate::store::open_store;

use super::{check_signatures, sign_receipt, ReceiptSignature, SignatureStatus, SigningKey, TrustedKeys};

#[test]
fn sign_receipt_writes_a_valid_signature_and_trusted_comment() {
    let dir = tempdir().unwrap();
    let store = open_store(dir.path()).unwrap();
    let pair = minisign::KeyPair::generate_encrypted_keypair(Some(String::new())).unwrap();
    let key = SigningKey { secret: pair.sk };
    let keys = TrustedKeys::from_key_file(&pair.pk.to_base64()).unwrap();
    let folder = dir.path().join("validation/tensile/build");
    fs::create_dir_all(&folder).unwrap();
    let file = folder.join("receipt.json");
    fs::write(&file, b"receipt bytes").unwrap();
    sign_receipt(&store, &file, &key, "build", "receipt-123").unwrap();

    let signature = fs::read_to_string(folder.join("receipt.json.minisig")).unwrap();
    let mut names: Vec<_> = fs::read_dir(&folder).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    names.sort();
    let rows = [
        ("valid signature", check_signatures(dir.path(), "build", &keys) == vec![ReceiptSignature {
            path: file,
            status: SignatureStatus::Valid,
        }]),
        ("trusted comment", minisign::SignatureBox::from_string(&signature).unwrap().trusted_comment().unwrap()
            == "tensile build receipt-123"),
        ("receipt folder", names == ["receipt.json", "receipt.json.minisig"]),
        ("scratch empty", fs::read_dir(dir.path().join(".tensile/tmp")).unwrap().next().is_none()),
    ];
    for (case, passed) in rows {
        assert!(passed, "{case}");
    }
}

#[test]
fn sign_receipt_fails_when_scratch_is_a_file() {
    let dir = tempdir().unwrap();
    let store = open_store(dir.path()).unwrap();
    let scratch = dir.path().join(".tensile/tmp");
    fs::remove_dir(&scratch).unwrap();
    fs::write(&scratch, b"not a directory").unwrap();
    let key = SigningKey { secret: minisign::KeyPair::generate_encrypted_keypair(Some(String::new())).unwrap().sk };
    let folder = dir.path().join("validation/tensile/build");
    fs::create_dir_all(&folder).unwrap();
    let file = folder.join("receipt.json");
    fs::write(&file, b"receipt bytes").unwrap();

    assert!(sign_receipt(&store, &file, &key, "build", "receipt-123").is_err());
    assert!(!folder.join("receipt.json.minisig").exists());
}
