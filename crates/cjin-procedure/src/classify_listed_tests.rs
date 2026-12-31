// codechi:test zut
use super::listed_source;
use cjin_cases::{RunnerConfig, TestCase, TestKind};
use std::collections::BTreeMap;

fn config(name: &str, roots: &[&str]) -> RunnerConfig {
    RunnerConfig { name: name.into(), kind: "pytest".into(), roots: roots.iter().map(|root| (*root).into()).collect(), program: None }
}

#[test]
fn listed_source_files_a_test_under_the_deepest_root_that_was_listed() {
    let configs = [config("py", &["b", "b/late"]), config("other", &["b/late"])];
    let feedback = [config("py", &["b/late/more"])];
    for (label, listed, expected) in [
        ("both roots listed", vec!["py:b", "py:b/late"], Some("py:b/late")),
        ("the deeper root cut", vec!["py:b"], Some("py:b")),
        ("the deeper root listed by another runner only", vec!["py:b", "other:b/late"], Some("py:b")),
        ("a feedback root listed", vec!["py:b", "py:b/late", "py:b/late/more"], Some("py:b/late/more")),
        ("no root listed", vec![], None),
    ] {
        let node = "b/late/more/test_cut.py::test_cut";
        let case = TestCase { id: format!("py:{node}"), runner: "py".into(), kind: TestKind::Pytest { node: node.into() } };
        let listed = listed.into_iter().map(|source| (source.to_string(), Vec::new())).collect::<BTreeMap<_, _>>();
        assert_eq!(listed_source(&case, &configs, &feedback, &listed).as_deref(), expected, "{label}");
    }
}
