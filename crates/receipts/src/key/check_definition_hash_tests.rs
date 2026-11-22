use checks::{definition, read_checks, Check, CheckFile};
use sha2::{Digest, Sha256};

use super::check_definition_hash;

fn check(text: &str) -> Check {
    let read = read_checks(&[CheckFile { path: "tensile.toml".into(), text: text.into() }], &|_| true);
    assert_eq!(read.problems, Vec::new());
    read.checks.into_iter().next().unwrap()
}

#[test]
fn the_hash_is_sha256_of_the_definition_bytes() {
    // Pins of the definition format belong to the checks crate's own tests; this test proves the hash is the
    // SHA-256 of whatever bytes checks::definition writes. For reference only, not asserted: the `short` fixture
    // hashes to f668a9ea6bb9025f0ec674847f006a1a2f80968fef8c1182ffbbd3ca01c70776 in format 1 and to
    // 0822773da23e72a2c00b621c085df763b0c572a4d84070e3d48edde195969417 in format 2.
    let short = check("[[check]]\nid = \"a\"\nrun = \"cargo test\"\nrunner = \"cargo\"\n");
    let all = check("[[check]]\nid = \"a\"\nrun = \"cargo test --all\"\nrunner = \"cargo\"\n");
    for check in [&short, &all] {
        let expected = Sha256::digest(definition(check)).iter().map(|b| format!("{b:02x}")).collect::<String>();
        assert_eq!(check_definition_hash(check), expected);
    }
    assert_ne!(check_definition_hash(&short), check_definition_hash(&all));
}

#[test]
fn the_hash_is_64_lowercase_hex() {
    let check = check(
        "[[check]]\nid = \"B\"\nrun = [\"X\", \"Y Z\"]\nkind = \"command\"\nenv = { K = \"V\" }\nlevel = \"Unit\"\n",
    );
    let hash = check_definition_hash(&check);
    assert_eq!(hash.len(), 64);
    assert!(hash.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)), "{hash}");
}
