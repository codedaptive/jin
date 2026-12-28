// codechi:test zut
use crate::node_parts::node_parts;
use cjin_cases::{RunnerConfig, ZoneConfig};
use cjin_nodes::{Tree, ROOT};

#[test]
fn a_node_lists_its_own_parts_of_a_pytest_or_swift_root_and_the_whole_root_otherwise() {
    let zone = |name: &str, paths: &[&str]| ZoneConfig {
        name: name.into(), paths: paths.iter().map(|p| p.to_string()).collect(), shared: false,
    };
    let zones = [zone("a", &["a"]), zone("two", &["a/one", "a/two"]), zone("beside", &["a/one", "b/x"])];
    let tree = Tree::build(&["zut".into()], &zones, &[]);
    let runner = |kind: &str| RunnerConfig { name: "r".into(), kind: kind.into(), roots: vec!["a".into()], program: None };
    for (id, kind, root, expected) in [
        ("zone:a", "pytest", "a", vec!["a"]),
        ("zone:a", "pytest", "a/v2", vec!["a/v2"]),
        ("zone:two", "pytest", "a", vec!["a/one", "a/two"]),
        ("zone:two", "swift", "a", vec!["a/one", "a/two"]),
        ("zone:two", "cargo", "a", vec!["a"]),
        ("zone:beside", "pytest", "a", vec!["a/one"]),
        (ROOT, "pytest", "a", vec!["a"]),
    ] {
        assert_eq!(node_parts(&tree, id, &runner(kind), root), expected, "{id} {kind} {root}");
    }
}
