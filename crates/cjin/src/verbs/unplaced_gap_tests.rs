// codechi:test zut
use super::unplaced_gap::unplaced_gap;

#[test]
fn unplaced_tests_belong_to_the_whole_target() {
    for (folder, tests) in [
        ("Tests/ViewTests/", [
            ("sw:Tests/ViewTests/PassageTests/explicitFirst()".into(), None),
            ("sw:Tests/ViewTests/PassageTests/sampleKept()".into(), None),
        ]),
        ("crates/a/src/", [
            ("a::first".into(), Some("crates/a/src/x.rs".into())),
            ("a::second".into(), Some("crates/a/src/y.rs".into())),
        ]),
    ] {
        let text = unplaced_gap(folder, &tests);
        for token in [folder, "2 tests", tests[0].0.as_str(), "as a whole", "any file the target is built from changes"] {
            assert!(text.contains(token), "{folder}: missing {token} in {text}");
        }
        assert!(!text.contains("left out"), "{folder}: {text}");
    }
}
