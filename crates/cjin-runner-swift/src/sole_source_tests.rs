// codechi:test zut
use super::sole_source;
use crate::Target;

#[test]
fn sole_source_is_the_one_held_file_the_target_compiles() {
    let target = Target {
        name: "A".into(), module: "A".into(), test: true, folder: "Tests/A".into(),
        files: ["Tests/A/Test.swift", "Tests/A/Other.swift", "Tests/A/Fixtures"].map(String::from).into(),
        resources: vec!["Tests/A/Fixtures".into()], ..Target::default()
    };
    for (holders, expected) in [
        (vec!["Tests/A/Test.swift", "Tests/A/Fixtures"], Some("Tests/A/Test.swift")),
        (vec!["Tests/A/Test.swift"], Some("Tests/A/Test.swift")),
        (vec!["Tests/A/Fixtures"], None),
        (vec!["Tests/A/Test.swift", "Tests/A/Other.swift"], None),
        (vec!["Tests/A/Test.swift", "Tests/A/Other.swift", "Tests/A/Fixtures"], None),
        (vec![], None),
    ] {
        let holders: Vec<String> = holders.into_iter().map(String::from).collect();
        assert_eq!(sole_source(&holders, &target), expected.map(String::from), "{holders:?}");
    }
}
