// codechi:test zut
mod least_need {
    use crate::least_need::least_need;
    use cjin_cases::{TestCase, TestKind};
    use cjin_launch::Launch;
    use std::time::Duration;

    #[test]
    fn finds_the_least_case_need() {
        let case = |node: &str| TestCase { id: format!("py:{node}"), runner: "py".into(), kind: TestKind::Pytest { node: node.into() } };
        for (label, nodes, durations, expected) in [
            ("empty", vec![], vec![], 0),
            ("later file fits", vec!["a::one", "a::two", "b::one"], vec![("a::one", 60000), ("a::two", 60000), ("b::one", 1000)], 1000),
            ("missing duration", vec!["a::one", "b::one"], vec![("a::one", 60000)], 0),
            ("all stored", vec!["a::one", "b::one", "c::one"], vec![("a::one", 3000), ("b::one", 2000), ("c::one", 4000)], 2000),
        ] {
            let launch = Launch { durations: durations.into_iter().map(|(node, ms)| (format!("py:{node}"), ms)).collect(), ..Launch::default() };
            let to_run: Vec<_> = nodes.into_iter().map(|node| (case(node), Vec::new())).collect();
            assert_eq!(least_need(&launch, &to_run), Duration::from_millis(expected), "{label}");
        }
    }
}
