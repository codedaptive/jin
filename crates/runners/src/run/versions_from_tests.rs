use std::cell::RefCell;
use std::collections::BTreeMap;

use checks::{Check, Kind};

use super::test_check::check;
use super::versions_from::versions_from;

const CARGO_LINE: &str = "cargo 1.82.0 (8f40fc59f 2024-08-21)\n";
const RUSTC_LINE: &str = "rustc 1.82.0 (f6e511eec 2024-10-15)\n";

/// One case: the check, what `cargo --version` and `rustc --version` give, the expected map and the tools asked.
struct Row<'a> {
    name: &'a str,
    check: Check,
    cargo: Option<&'a str>,
    rustc: Option<&'a str>,
    expected: &'a [(&'a str, &'a str)],
    asked: &'a [&'a str],
}

#[test]
fn versions_come_from_the_cargo_and_rustc_lines_of_a_cargo_check() {
    let cargo = || check(Kind::Test, Some("cargo"), &["cargo", "test"]);
    let both: &[&str] = &["cargo", "rustc"];
    let rows = [
        Row {
            name: "both read",
            check: cargo(),
            cargo: Some(CARGO_LINE),
            rustc: Some(RUSTC_LINE),
            expected: &[("cargo", "1.82.0"), ("rustc", "1.82.0")],
            asked: both,
        },
        Row {
            name: "no cargo output",
            check: cargo(),
            cargo: None,
            rustc: Some(RUSTC_LINE),
            expected: &[("rustc", "1.82.0")],
            asked: both,
        },
        Row {
            name: "unreadable rustc",
            check: cargo(),
            cargo: Some(CARGO_LINE),
            rustc: Some("error: no such toolchain\n"),
            expected: &[("cargo", "1.82.0")],
            asked: both,
        },
        Row { name: "neither", check: cargo(), cargo: None, rustc: None, expected: &[], asked: both },
        Row {
            name: "command check",
            check: check(Kind::Command, None, &["make", "lint"]),
            cargo: Some(CARGO_LINE),
            rustc: Some(RUSTC_LINE),
            expected: &[],
            asked: &[],
        },
        Row {
            name: "junit check",
            check: check(Kind::Test, Some("junit"), &["pytest"]),
            cargo: Some(CARGO_LINE),
            rustc: Some(RUSTC_LINE),
            expected: &[],
            asked: &[],
        },
    ];
    for row in rows {
        let asked = RefCell::new(Vec::new());
        let output = |tool: &str| {
            asked.borrow_mut().push(tool.to_string());
            match tool {
                "cargo" => row.cargo.map(str::to_string),
                "rustc" => row.rustc.map(str::to_string),
                _ => None,
            }
        };
        let versions = versions_from(&row.check, &output);
        let expected: BTreeMap<String, String> =
            row.expected.iter().map(|(tool, version)| (tool.to_string(), version.to_string())).collect();
        assert_eq!(versions, expected, "row: {}", row.name);
        assert_eq!(asked.into_inner(), row.asked, "row: {}", row.name);
    }
}
