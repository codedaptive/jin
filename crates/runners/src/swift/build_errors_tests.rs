use super::build_errors;
use super::fixtures::{BUILD_FAILED, MIXED, PASS};
use crate::text::RunLog;

const XC_ARITH: &str = "/private/tmp/tensile-swift-capture.JF7S/ok/Tests/ArithTests/XCArithTests.swift";
const USE_OF_ADD: &str =
    "error: use of 'add' refers to instance method rather than global function 'add' in module 'Arith'";

#[test]
fn gives_the_first_distinct_compiler_errors_else_swiftpms_closing_lines() {
    let six_errors = "/s/A.swift:1:1: error: one\n/s/A.swift:1:1: error: one\n/s/A.swift:2:1: error: two\n\
/s/A.swift:3:1: error: three\n/s/A.swift:4:1: error: four\n/s/A.swift:5:1: error: five\n/s/A.swift:6:1: error: six\n\
error: Build failed\n";
    let rows: &[(&str, &str, Option<Vec<String>>)] = &[
        (
            "compiler errors, not the snippet or closing lines",
            BUILD_FAILED,
            Some(vec![format!("{XC_ARITH}:4:43: {USE_OF_ADD}"), format!("{XC_ARITH}:5:42: {USE_OF_ADD}")]),
        ),
        ("xctest assertion lines", MIXED, None),
        ("a passing run", PASS, None),
        (
            "closing lines alone",
            "error: emit-module command failed with exit code 1 (use -v to see invocation)\nerror: fatalError\n",
            Some(vec![
                "error: emit-module command failed with exit code 1 (use -v to see invocation)".to_string(),
                "error: fatalError".to_string(),
            ]),
        ),
        (
            "the first five, a repeat kept once",
            six_errors,
            Some(
                [
                    "/s/A.swift:1:1: error: one",
                    "/s/A.swift:2:1: error: two",
                    "/s/A.swift:3:1: error: three",
                    "/s/A.swift:4:1: error: four",
                    "/s/A.swift:5:1: error: five",
                ]
                .map(String::from)
                .to_vec(),
            ),
        ),
    ];
    for (label, output, expected) in rows {
        assert_eq!(build_errors(&RunLog::text(output)), *expected, "{label}");
    }
}
