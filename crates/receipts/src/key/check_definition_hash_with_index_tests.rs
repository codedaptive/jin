use checks::{definition_with_numbers, read_checks, CheckFile, CheckIndex, MeasureNumber};
use sha2::{Digest, Sha256};

use super::{check_definition_hash_with, check_definition_hash_with_index};

/// SHA-256 of `bytes` as lowercase hex, computed here so the expected hash does not come from the code under test.
fn sha256_of(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn one_index_hashes_each_check_with_its_own_numbers() {
    let text = "[[check]]\nid = \"m\"\nrun = \"bench.sh\"\nkind = \"measure\"\nnumbers = { p50_ms = { max = 40 } }\n\n\
                [[check]]\nid = \"a\"\nrun = \"cargo test\"\nrunner = \"cargo\"\n";
    let files = vec![CheckFile { path: "jin.toml".into(), text: text.into() }];
    let read = read_checks(&files, &|_| true);
    assert_eq!(read.problems, Vec::new());
    let index = CheckIndex::new(&files);
    let rows = [
        ("measure", vec![MeasureNumber { name: "p50_ms".into(), min: None, max: Some(40.0) }]),
        ("not a measure", vec![]),
    ];
    assert_eq!(read.checks.len(), rows.len());
    for (check, (case, numbers)) in read.checks.iter().zip(rows) {
        let hash = check_definition_hash_with_index(check, &index);
        assert_eq!(hash, sha256_of(&definition_with_numbers(check, &numbers)), "{case}");
        assert_eq!(hash, check_definition_hash_with(check, &files), "{case}: one-shot form");
    }
}
