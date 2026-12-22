// codechi:test zut
use super::unplaced_gap::unplaced_gap;

#[test]
fn unplaced_tests_belong_to_the_whole_target() {
    let numbered = |n| (1..=n).map(|i| (format!("t{i:02}"), None)).collect::<Vec<_>>();
    let ten = "t01, t02, t03, t04, t05, t06, t07, t08, t09, t10";
    let first = "sw:Tests/ViewTests/PassageTests/explicitFirst()";
    let kept = "sw:Tests/ViewTests/PassageTests/sampleKept()";
    for (folder, tests, expected, excluded) in [
        ("Tests/Twelve/", numbered(12), &[ten, "and 2 more"][..], &["t11", "t12"][..]),
        ("Tests/Ten/", numbered(10), &[ten], &[" more"]),
        ("Tests/Three/", numbered(3), &["t01, t02, t03"], &[" more"]),
        ("Tests/Found/", vec![("t03".into(), None), ("t01".into(), None), ("t02".into(), None)], &["t03, t01, t02"], &[" more"]),
        ("Tests/ViewTests/", vec![(first.into(), None), (kept.into(), None)], &[first, kept], &[" more"]),
        ("crates/a/src/", vec![
            ("a::first".into(), Some("crates/a/src/x.rs".into())),
            ("a::second".into(), Some("crates/a/src/y.rs".into())),
        ], &["a::first", "a::second"], &[" more"]),
    ] {
        let text = unplaced_gap(folder, &tests);
        for token in expected.iter().copied().chain([folder, "as a whole", "any file the target is built from changes"]) {
            assert!(text.contains(token), "{folder}: missing {token} in {text}");
        }
        for token in excluded.iter().copied().chain(["left out"]) {
            assert!(!text.contains(token), "{folder}: unexpected {token} in {text}");
        }
    }
}
