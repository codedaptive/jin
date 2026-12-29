// codechi:test zut

use cjin_cases::{RunnerConfig, TestRoot};
use cjin_discovery::Refused;

#[test]
fn init_kept_retains_only_visited_non_cargo_non_faulted_listings() {
    let rows = [
        (
            "trace-faulted pytest beside finished pytest",
            vec![("py", "pytest", "tests"), ("py", "pytest", "other")],
            vec!["py:tests", "py:other"],
            vec!["py:tests"],
            vec![],
            vec!["py:tests: listing lost its trace"],
            vec![],
            vec!["py:tests"],
            vec![("py:other", None)],
        ),
        (
            "faulted pytest beside finished pytest",
            vec![("py", "pytest", "broken"), ("py", "pytest", "tests")],
            vec!["py:broken", "py:tests"],
            vec!["py:broken"],
            vec![("py:broken", "tool fault")],
            vec![],
            vec![],
            vec![],
            vec![("py:tests", None)],
        ),
        (
            "failed cargo",
            vec![("rs", "cargo", "crate")],
            vec!["rs:crate"],
            vec!["rs:crate"],
            vec![],
            vec!["rs:crate: build failed"],
            vec![],
            vec![],
            vec![],
        ),
        (
            "finished cargo",
            vec![("rs", "cargo", "crate")],
            vec!["rs:crate"],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
        ),
        (
            "finished pytest",
            vec![("py", "pytest", "tests")],
            vec!["py:tests"],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![("py:tests", None)],
        ),
        (
            "failed pytest not seen",
            vec![("py", "pytest", "tests")],
            vec!["py:tests"],
            vec!["py:tests"],
            vec![],
            vec!["py:tests: collection failed"],
            vec!["py:tests: collection failed"],
            vec![],
            vec![],
        ),
        (
            "finished swift",
            vec![("swift", "swift", "package")],
            vec!["swift:package"],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![("swift:package", None)],
        ),
        (
            "failed swift build",
            vec![("sw", "swift", "pkg")],
            vec!["sw:pkg"],
            vec!["sw:pkg"],
            vec![],
            vec!["sw:pkg: the Swift build of the tests of pkg failed"],
            vec![],
            vec![],
            vec![],
        ),
        (
            "failed pytest shared prefix not seen",
            vec![("py", "pytest", "tests"), ("py", "pytest", "tests_b")],
            vec!["py:tests", "py:tests_b"],
            vec!["py:tests", "py:tests_b"],
            vec![],
            vec!["py:tests_b: B broke", "py:tests: A broke"],
            vec!["py:tests_b: B broke", "py:tests: A broke"],
            vec![],
            vec![],
        ),
        (
            "failed pytest nested roots not seen",
            vec![("py", "pytest", "tests"), ("py", "pytest", "tests:sub")],
            vec!["py:tests", "py:tests:sub"],
            vec!["py:tests", "py:tests:sub"],
            vec![],
            vec!["py:tests:sub: sub broke"],
            vec!["py:tests:sub: sub broke"],
            vec![],
            vec![],
        ),
        (
            "failed pytest whole text not seen",
            vec![("py", "pytest", "tests")],
            vec!["py:tests"],
            vec!["py:tests"],
            vec![],
            vec!["py:tests: short\nthe rest of the listing"],
            vec!["py:tests: short"],
            vec![],
            vec![],
        ),
        (
            "unvisited pytest",
            vec![("py", "pytest", "tests")],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
        ),
    ];
    let mut failures = Vec::new();
    let rows = rows.into_iter().map(|(name, runners, visited, failed, faulted, whole, messages, tracer_faulted, expected)|
        (name, runners, visited, failed, faulted, whole, messages, tracer_faulted, None, vec![], expected)
    ).chain([
        (
            "stopped pytest is not kept", vec![("py", "pytest", "tests")], vec!["py:tests"], vec!["py:tests"],
            vec![], vec![], vec![], vec![], Some(("py:tests", "listing stopped", cjin_runner::StopKind::Ended)), vec![], vec![],
        ),
        (
            "failed pytest whose listing was seen keeps its whole text",
            vec![("py", "pytest", "tests")], vec!["py:tests"], vec!["py:tests"], vec![],
            vec!["py:tests: short\nthe rest of the listing"], vec!["py:tests: short"], vec![], None,
            vec!["py:tests"], vec![("py:tests", Some("py:tests: short\nthe rest of the listing"))],
        ),
        (
            "failed swift build whose listing was seen is not kept",
            vec![("sw", "swift", "pkg")], vec!["sw:pkg"], vec!["sw:pkg"], vec![],
            vec!["sw:pkg: the Swift build of the tests of pkg failed"], vec![], vec![], None, vec!["sw:pkg"], vec![],
        ),
        (
            "top root keeps its written key", vec![("py", "pytest", "")], vec!["py:."], vec![],
            vec![], vec![], vec![], vec![], None, vec![], vec![("py:.", None)],
        ),
        (
            "old empty top key is not kept", vec![("py", "pytest", "")], vec!["py:"], vec![],
            vec![], vec![], vec![], vec![], None, vec![], vec![],
        ),
    ]);
    for (name, runners, visited, failed, faulted, whole, messages, tracer_faulted, stopped, seen, expected) in rows {
        let mut configs: Vec<RunnerConfig> = Vec::new();
        for (name, kind, root) in runners {
            if let Some(runner) = configs.iter_mut().find(|runner| runner.name == name && runner.kind == kind) {
                runner.roots.push(TestRoot::from(root));
            } else {
                configs.push(RunnerConfig {
                    name: name.into(),
                    kind: kind.into(),
                    roots: vec![TestRoot::from(root)],
                    program: None,
                });
            }
        }
        let runners = configs;
        let refused = Refused {
            visited: visited.into_iter().map(String::from).collect(),
            failed: failed.into_iter().map(String::from).collect(),
            seen: seen.into_iter().map(String::from).collect(),
            faulted: faulted.into_iter().map(|(source, message)| (source.into(), message.into())).collect(),
            whole: whole.into_iter().map(String::from).collect(),
            messages: messages.into_iter().map(String::from).collect(),
            tracer_faulted: tracer_faulted.into_iter().map(String::from).collect(),
            stopped: stopped.map(|(source, text, kind)| (source.into(), text.into(), kind)),
            ..Refused::default()
        };
        let expected: Vec<_> = expected.into_iter().map(|(source, why)| (source.to_string(), why.map(String::from))).collect();
        let actual = super::init_kept::init_kept(&runners, &refused);
        if actual != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    let runners = vec![RunnerConfig {
        name: "py".into(),
        kind: "pytest".into(),
        roots: vec![TestRoot::from("tests"), TestRoot::from("other")],
        program: None,
    }];
    let refused = Refused {
        visited: ["py:tests", "py:other"].into_iter().map(String::from).collect(),
        unkept: vec![("py:tests".into(), "py:tests: listing not kept".into(), Vec::new())],
        ..Refused::default()
    };
    let actual = super::init_kept::init_kept(&runners, &refused);
    if actual != vec![("py:other".to_string(), None)] {
        failures.push(format!("unkept pytest beside finished pytest: expected [(\"py:other\", None)], got {actual:?}"));
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
