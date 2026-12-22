// codechi:test zut
use super::stored_file_tests::after_edit;
use cjin_runner::Runner;

#[test]
fn kept_file_of_uses_the_newest_placement_after_an_edit() {
    for (id, file, expected) in [
        ("r:a/unit/a::t", "a/src/n.rs", Some("a/src/n.rs")),
        ("r:a/unit/a::t", "a/src/gone.rs", None),
        ("r:a/unit/a::other", "a/src/n.rs", Some("a/src/m.rs")),
    ] {
        after_edit(id, file, |runner, case| {
            assert_eq!(runner.kept_file_of(case).unwrap().as_deref(), expected, "{id} {file}");
            assert_eq!(runner.placement("a", &case.id).unwrap(), None);
            assert_eq!(runner.kept_place("a", &case.id).unwrap(), None);
        });
    }
}
