// codechi:test zut
use super::CargoBuild;

#[test]
fn is_gone_requires_known_targets_and_no_matching_harness() {
    for (kind, binary, targets, expected) in [
        ("test", None, None, false),
        ("doc", None, Some(vec![]), false),
        ("test", Some("test/x"), Some(vec![]), false),
        ("test", None, Some(vec!["test/x"]), false),
        ("test", None, Some(vec![]), true),
        ("unit", None, Some(vec!["bin/x"]), false),
        ("unit", Some("bin/x"), Some(vec![]), false),
        ("unit", None, Some(vec![]), true),
    ] {
        let build = CargoBuild {
            binaries: binary.into_iter().map(|key| (key.into(), "exe".into())).collect(),
            targets: targets.map(|keys| keys.into_iter().map(String::from).collect()),
            ..CargoBuild::default()
        };
        assert_eq!(build.is_gone(kind, "x"), expected, "{kind} {binary:?} {:?}", build.targets);
    }
}
