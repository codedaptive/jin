// codechi:test zut
use super::sole_source;
use crate::Target;

#[test]
fn sole_source_is_the_declaring_source_or_the_targets_only_source() {
    let a = Target {
        name: "A".into(), module: "A".into(), test: true, folder: "Tests/A".into(),
        files: ["Tests/A/Test.swift", "Tests/A/Other.swift", "Tests/A/Fixtures"].map(String::from).into(),
        resources: vec!["Tests/A/Fixtures".into()], ..Target::default()
    };
    let b = Target {
        name: "B".into(), module: "B".into(), test: true, folder: "Tests/B".into(),
        files: ["Tests/B/Only.swift", "Tests/B/Fixtures"].map(String::from).into(),
        resources: vec!["Tests/B/Fixtures".into()], ..Target::default()
    };
    for (row, target, paths, expected) in [
        ("resource does not count", &a, Some(vec!["Tests/A/Test.swift", "Tests/A/Fixtures/data.json"]), Some("Tests/A/Test.swift")),
        ("one distinct source", &a, Some(vec!["Tests/A/Test.swift", "Tests/A/Test.swift"]), Some("Tests/A/Test.swift")),
        ("several sources", &a, Some(vec!["Tests/A/Test.swift", "Tests/A/Other.swift"]), None),
        ("no answer", &a, None, None),
        ("no declaration", &a, Some(vec![]), None),
        ("only source without answer", &b, None, Some("Tests/B/Only.swift")),
        ("only source without declaration", &b, Some(vec![]), Some("Tests/B/Only.swift")),
    ] {
        let declared: Option<Vec<String>> = paths.map(|v| v.into_iter().map(String::from).collect());
        assert_eq!(sole_source(declared.as_deref(), target).as_deref(), expected, "{row}");
    }
}
