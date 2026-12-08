use std::cell::RefCell;
use std::collections::BTreeMap;

use checks::{Check, Kind};

use super::test_check::check;
use super::versions_from::versions_from;

const CARGO_LINE: &str = "cargo 1.82.0 (8f40fc59f 2024-08-21)\n";
const RUSTC_LINE: &str = "rustc 1.82.0 (f6e511eec 2024-10-15)\n";

/// One case: the check, each tool's output, the expected map and the tools asked.
struct Row<'a> {
    name: &'a str,
    check: Check,
    outputs: &'a [(&'a str, Option<&'a str>)],
    expected: &'a [(&'a str, &'a str)],
    asked: &'a [&'a str],
}

#[test]
fn versions_come_from_the_cargo_and_rustc_lines_of_a_cargo_check() {
    let cargo = || check(Kind::Test, Some("cargo"), &["cargo", "test"]);
    let both: &[&str] = &["cargo", "rustc"];
    let mut command_with_tool = check(Kind::Command, None, &["make", "lint"]);
    command_with_tool.tools = vec!["docker".into()];
    let mut command_with_go = check(Kind::Command, None, &["make", "lint"]);
    command_with_go.tools = vec!["go".into()];
    let mut cargo_with_tool = cargo();
    cargo_with_tool.tools = vec!["jq".into()];
    let mut measure_with_tool = check(Kind::Measure, None, &["probe"]);
    measure_with_tool.tools = vec!["probe".into()];
    let mut swift_declared_twice = check(Kind::Test, Some("swift"), &["swift", "test"]);
    swift_declared_twice.tools = vec!["swift".into(), "swift".into()];
    let mut swift_declaring_swift = check(Kind::Test, Some("swift"), &["swift", "test"]);
    swift_declaring_swift.tools = vec!["swift".into()];
    let rows = [
        Row {
            name: "both read",
            check: cargo(),
            outputs: &[("cargo", Some(CARGO_LINE)), ("rustc", Some(RUSTC_LINE))],
            expected: &[("cargo", "1.82.0"), ("rustc", "1.82.0")],
            asked: both,
        },
        Row {
            name: "no cargo output",
            check: cargo(),
            outputs: &[("cargo", None), ("rustc", Some(RUSTC_LINE))],
            expected: &[("cargo", "(unreadable)"), ("rustc", "1.82.0")],
            asked: both,
        },
        Row {
            name: "unreadable rustc",
            check: cargo(),
            outputs: &[("cargo", Some(CARGO_LINE)), ("rustc", Some("error: no such toolchain\n"))],
            expected: &[("cargo", "1.82.0"), ("rustc", "(unreadable)")],
            asked: both,
        },
        Row {
            name: "neither",
            check: cargo(),
            outputs: &[],
            expected: &[("cargo", "(unreadable)"), ("rustc", "(unreadable)")],
            asked: both,
        },
        Row {
            name: "command check",
            check: check(Kind::Command, None, &["make", "lint"]),
            outputs: &[("cargo", Some(CARGO_LINE)), ("rustc", Some(RUSTC_LINE))],
            expected: &[],
            asked: &[],
        },
        Row {
            name: "junit check",
            check: check(Kind::Test, Some("junit"), &["pytest"]),
            outputs: &[("cargo", Some(CARGO_LINE)), ("rustc", Some(RUSTC_LINE))],
            expected: &[],
            asked: &[],
        },
        Row {
            name: "declared tool on a command check",
            check: command_with_tool,
            outputs: &[("docker", Some("Docker version 24.0.6, build ed223bc\n"))],
            expected: &[("docker", "24.0.6")],
            asked: &["docker"],
        },
        Row {
            name: "declared go on a command check read from go version output",
            check: command_with_go,
            outputs: &[("go", Some("go version go1.23.4 darwin/arm64\n"))],
            expected: &[("go", "1.23.4")],
            asked: &["go"],
        },
        Row {
            name: "cargo check with a declared tool",
            check: cargo_with_tool,
            outputs: &[("cargo", Some(CARGO_LINE)), ("rustc", Some(RUSTC_LINE)), ("jq", Some("jq-1.7.1\n"))],
            expected: &[("cargo", "1.82.0"), ("rustc", "1.82.0"), ("jq", "jq-1.7.1")],
            asked: &["cargo", "rustc", "jq"],
        },
        Row {
            name: "unreadable declared tool on a measure",
            check: measure_with_tool,
            outputs: &[("probe", None)],
            expected: &[("probe", "(unreadable)")],
            asked: &["probe"],
        },
        Row {
            name: "declared runner tool the runner could not read",
            check: swift_declared_twice,
            outputs: &[("swift", None)],
            expected: &[("swift", "(unreadable)")],
            asked: &["swift"],
        },
        Row {
            name: "a declared runner tool the runner could not read is not asked again",
            check: swift_declaring_swift,
            outputs: &[("swift", Some("swift-custom 1.9.0\n"))],
            expected: &[("swift", "(unreadable)")],
            asked: &["swift"],
        },
    ];
    let mut failures = Vec::new();
    for row in rows {
        let asked = RefCell::new(Vec::new());
        let output = |tool: &str| {
            asked.borrow_mut().push(tool.to_string());
            row.outputs.iter().find(|(name, _)| *name == tool).and_then(|(_, output)| output.map(str::to_string))
        };
        let versions = versions_from(&row.check, &output);
        let expected: BTreeMap<String, String> =
            row.expected.iter().map(|(tool, version)| (tool.to_string(), version.to_string())).collect();
        if versions != expected {
            failures.push(format!("row: {}: versions {versions:?}, expected {expected:?}", row.name));
        }
        let asked = asked.into_inner();
        if asked != row.asked {
            failures.push(format!("row: {}: asked {asked:?}, expected {:?}", row.name, row.asked));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
