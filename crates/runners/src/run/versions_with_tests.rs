use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};

use checks::Kind;
use procio::Cmd;

use super::test_check::check;
use super::versions_with::versions_with;

#[test]
fn versions_with_uses_inherited_rustc_and_probes_declared_tools() {
    let cargo = || check(Kind::Test, Some("cargo"), &["cargo", "test"]);
    let mut docker = check(Kind::Command, None, &["make", "lint"]);
    docker.tools = vec!["docker".into()];
    let mut cargo_with_go = cargo();
    cargo_with_go.tools = vec!["go".into()];
    let poetry = || check(Kind::Test, Some("pytest"), &["poetry", "run", "pytest", "-v"]);
    let yarn = || check(Kind::Test, Some("vitest"), &["yarn", "vitest", "run"]);
    let yarn_calls = || vec![("node", vec!["--version"]), ("yarn", vec!["--silent", "exec", "--", "vitest", "--version"])];
    let yarn_versions = || vec![("node", "26.12.0"), ("vitest", "4.1.12")];
    // Label, check, inherited RUSTC, whether launchers may start, expected asks, expected versions.
    let rows = [
        ("inherited rustc", cargo(), Some("/opt/x/rustc"), false,
            vec![("cargo", vec!["--version"]), ("/opt/x/rustc", vec!["--version"])],
            vec![("cargo", "1.82.0"), ("rustc", "1.70.0")]),
        ("default rustc", cargo(), None, false,
            vec![("cargo", vec!["--version"]), ("rustc", vec!["--version"])],
            vec![("cargo", "1.82.0"), ("rustc", "1.70.0")]),
        ("declared docker", docker, None, false, vec![("docker", vec!["--version"])], vec![("docker", "24.0.6")]),
        ("declared go on a cargo check", cargo_with_go, None, false,
            vec![("cargo", vec!["--version"]), ("rustc", vec!["--version"]), ("go", vec!["version"])],
            vec![("cargo", "1.82.0"), ("rustc", "1.70.0"), ("go", "1.23.4")]),
        ("poetry pytest, no launcher started", poetry(), None, false, vec![], vec![]),
        ("poetry pytest, launchers allowed", poetry(), None, true,
            vec![("poetry", vec!["run", "pytest", "--version"])], vec![("pytest", "9.1.1")]),
        ("python3 -m pytest, no launcher started", check(Kind::Test, Some("pytest"), &["python3", "-m", "pytest"]),
            None, false, vec![("python3", vec!["-m", "pytest", "--version"])], vec![("pytest", "9.1.1")]),
        ("vitest through yarn, asked with launchers off", yarn(), None, false, yarn_calls(), yarn_versions()),
        ("vitest through yarn, launchers allowed", yarn(), None, true, yarn_calls(), yarn_versions()),
    ];
    let mut failures = Vec::new();
    for (label, check, rustc, starts_launchers, expected_calls, expected_versions) in rows {
        let base = Cmd { args: check.run[1..].iter().map(OsString::from).collect(), ..Cmd::new(&check.run[0]) };
        let calls = RefCell::new(Vec::new());
        let ask = |given: &Cmd, program: &OsStr, args: &[OsString]| {
            if given != &base {
                calls.borrow_mut().push(("wrong base".into(), vec![]));
            }
            calls.borrow_mut().push((program.to_string_lossy().into_owned(), args.to_vec()));
            match program.to_str() {
                Some("cargo") => Some("cargo 1.82.0 (shim)".to_owned()),
                Some("rustc" | "/opt/x/rustc") => Some("rustc 1.70.0 (shim)".to_owned()),
                Some("docker") => Some("Docker version 24.0.6, build x".to_owned()),
                Some("go") if args == [OsString::from("version")] => Some("go version go1.23.4 darwin/arm64\n".to_owned()),
                Some("poetry" | "python3") => Some("pytest 9.1.1\n".to_owned()),
                Some("node") => Some("v26.12.0\n".to_owned()),
                Some("yarn") => Some("vitest/4.1.12 darwin-arm64 node-v26.12.0\n".to_owned()),
                _ => None,
            }
        };
        let inherited = |name: &str| (name == "RUSTC").then(|| rustc.map(OsString::from)).flatten();
        let versions = versions_with(&check, &base, &inherited, &ask, starts_launchers);
        let expected_calls: Vec<(String, Vec<OsString>)> = expected_calls.into_iter()
            .map(|(program, args)| (program.into(), args.into_iter().map(OsString::from).collect())).collect();
        let expected_versions: BTreeMap<String, String> = expected_versions.into_iter()
            .map(|(tool, version)| (tool.into(), version.into())).collect();
        let calls = calls.into_inner();
        if calls != expected_calls || versions != expected_versions {
            failures.push(format!("{label}: calls {calls:?}, expected {expected_calls:?}; versions {versions:?}, expected {expected_versions:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
