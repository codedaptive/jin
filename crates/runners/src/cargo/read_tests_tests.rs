use super::read_tests;
use crate::{TestEntry, TestOutcome};

fn entry(name: &str, outcome: TestOutcome) -> TestEntry {
    TestEntry::new(name, outcome)
}

fn failed(name: &str, place: &str, message: &str) -> TestEntry {
    TestEntry {
        name: name.to_string(),
        outcome: TestOutcome::Failed,
        place: Some(place.to_string()),
        message: Some(message.to_string()),
    }
}

const LIBTEST_RUN: &str = "   Compiling adder v0.1.0 (/tmp/adder)\n\
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.40s\n\
     Running unittests src/lib.rs (target/debug/deps/adder-1a2b3c)\n\n\
running 4 tests\n\
test tests::adds ... ok\n\
test tests::needs_db ... ignored, needs a database\n\
test tests::slow ... ignored\n\
test tests::subtracts ... FAILED\n\n\
failures:\n\n\
---- tests::subtracts stdout ----\n\
thread 'tests::subtracts' panicked at src/lib.rs:15:9:\n\
assertion `left == right` failed\n  left: 1\n right: 2\n\
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n\n\n\
failures:\n    tests::subtracts\n\n\
test result: FAILED. 1 passed; 1 failed; 2 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n\
error: test failed, to rerun pass `--lib`\n";

#[test]
fn reads_each_libtest_line_with_the_failures_place_and_message() {
    assert_eq!(
        read_tests(LIBTEST_RUN),
        vec![
            entry("tests::adds", TestOutcome::Passed),
            entry("tests::needs_db", TestOutcome::Skipped),
            entry("tests::slow", TestOutcome::Skipped),
            failed("tests::subtracts", "src/lib.rs:15:9", "assertion `left == right` failed\n  left: 1\n right: 2"),
        ]
    );
}

#[test]
fn bench_lines_and_the_summary_are_not_entries() {
    let output = "running 2 tests\ntest bench_sum ... bench:         120 ns/iter (+/- 4)\n\
        test parse::works ... ok\n\
        test result: ok. 1 passed; 0 failed; 0 ignored; 1 measured; 0 filtered out; finished in 0.31s\n";
    assert_eq!(read_tests(output), vec![entry("parse::works", TestOutcome::Passed)]);
}

#[test]
fn reads_libtest_lines_through_colour() {
    let output = "test tests::a ... \x1b[32mok\x1b[0m\ntest tests::b ... \x1b[31mFAILED\x1b[0m\n\
        test tests::c ... \x1b[33mignored\x1b[0m\n";
    assert_eq!(
        read_tests(output),
        vec![
            entry("tests::a", TestOutcome::Passed),
            entry("tests::b", TestOutcome::Failed),
            entry("tests::c", TestOutcome::Skipped),
        ]
    );
}

#[test]
fn a_failure_with_no_panic_in_the_output_has_no_place_or_message() {
    assert_eq!(read_tests("test tests::quiet ... FAILED\n"), vec![entry("tests::quiet", TestOutcome::Failed)]);
}

const NEXTEST_RUN: &str = "    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s\n\
    Starting 5 tests across 2 binaries (1 test skipped)\n\
       START [         ] adder tests::adds\n\
        PASS [   0.004s] adder tests::adds\n\
        FAIL [   0.005s] adder tests::subtracts\n\n\
--- STDOUT:              adder tests::subtracts ---\n\n\
running 1 test\ntest tests::subtracts ... FAILED\n\n\
--- STDERR:              adder tests::subtracts ---\n\
thread 'tests::subtracts' panicked at src/lib.rs:15:9:\nwrong difference\n\
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n\n\
     SIGSEGV [   0.010s] adder tests::crashes\n\
        SLOW [> 60.000s] adder::integration it_takes_time\n\
        PASS [  61.002s] adder::integration it_takes_time\n\
        SKIP [         ] adder::integration it_is_ignored\n\
------------\n\
     Summary [  61.020s] 4 tests run: 2 passed, 2 failed, 1 skipped\n\
        FAIL [   0.005s] adder tests::subtracts\n\
     SIGSEGV [   0.010s] adder tests::crashes\n\
error: test run failed\n";

#[test]
fn reads_nextest_lines_by_test_path_without_progress_lines() {
    assert_eq!(
        read_tests(NEXTEST_RUN),
        vec![
            entry("tests::adds", TestOutcome::Passed),
            failed("tests::subtracts", "src/lib.rs:15:9", "wrong difference"),
            entry("tests::crashes", TestOutcome::Failed),
            entry("it_takes_time", TestOutcome::Passed),
            entry("it_is_ignored", TestOutcome::Skipped),
        ]
    );
}

#[test]
fn every_nextest_failure_status_is_failed() {
    let output = "        FAIL [   0.001s] k a::fail\n     SIGABRT [   0.001s] k a::abrt\n\
     SIGKILL [   0.001s] k a::kill\n     TIMEOUT [  30.000s] k a::timeout\n\
   LEAK-FAIL [   0.001s] k a::leak_fail\n       ABORT [   0.001s] k a::abort\n";
    let names: Vec<(String, TestOutcome)> =
        read_tests(output).into_iter().map(|entry| (entry.name, entry.outcome)).collect();
    let failing = ["a::fail", "a::abrt", "a::kill", "a::timeout", "a::leak_fail", "a::abort"];
    let expected: Vec<(String, TestOutcome)> =
        failing.iter().map(|name| (name.to_string(), TestOutcome::Failed)).collect();
    assert_eq!(names, expected);
}

#[test]
fn a_nextest_retry_that_passes_replaces_the_failure_in_place() {
    let output = "    TRY 1 FAIL [   0.003s] k tests::flaky\n\
       RETRY 2/3 [         ] k tests::flaky\n\
        PASS [   0.001s] k tests::steady\n\
    TRY 2 PASS [   0.002s] k tests::flaky\n\
       FLAKY 2/3 [   0.002s] k tests::flaky\n";
    assert_eq!(
        read_tests(output),
        vec![entry("tests::flaky", TestOutcome::Passed), entry("tests::steady", TestOutcome::Passed)]
    );
}

#[test]
fn a_later_failing_try_leaves_the_test_failed() {
    let output = "    TRY 1 PASS [   0.003s] k tests::odd\n    TRY 2 FAIL [   0.003s] k tests::odd\n";
    assert_eq!(read_tests(output), vec![entry("tests::odd", TestOutcome::Failed)]);
}

#[test]
fn reads_nextest_lines_through_colour_and_a_counter() {
    let output = "        \x1b[32;1mPASS\x1b[0m [   0.004s] ( 1/2) \x1b[35madder\x1b[0m \x1b[36mtests::\x1b[1madds\x1b[0m\n";
    assert_eq!(read_tests(output), vec![entry("tests::adds", TestOutcome::Passed)]);
}

#[test]
fn a_status_word_without_its_time_is_not_an_entry() {
    assert_eq!(read_tests("PASS the salt\nFAIL safe mode engaged\n"), vec![]);
}

#[test]
fn nothing_from_output_with_no_test_lines() {
    assert_eq!(read_tests(""), vec![]);
    assert_eq!(read_tests("running 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored\n"), vec![]);
}

#[test]
fn one_name_in_two_libtest_binaries_is_two_entries_each_with_its_own_failure() {
    let output = "     Running unittests src/lib.rs (target/debug/deps/adder-1a2b3c)\n\n\
        running 1 test\ntest tests::parse ... FAILED\n\nfailures:\n\n---- tests::parse stdout ----\n\
        thread 'tests::parse' panicked at src/lib.rs:7:5:\nlib parse broke\n\n\
        test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n\
        \x20    Running tests/api.rs (target/debug/deps/api-4d5e6f)\n\n\
        running 2 tests\ntest tests::parse ... ok\ntest tests::serve ... FAILED\n\nfailures:\n\n\
        ---- tests::serve stdout ----\nthread 'tests::serve' panicked at tests/api.rs:30:5:\nno port\n\n\
        test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n\
        error: 2 targets failed:\n    `--lib`\n    `--test api`\n";
    assert_eq!(
        read_tests(output),
        vec![
            failed("tests::parse", "src/lib.rs:7:5", "lib parse broke"),
            entry("tests::parse", TestOutcome::Passed),
            failed("tests::serve", "tests/api.rs:30:5", "no port"),
        ]
    );
}

#[test]
fn a_panic_in_another_binary_is_not_given_to_a_failure_without_one() {
    let output = "     Running unittests src/lib.rs (target/debug/deps/adder-1a2b3c)\n\
        test tests::parse ... FAILED\n\
        \x20    Running tests/api.rs (target/debug/deps/api-4d5e6f)\n\
        test tests::parse ... FAILED\n\n---- tests::parse stdout ----\n\
        thread 'tests::parse' panicked at tests/api.rs:12:9:\napi parse broke\n";
    assert_eq!(
        read_tests(output),
        vec![
            entry("tests::parse", TestOutcome::Failed),
            failed("tests::parse", "tests/api.rs:12:9", "api parse broke"),
        ]
    );
}

#[test]
fn one_name_in_two_nextest_binaries_is_two_entries_each_with_its_own_failure() {
    let output = "    Starting 2 tests across 2 binaries\n\
        \x20       FAIL [   0.005s] adder tests::parse\n\n\
        --- STDERR:              adder tests::parse ---\n\
        thread 'tests::parse' panicked at src/lib.rs:7:5:\nlib parse broke\n\n\
        \x20       PASS [   0.004s] adder::api tests::parse\n\
        ------------\n\
        \x20    Summary [   0.010s] 2 tests run: 1 passed, 1 failed, 0 skipped\n\
        \x20       FAIL [   0.005s] adder tests::parse\n\
        error: test run failed\n";
    assert_eq!(
        read_tests(output),
        vec![failed("tests::parse", "src/lib.rs:7:5", "lib parse broke"), entry("tests::parse", TestOutcome::Passed)]
    );
}

#[test]
fn a_nextest_retry_replaces_only_within_its_binary() {
    let output = "    TRY 1 FAIL [   0.003s] adder tests::flaky\n\
        \x20       FAIL [   0.003s] adder::api tests::flaky\n\
        \x20   TRY 2 PASS [   0.002s] adder tests::flaky\n";
    assert_eq!(
        read_tests(output),
        vec![entry("tests::flaky", TestOutcome::Passed), entry("tests::flaky", TestOutcome::Failed)]
    );
}

#[test]
fn one_name_in_two_crates_lib_tests_is_two_entries_the_failure_in_the_first_crate() {
    let output = "     Running unittests src/lib.rs (target/debug/deps/core-1a2b3c4d5e6f7a8b)\n\n\
        running 1 test\ntest tests::parse ... FAILED\n\nfailures:\n\n---- tests::parse stdout ----\n\
        thread 'tests::parse' panicked at core/src/lib.rs:7:5:\ncore parse broke\n\n\
        test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n\
        \x20    Running unittests src/lib.rs (target/debug/deps/cli-9f8e7d6c5b4a3921)\n\n\
        running 1 test\ntest tests::parse ... ok\n\n\
        test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
    assert_eq!(
        read_tests(output),
        vec![
            failed("tests::parse", "core/src/lib.rs:7:5", "core parse broke"),
            entry("tests::parse", TestOutcome::Passed),
        ]
    );
}

#[test]
fn two_crates_tests_api_rs_are_two_binaries_told_apart_by_their_hash() {
    let output = "     Running tests/api.rs (target/debug/deps/api-0a1b2c3d4e5f6a7b)\n\n\
        running 1 test\ntest tests::serve ... FAILED\n\nfailures:\n\n---- tests::serve stdout ----\n\
        thread 'tests::serve' panicked at server/tests/api.rs:30:5:\nno port\n\n\
        test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n\
        \x20    Running tests/api.rs (target/debug/deps/api-9f8e7d6c5b4a3921)\n\n\
        running 1 test\ntest tests::serve ... ok\n\n\
        test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
    assert_eq!(
        read_tests(output),
        vec![failed("tests::serve", "server/tests/api.rs:30:5", "no port"), entry("tests::serve", TestOutcome::Passed)]
    );
}
