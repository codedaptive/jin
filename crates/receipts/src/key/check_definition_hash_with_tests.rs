use checks::{definition_with_numbers, read_checks, Check, CheckFile, MeasureNumber};
use sha2::{Digest, Sha256};

use super::check_definition_hash_with;

fn check(text: &str) -> (Check, Vec<CheckFile>) {
    let files = vec![CheckFile { path: "tensile.toml".into(), text: text.into() }];
    let read = read_checks(&files, &|_| true);
    assert_eq!(read.problems, Vec::new(), "{text}");
    (read.checks.into_iter().next().unwrap(), files)
}

/// SHA-256 of `bytes` as lowercase hex, computed here so the expected hash does not come from the code under test.
fn sha256_of(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

fn measure(max: &str) -> String {
    let numbers = format!("numbers = {{ p50_ms = {{ max = {max} }} }}\n");
    format!("[[check]]\nid = \"m\"\nrun = \"bench.sh\"\nkind = \"measure\"\n{numbers}")
}

#[test]
fn the_hash_carries_a_measures_numbers() {
    let mut hashes = Vec::new();
    for (case, max, limit) in [("max 40", "40", 40.0), ("max 50", "50", 50.0)] {
        let (check, files) = check(&measure(max));
        let numbers = [MeasureNumber { name: "p50_ms".into(), min: None, max: Some(limit) }];
        let hash = check_definition_hash_with(&check, &files);
        assert_eq!(hash, sha256_of(&definition_with_numbers(&check, &numbers)), "{case}");
        hashes.push(hash);
    }
    assert_ne!(hashes[0], hashes[1], "a measure whose limit changes gets a new hash");

    let (check, files) = check("[[check]]\nid = \"a\"\nrun = \"cargo test\"\nrunner = \"cargo\"\n");
    let expected = sha256_of(&definition_with_numbers(&check, &[]));
    assert_eq!(check_definition_hash_with(&check, &files), expected, "not a measure");
}
