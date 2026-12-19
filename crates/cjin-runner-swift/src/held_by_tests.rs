// codechi:test zut
use super::held_by;

#[test]
fn held_by_counts_a_file_inside_a_held_folder() {
    let holders: Vec<String> = ["Tests/A/Test.swift", "Tests/A/Fixtures"].map(String::from).into();
    for (file, expected) in [
        ("Tests/A/Test.swift", true),
        ("Tests/A/Fixtures", true),
        ("Tests/A/Fixtures/data.json", true),
        ("Tests/A/Fixtures/deep/more.json", true),
        ("Tests/A/FixturesOther.json", false),
        ("Tests/A/Extra.swift", false),
        ("Tests/B/Test.swift", false),
    ] {
        assert_eq!(held_by(&holders, file), expected, "{file}");
    }
}
