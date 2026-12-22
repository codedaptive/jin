// codechi:test zut
use crate::manifest_claims::manifest_claims;

#[test]
fn manifest_claims_names_the_files_a_test_was_picked_for() {
    let files: Vec<String> = ["a/Cargo.toml", ".cargo/config.toml", "a/lib.rs"].map(String::from).to_vec();
    for (why, expected) in [
        (vec!["its stored result was recorded before its runner read a/Cargo.toml, which changed"], vec!["a/Cargo.toml"]),
        (vec!["Jin cannot tell whether its stored result read .cargo/config.toml, which changed"], vec![".cargo/config.toml"]),
        (vec![
            "Jin cannot tell whether its stored result read .cargo/config.toml, which changed",
            "its stored result was recorded before its runner read a/Cargo.toml, which changed",
        ], vec!["a/Cargo.toml", ".cargo/config.toml"]),
        (vec!["its stored result was recorded before its runner read b/Cargo.toml, which changed"], vec![]),
        (vec!["reached from the change", "an earlier run read a/Cargo.toml"], vec![]),
        (vec![], vec![]),
    ] {
        let why: Vec<String> = why.into_iter().map(String::from).collect();
        let claimed: Vec<&str> = manifest_claims(&why, &files).map(String::as_str).collect();
        assert_eq!(claimed, expected, "{why:?}");
    }
}
