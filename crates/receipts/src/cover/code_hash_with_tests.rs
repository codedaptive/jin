use super::{code_hash_with, CoverEntry, CoverRules, EntryContent};

fn file(path: &str, bytes: &[u8]) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::File { executable: false, bytes: bytes.to_vec() } }
}

#[test]
fn each_line_carries_the_digest_given() {
    let a = file("src/a", b"abc");
    let b = file("src/b", b"def");
    let jin = file("validation/jin/unit/r.json", b"{}");
    // sha256("src/a\0x\nsrc/b\0x\n"), from shasum.
    assert_eq!(
        code_hash_with(&[&jin, &b, &a], &CoverRules::default(), &|_| "x".to_owned()),
        "1e8529fc8cf1a915c196ff589614a963bc09fa5c942a688f658a1f7dba110dd3"
    );
}
