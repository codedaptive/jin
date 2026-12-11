use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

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
    let mut poetry_declaring_pytest = poetry();
    poetry_declaring_pytest.tools = vec!["pytest".into()];
    let mut poetry_in_sub = poetry();
    poetry_in_sub.file = "sub/jin.toml".into();
    let poetry_lock = Some("[[package]]\nname = \"pytest\"\nversion = \"9.1.1\"\n");
    let yarn = check(Kind::Test, Some("vitest"), &["yarn", "vitest", "run"]);
    // Label, check, inherited RUSTC, /repo/poetry.lock, expected asks, expected versions.
    let mut rows = vec![
        ("inherited rustc", cargo(), Some("/opt/x/rustc"), None,
            vec![("cargo", vec!["--version"]), ("/opt/x/rustc", vec!["--version"])],
            vec![("cargo", "1.82.0"), ("rustc", "1.70.0")]),
        ("default rustc", cargo(), None, None,
            vec![("cargo", vec!["--version"]), ("rustc", vec!["--version"])],
            vec![("cargo", "1.82.0"), ("rustc", "1.70.0")]),
        ("declared docker", docker, None, None, vec![("docker", vec!["--version"])], vec![("docker", "24.0.6")]),
        ("declared go on a cargo check", cargo_with_go, None, None,
            vec![("cargo", vec!["--version"]), ("rustc", vec!["--version"]), ("go", vec!["version"])],
            vec![("cargo", "1.82.0"), ("rustc", "1.70.0"), ("go", "1.23.4")]),
        ("poetry pytest pinned by its lock", poetry(), None, poetry_lock, vec![], vec![]),
        ("poetry pytest declared, pinned by its lock", poetry_declaring_pytest, None, poetry_lock, vec![], vec![]),
        ("poetry pytest unlocked", poetry(), None, None, vec![], vec![("pytest", "(unreadable)")]),
        ("poetry pytest, check file in a subfolder", poetry_in_sub, None, poetry_lock, vec![], vec![]),
        ("env pytest", check(Kind::Test, Some("pytest"), &["env", "CI=1", "pytest", "-v"]), None, None,
            vec![("env", vec!["CI=1", "pytest", "--version"])], vec![("pytest", "9.1.1")]),
        ("python3 -m pytest", check(Kind::Test, Some("pytest"), &["python3", "-m", "pytest"]),
            None, None, vec![("python3", vec!["-m", "pytest", "--version"])], vec![("pytest", "9.1.1")]),
        ("direct pytest that cannot be run", check(Kind::Test, Some("pytest"), &["pytest", "-v"]),
            None, None, vec![("pytest", vec!["--version"])], vec![("pytest", "(unreadable)")]),
        ("vitest through yarn", yarn, None, None,
            vec![("node", vec!["--version"]), ("yarn", vec!["--silent", "exec", "--", "vitest", "--version"])],
            vec![("node", "26.12.0"), ("vitest", "4.1.12")]),
    ];
    // On Windows the yarn probe reads the disk; vitest_probe_form_tests proves the Windows yarn form.
    if cfg!(windows) {
        rows.retain(|row| row.0 != "vitest through yarn");
    }
    let mut failures = Vec::new();
    for (label, check, rustc, lock, expected_calls, expected_versions) in rows {
        let cwd = if check.file == "sub/jin.toml" { "/repo/sub" } else { "/repo" };
        let base = Cmd {
            args: check.run[1..].iter().map(OsString::from).collect(),
            cwd: Some(PathBuf::from(cwd)),
            ..Cmd::new(&check.run[0])
        };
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
                Some("poetry" | "python3" | "env") => Some("pytest 9.1.1\n".to_owned()),
                Some("node") => Some("v26.12.0\n".to_owned()),
                Some("yarn") => Some("vitest/4.1.12 darwin-arm64 node-v26.12.0\n".to_owned()),
                _ => None,
            }
        };
        let inherited = |name: &str| (name == "RUSTC").then(|| rustc.map(OsString::from)).flatten();
        let read = |path: &Path| lock.filter(|_| path == Path::new("/repo/poetry.lock")).map(str::to_owned);
        let versions = versions_with(&check, &base, &inherited, &ask, &read);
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
