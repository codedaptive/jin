use super::support::{check, script, TempDir};
use checks::Kind;
use receipts::{Here, Mismatch, Receipt, UNREADABLE_VERSION};
use runners::{RunOptions, Watch};
use std::fs;
use std::time::Duration;

#[test]
fn unreadable_runners_are_recorded_and_never_match() {
    let dir = TempDir::new();
    let inherited = std::env::var_os("PATH").unwrap_or_default();
    let mut failures = Vec::new();
    for (tool, argument, good_output, good_version) in [
        ("go", "version", "go version go1.23.4 darwin/arm64", "1.23.4"),
        ("swift", "--version", "Apple Swift version 6.4.2 (swiftlang-6.4.2.1.9)", "6.4.2"),
        ("vitest", "--version", "vitest/4.1.12 darwin-arm64 node-v26.12.0", "4.1.12"),
    ] {
        for (state, body) in [
            ("good", format!("[ \"$*\" = '{argument}' ] || exit 1\necho '{good_output}'")),
            ("bad", "exit 1".to_owned()),
        ] {
            let folder = dir.outside(&format!("{tool}-{state}"));
            fs::create_dir(&folder).unwrap();
            script(&folder.join(tool), &body, "");
            script(&folder.join("node"), "[ \"$*\" = '--version' ] || exit 1\necho 'v26.12.0'", "");
        }
        let mut check = check(Kind::Test, Some(tool), &[tool, "test"]);
        for (label, recorded, current) in [
            ("recorded good, probe fails now", "good", "bad"),
            ("made while failing, still fails", "bad", "bad"),
            ("made while failing, reads now", "bad", "good"),
        ] {
            let mut versions = |state: &str| {
                let path = std::env::join_paths(
                    std::iter::once(dir.outside(&format!("{tool}-{state}")))
                        .chain(std::env::split_paths(&inherited)),
                ).unwrap();
                check.env.insert("PATH".into(), path.to_str().unwrap().into());
                runners::tool_versions(&check, &dir.path(""))
            };
            let recorded_versions = versions(recorded);
            let current_versions = versions(current);
            for (state, map) in [(recorded, &recorded_versions), (current, &current_versions)] {
                let expected = if state == "good" { good_version } else { UNREADABLE_VERSION };
                if map.get(tool).map(String::as_str) != Some(expected) {
                    failures.push(format!("{tool}: {label}: {state} probe expected {expected:?}, got {map:?}"));
                }
            }
            let receipt = Receipt {
                platform: receipts::current_platform(),
                tools: recorded_versions,
                ..Default::default()
            };
            let here = Here { platform: receipts::current_platform(), tools: current_versions };
            let mismatch = receipts::mismatch_of(&receipt, &here);
            if !matches!(&mismatch, Some(Mismatch::Tool { name, .. }) if name == tool) {
                failures.push(format!("{tool}: {label}: expected tool mismatch, got {mismatch:?}"));
            }
        }
    }

    let folder = dir.outside("pytest-tools");
    fs::create_dir(&folder).unwrap();
    script(&folder.join("pytest"), "exit 1", "");
    let path = std::env::join_paths(std::iter::once(folder.clone()).chain(std::env::split_paths(&inherited))).unwrap();
    let mut direct = check(Kind::Test, Some("pytest"), &["pytest", "-v"]);
    direct.env.insert("PATH".into(), path.to_str().unwrap().into());
    let direct_versions = runners::tool_versions(&direct, &dir.path(""));
    if direct_versions.get("pytest").map(String::as_str) != Some(UNREADABLE_VERSION) {
        failures.push(format!("pytest direct: expected {UNREADABLE_VERSION:?}, got {direct_versions:?}"));
    }

    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn unreadable_launcher_and_node_versions_match_run_and_status() {
    let mut failures = Vec::new();
    for (label, runner, command, lock, expected) in [
        ("pdm pinned", "pytest", &["pdm", "run", "pytest", "-v"][..],
            Some(("pdm.lock", "[[package]]\nname = \"pytest\"\nversion = \"9.1.1\"\n")), None),
        ("poetry lock without pytest", "pytest", &["poetry", "run", "pytest", "-v"][..],
            Some(("poetry.lock", "[[package]]\nname = \"requests\"\nversion = \"1.0.0\"\n\n[[package]]\nname = \"pytest-cov\"\nversion = \"1.0.0\"\n")), Some("(unreadable)")),
        ("env", "pytest", &["env", "CI=1", "pytest", "-v"][..], None, Some("9.1.1")),
        ("hatch", "pytest", &["hatch", "run", "pytest", "-v"][..], None, Some("(unreadable)")),
        ("uvx", "pytest", &["uvx", "pytest", "-v"][..], None, Some("(unreadable)")),
        ("node vitest", "vitest", &["node", "node_modules/.bin/vitest", "run"][..], None, Some("4.1.12")),
        ("node unknown", "vitest", &["node", "scripts/test.js", "run"][..], None, Some("(unreadable)")),
    ] {
        let dir = TempDir::new();
        let folder = dir.outside("tools");
        fs::create_dir(&folder).unwrap();
        for tool in ["pdm", "poetry", "pytest", "hatch", "uvx"] {
            script(&folder.join(tool), "echo 'pytest 9.1.1'", "");
        }
        script(&folder.join("node"), "if [ \"$*\" = '--version' ]; then echo 'v26.12.0'; else exec /bin/sh \"$@\"; fi", "");
        script(&folder.join("vitest"), "echo 'vitest/9.9.9 darwin-arm64 node-v26.12.0'", "");
        fs::create_dir_all(dir.path("node_modules/.bin")).unwrap();
        script(&dir.path("node_modules/.bin/vitest"), "echo 'vitest/4.1.12 darwin-arm64 node-v26.12.0'", "");
        fs::create_dir(dir.path("scripts")).unwrap();
        script(&dir.path("scripts/test.js"), "echo 'vitest/4.1.12 darwin-arm64 node-v26.12.0'", "");
        if let Some((name, contents)) = lock {
            fs::write(dir.path(name), contents).unwrap();
        }
        let inherited = std::env::var_os("PATH").unwrap_or_default();
        let path = std::env::join_paths(std::iter::once(folder).chain(std::env::split_paths(&inherited))).unwrap();
        let mut check = check(Kind::Test, Some(runner), command);
        check.env.insert("PATH".into(), path.to_str().unwrap().into());
        let watch = Watch { tick: Duration::from_millis(100), ..Watch::default() };
        let (_, run_versions) = runners::run_check_and_versions(
            &check, &dir.path(""), &dir.outside("output.log"), &dir.outside("scratch"), &watch,
            &RunOptions::default(),
        );
        let status_versions = runners::tool_versions(&check, &dir.path(""));
        for (source, map) in [("run", &run_versions), ("status", &status_versions)] {
            if map.get(runner).map(String::as_str) != expected {
                failures.push(format!("{label}: {source} expected {expected:?}, got {map:?}"));
            }
        }
        if run_versions != status_versions {
            failures.push(format!("{label}: maps differ: run {run_versions:?}, status {status_versions:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
