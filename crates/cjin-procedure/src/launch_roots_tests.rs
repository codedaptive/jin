// codechi:test zut
use super::launch_roots;
use cjin_cases::{JinConfig, RunnerConfig, TestCase, TestKind, TestRoot};

#[test]
fn launch_roots_keys_each_case_by_its_runner_and_deepest_configured_root() {
    let config = JinConfig {
        runners: vec![
            RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec![TestRoot::from("a"), TestRoot::from("a/deep")], program: None },
            RunnerConfig { name: "other".into(), kind: "pytest".into(), roots: vec![TestRoot::from("a")], program: None },
            RunnerConfig { name: "top".into(), kind: "pytest".into(), roots: vec![TestRoot::from("")], program: None },
        ],
        ..JinConfig::default()
    };
    let rows = [
        ("py", "a/test_a.py::t", Some("py:a")),
        ("py", "a/deep/test_b.py::t", Some("py:a/deep")),
        ("py", "b/test_c.py::t", None),
        ("missing", "a/test_a.py::t", None),
        ("other", "a/test_a.py::t", Some("other:a")),
        ("top", "b/test_c.py::t", Some("top:.")),
    ];
    let cases = rows.map(|(runner, node, _)| (TestCase {
        id: format!("{runner}:{node}"), runner: runner.into(), kind: TestKind::Pytest { node: node.into() },
    }, vec![]));
    let roots = launch_roots(&config, &cases);
    for ((case, _), (_, _, expected)) in cases.iter().zip(rows) {
        assert_eq!(roots.get(&case.id).map(String::as_str), expected, "{}", case.id);
    }
}
