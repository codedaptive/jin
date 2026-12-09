use std::{fs, path::Path};
use receipts::{open_store, scrub_test_name, seal_receipt, test_list_hash, RunScope, Verdict};
use serde_json::json;
use tempfile::tempdir;
use crate::{git_support::init, store::publish_fixture, support::receipt};

fn assert_no_secret(path: &Path, secret: &str) {
    for entry in fs::read_dir(path).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() { assert_no_secret(&path, secret); }
        else {
            let bytes = fs::read(&path).unwrap();
            assert!(!bytes.windows(secret.len()).any(|window| window == secret.as_bytes()), "secret in {}", path.display());
        }
    }
}

#[test]
fn secret_test_name_is_hashed_in_shared_list_and_never_shared_raw() {
    let dir = tempdir().unwrap(); init(dir.path());
    let secret = "ghp_abcdefghijklmnopqrstuvwxyz1234567890";
    let safe = scrub_test_name(secret);
    assert_eq!(safe, "secret-faaa7b43e631a9e9");
    let names = vec![safe];
    let (sealed, _, _) = receipt(RunScope::Whole, "linux-x86_64", 100, Verdict::Proven);
    let mut r = sealed.receipt; r.tests.list = test_list_hash(&names);
    let list_hash = r.tests.list.clone(); let sealed = seal_receipt(r);
    let mut store = open_store(dir.path()).unwrap();
    assert!(publish_fixture(&mut store, &sealed, &names, RunScope::Whole, b"", &json!({})).unwrap().1.shared);
    let shared = dir.path().join("validation/jin");
    let list = fs::read_to_string(shared.join("unit").join(format!("tests-{list_hash}.txt"))).unwrap();
    assert_eq!(list, "secret-faaa7b43e631a9e9\n");
    assert_no_secret(&shared, secret);
}
