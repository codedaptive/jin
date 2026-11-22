use std::fs;

use tempfile::tempdir;

use super::open_store;
use crate::directory::test_receipt;
use crate::receipt::Verdict;
use crate::signature::test_signer::TestSigner;
use crate::{SignatureStatus, TrustedKeys};

fn status_case(folder: &str, signed: bool, known: bool, expected: Option<SignatureStatus>) {
    let dir = tempdir().unwrap();
    let signer = TestSigner::new();
    let keys = TrustedKeys::from_key_file(&signer.key_file_text()).unwrap();
    let (sealed, _) = test_receipt("app", "linux", 1, Verdict::Proven, &["test"]);
    let folder = dir.path().join(folder);
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join(format!("{}.json", sealed.receipt.id));
    fs::write(&path, &sealed.text).unwrap();
    if signed {
        fs::write(folder.join(format!("{}.json.minisig", sealed.receipt.id)), signer.sign(sealed.text.as_bytes())).unwrap();
    }
    let store = open_store(dir.path()).unwrap();
    let id = if known { sealed.receipt.id.as_str() } else { "0000000000000000" };
    assert_eq!(store.signature_status(id, &keys), expected);
}

macro_rules! status_cases {
    ($( $name:ident: ($folder:expr, $signed:expr, $known:expr, $expected:expr) ),+ $(,)?) => {
        $(#[test] fn $name() { status_case($folder, $signed, $known, $expected); })+
    };
}

status_cases! {
    directory_signed: ("validation/tensile/app", true, true, Some(SignatureStatus::Valid)),
    directory_unsigned: ("validation/tensile/app", false, true, Some(SignatureStatus::Unsigned)),
    store_only_signed: (".tensile/receipts/app", true, true, Some(SignatureStatus::Valid)),
    unknown_id: ("validation/tensile/app", true, false, None),
}
