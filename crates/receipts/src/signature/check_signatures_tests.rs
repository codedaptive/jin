use std::fs;

use tempfile::tempdir;

use super::test_signer::TestSigner;
use crate::directory::test_receipt;
use crate::receipt::Verdict;
use crate::{check_signatures, SignatureStatus, TrustedKeys};

#[test]
fn check_signatures_reads_receipts_in_path_order() {
    let dir = tempdir().unwrap();
    let signer = TestSigner::new();
    let stranger = TestSigner::new();
    let keys = TrustedKeys::from_key_file(&signer.key_file_text()).unwrap();
    assert!(check_signatures(dir.path(), "app", &keys).is_empty());
    let folder = dir.path().join("validation/tensile/app");
    fs::create_dir_all(&folder).unwrap();
    let mut expected = Vec::new();
    for (time, signing, status) in [
        (1, Some(&signer), SignatureStatus::Valid),
        (2, None, SignatureStatus::Unsigned),
        (3, Some(&stranger), SignatureStatus::UntrustedKey),
    ] {
        let (sealed, _) = test_receipt("app", "linux", time, Verdict::Proven, &["test"]);
        let path = folder.join(format!("{}.json", sealed.receipt.id));
        fs::write(&path, &sealed.text).unwrap();
        if let Some(signing) = signing {
            fs::write(folder.join(format!("{}.json.minisig", sealed.receipt.id)), signing.sign(sealed.text.as_bytes())).unwrap();
        }
        expected.push((path, status));
    }
    fs::write(folder.join("tests-1234567890abcdef.txt"), "test\n").unwrap();
    fs::write(folder.join(".hidden.json"), "not a receipt").unwrap();
    expected.sort_by(|a, b| a.0.cmp(&b.0));
    let actual: Vec<_> = check_signatures(dir.path(), "app", &keys)
        .into_iter().map(|receipt| (receipt.path, receipt.status)).collect();
    assert_eq!(actual, expected);
}
