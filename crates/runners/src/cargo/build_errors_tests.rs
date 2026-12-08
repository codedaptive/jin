use super::build_errors;
use crate::text::RunLog;

fn strings(items: &[&str]) -> Option<Vec<String>> {
    Some(items.iter().map(|item| item.to_string()).collect())
}

const TYPE_ERROR: &str = "   Compiling adder v0.1.0 (/tmp/adder)\n\
error[E0308]: mismatched types\n\
 --> src/lib.rs:2:5\n\
  |\n\
1 | pub fn add(left: u64, right: u64) -> u64 {\n\
  |                                      --- expected `u64` because of return type\n\
2 |     \"oops\"\n\
  |     ^^^^^^ expected `u64`, found `&str`\n\n\
For more information about this error, try `rustc --explain E0308`.\n\
error: could not compile `adder` (lib test) due to 1 previous error\n\
warning: build failed, waiting for other jobs to finish...\n";

#[test]
fn a_rustc_error_with_its_place() {
    assert_eq!(
        build_errors(&RunLog::text(TYPE_ERROR)),
        strings(&["error[E0308]: mismatched types --> src/lib.rs:2:5"])
    );
}

#[test]
fn an_error_without_a_code_counts_when_its_pointer_follows() {
    let output = "error: cannot find macro `prinln` in this scope\n --> src/main.rs:2:5\n  |\n\
        error: could not compile `adder` (bin \"adder\" test) due to 1 previous error\n";
    assert_eq!(
        build_errors(&RunLog::text(output)),
        strings(&["error: cannot find macro `prinln` in this scope --> src/main.rs:2:5"])
    );
}

#[test]
fn a_pointer_more_than_three_lines_down_is_not_joined() {
    let output = "error[E0425]: cannot find value `x` in this scope\n  |\n  |\n  |\n --> src/lib.rs:9:1\n";
    assert_eq!(build_errors(&RunLog::text(output)), strings(&["error[E0425]: cannot find value `x` in this scope"]));
}

#[test]
fn keeps_only_the_first_five_errors_in_order() {
    let output: String = (1..=7)
        .map(|n| format!("error[E0425]: cannot find value `v{n}` in this scope\n --> src/lib.rs:{n}:1\n"))
        .collect::<String>()
        + "error: could not compile `adder` (lib) due to 7 previous errors\n";
    assert_eq!(
        build_errors(&RunLog::text(&output)),
        strings(&[
            "error[E0425]: cannot find value `v1` in this scope --> src/lib.rs:1:1",
            "error[E0425]: cannot find value `v2` in this scope --> src/lib.rs:2:1",
            "error[E0425]: cannot find value `v3` in this scope --> src/lib.rs:3:1",
            "error[E0425]: cannot find value `v4` in this scope --> src/lib.rs:4:1",
            "error[E0425]: cannot find value `v5` in this scope --> src/lib.rs:5:1",
        ])
    );
}

#[test]
fn the_closing_line_is_given_when_it_is_the_only_error() {
    let output = "   Compiling adder v0.1.0 (/tmp/adder)\n\
        error: could not compile `adder` (lib) due to 1 previous error\n";
    assert_eq!(
        build_errors(&RunLog::text(output)),
        strings(&["error: could not compile `adder` (lib) due to 1 previous error"])
    );
}

#[test]
fn an_error_without_a_pointer_is_listed_in_a_build_that_failed() {
    let output = "error: linking with `cc` failed: exit status: 1\n  |\n  = note: ld: library not found\n\n\
        error: could not compile `adder` (bin \"adder\") due to 1 previous error\n";
    assert_eq!(build_errors(&RunLog::text(output)), strings(&["error: linking with `cc` failed: exit status: 1"]));
}

#[test]
fn reads_errors_through_colour() {
    let output = "\x1b[0m\x1b[1m\x1b[38;5;9merror[E0308]\x1b[0m\x1b[0m\x1b[1m: mismatched types\x1b[0m\n\
        \x1b[0m \x1b[0m\x1b[0m\x1b[1m\x1b[38;5;12m--> \x1b[0m\x1b[0msrc/lib.rs:2:5\x1b[0m\n";
    assert_eq!(build_errors(&RunLog::text(output)), strings(&["error[E0308]: mismatched types --> src/lib.rs:2:5"]));
}

#[test]
fn a_failed_libtest_run_is_not_a_build_failure() {
    let output = "running 1 test\ntest tests::a ... FAILED\n\n\
        test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n\
        error: test failed, to rerun pass `--lib`\n";
    assert_eq!(build_errors(&RunLog::text(output)), None);
}

#[test]
fn a_failed_nextest_run_is_not_a_build_failure() {
    let output = "     Summary [   0.010s] 2 tests run: 1 passed, 1 failed, 0 skipped\n\
        \x20       FAIL [   0.005s] adder tests::subtracts\nerror: test run failed\n";
    assert_eq!(build_errors(&RunLog::text(output)), None);
}

#[test]
fn several_failed_targets_are_not_a_build_failure() {
    let output = "error: 2 targets failed:\n    `--lib`\n    `--test api`\n";
    assert_eq!(build_errors(&RunLog::text(output)), None);
}

#[test]
fn an_error_line_a_test_printed_is_not_a_build_failure() {
    let output = "running 1 test\nerror: connection refused by fixture\ntest tests::a ... ok\n";
    assert_eq!(build_errors(&RunLog::text(output)), None);
}

#[test]
fn a_build_with_only_warnings_built() {
    let output = "warning: unused variable: `x`\n --> src/lib.rs:3:9\n\
        \x20   Finished `test` profile [unoptimized + debuginfo] target(s) in 0.40s\n";
    assert_eq!(build_errors(&RunLog::text(output)), None);
}
