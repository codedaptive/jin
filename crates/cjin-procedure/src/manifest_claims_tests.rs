// codechi:test zut
use crate::manifest_claims::manifest_claims;

#[test]
fn manifest_claims_is_true_for_the_files_a_test_was_picked_for() {
    let files = ["a/Cargo.toml", ".cargo/config.toml", "a/lib.rs"];
    for (why, expected) in [
        (vec!["its stored result was recorded before its runner read a/Cargo.toml, which changed"], [true, false, false]),
        (vec!["Jin cannot tell whether its stored result read .cargo/config.toml, which changed"], [false, true, false]),
        (vec![
            "Jin cannot tell whether its stored result read .cargo/config.toml, which changed",
            "its stored result was recorded before its runner read a/Cargo.toml, which changed",
        ], [true, true, false]),
        (vec!["its stored result was recorded before its runner read b/Cargo.toml, which changed"], [false, false, false]),
        (vec!["reached from the change", "an earlier run read a/Cargo.toml"], [false, false, false]),
        (vec![], [false, false, false]),
    ] {
        let why: Vec<String> = why.into_iter().map(String::from).collect();
        assert_eq!(files.map(|file| manifest_claims(&why, file)), expected, "{why:?}");
    }
}
