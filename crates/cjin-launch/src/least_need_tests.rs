// codechi:test zut
use super::Launch;
use cjin_cases::{TestCase, TestKind};
use std::time::Duration;

#[test]
fn least_need_is_the_least_file_run_need() {
    let case = |node: &str| TestCase { id: format!("py:{node}"), runner: "py".into(), kind: TestKind::Pytest { node: node.into() } };
    for (label, nodes, durations, expected) in [
        ("empty", vec![], vec![], 0),
        ("later file fits", vec!["a::one", "a::two", "b::one"], vec![("a::one", 60_000), ("a::two", 60_000), ("b::one", 1_000)], 1_000),
        ("missing duration", vec!["a::one", "b::one"], vec![("a::one", 60_000)], 0),
        ("a file's tests add up", vec!["a::one", "a::two", "b::one"], vec![("a::one", 3_000), ("a::two", 3_000), ("b::one", 4_000)], 4_000),
    ] {
        let cases: Vec<_> = nodes.into_iter().map(|node| (case(node), Vec::new())).collect();
        let launch = Launch {
            durations: durations.into_iter().map(|(node, ms)| (format!("py:{node}"), ms)).collect(),
            files: cases.iter().map(|(case, _)| (case.id.clone(), case.file())).collect(),
            ..Launch::default()
        };
        assert_eq!(launch.least_need(&cases), Duration::from_millis(expected), "{label}");
    }
}
