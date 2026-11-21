use checks::{read_checks, Check, CheckFile};

use super::check_definition_hash;

fn check(text: &str) -> Check {
    let read = read_checks(&[CheckFile { path: "tensile.toml".into(), text: text.into() }], &|_| true);
    assert_eq!(read.problems, Vec::new());
    read.checks.into_iter().next().unwrap()
}

#[test]
fn the_hash_is_sha256_of_the_definition_bytes() {
    // The definition, written out by hand from the version 1 format:
    // "tensile-check-definition 1\nkind test\nrunner 5:cargo\nlevel -\nrun 2 5:cargo 4:test\ncover repository\n
    //  starts -\nalso 0\nenv 0\n", hashed with `shasum -a 256`.
    let check = check("[[check]]\nid = \"a\"\nrun = \"cargo test\"\nrunner = \"cargo\"\n");
    assert_eq!(check_definition_hash(&check), "f668a9ea6bb9025f0ec674847f006a1a2f80968fef8c1182ffbbd3ca01c70776");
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
