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

const RSTEST_LIBTEST_RUN: &str = "     Running unittests src/lib.rs (target/debug/deps/adder-1a2b3c)\n\n\
running 14 tests\n\
test tests::adds::case_01 ... ok\n\
test tests::adds::case_02_negative ... ok\n\
test tests::adds::case_03 ... ok\n\
test tests::adds::case_04 ... ok\n\
test tests::adds::case_05 ... ok\n\
test tests::adds::case_06 ... ok\n\
test tests::adds::case_07 ... ok\n\
test tests::adds::case_08 ... ok\n\
test tests::adds::case_09 ... ok\n\
test tests::adds::case_10 ... FAILED\n\
test tests::matrix::x_1_1::y_1_3 ... ok\n\
test tests::matrix::x_1_1::y_2_4 ... ok\n\
test tests::matrix::x_2_2::y_1_3 ... ok\n\
test tests::matrix::x_2_2::y_2_4 ... ok\n\n\
failures:\n\n\
---- tests::adds::case_10 stdout ----\n\
thread 'tests::adds::case_10' panicked at src/lib.rs:21:9:\n\
assertion `left == right` failed\n  left: 19\n right: 20\n\
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n\n\n\
failures:\n    tests::adds::case_10\n\n\
test result: FAILED. 13 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n\
error: test failed, to rerun pass `--lib`\n";

#[test]
fn each_rstest_case_and_matrix_row_is_its_own_libtest_entry_only_the_failing_row_failed() {
    assert_eq!(
        read_tests(RSTEST_LIBTEST_RUN),
        vec![
            entry("tests::adds::case_01", TestOutcome::Passed),
            entry("tests::adds::case_02_negative", TestOutcome::Passed),
            entry("tests::adds::case_03", TestOutcome::Passed),
            entry("tests::adds::case_04", TestOutcome::Passed),
            entry("tests::adds::case_05", TestOutcome::Passed),
            entry("tests::adds::case_06", TestOutcome::Passed),
            entry("tests::adds::case_07", TestOutcome::Passed),
            entry("tests::adds::case_08", TestOutcome::Passed),
            entry("tests::adds::case_09", TestOutcome::Passed),
            failed("tests::adds::case_10", "src/lib.rs:21:9", "assertion `left == right` failed\n  left: 19\n right: 20"),
            entry("tests::matrix::x_1_1::y_1_3", TestOutcome::Passed),
            entry("tests::matrix::x_1_1::y_2_4", TestOutcome::Passed),
            entry("tests::matrix::x_2_2::y_1_3", TestOutcome::Passed),
            entry("tests::matrix::x_2_2::y_2_4", TestOutcome::Passed),
        ]
    );
}

#[test]
fn case_1_and_case_10_are_two_entries_and_only_case_10_carries_its_panic() {
    let output = "running 2 tests\ntest tests::adds::case_1 ... ok\ntest tests::adds::case_10 ... FAILED\n\n\
        failures:\n\n---- tests::adds::case_10 stdout ----\n\
        thread 'tests::adds::case_10' panicked at src/lib.rs:21:9:\ncase ten is wrong\n\n\
        test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
    assert_eq!(
        read_tests(output),
        vec![
            entry("tests::adds::case_1", TestOutcome::Passed),
            failed("tests::adds::case_10", "src/lib.rs:21:9", "case ten is wrong"),
        ]
    );
}

#[test]
fn two_failing_rows_of_one_table_each_carry_their_own_panic() {
    let output = "running 3 tests\ntest tests::adds::case_1 ... FAILED\ntest tests::adds::case_2_negative ... ok\n\
        test tests::adds::case_3 ... FAILED\n\nfailures:\n\n\
        ---- tests::adds::case_1 stdout ----\nthread 'tests::adds::case_1' panicked at src/lib.rs:21:9:\nrow one\n\n\
        ---- tests::adds::case_3 stdout ----\nthread 'tests::adds::case_3' panicked at src/lib.rs:21:9:\nrow three\n\n\
        failures:\n    tests::adds::case_1\n    tests::adds::case_3\n\n\
        test result: FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
    assert_eq!(
        read_tests(output),
        vec![
            failed("tests::adds::case_1", "src/lib.rs:21:9", "row one"),
            entry("tests::adds::case_2_negative", TestOutcome::Passed),
            failed("tests::adds::case_3", "src/lib.rs:21:9", "row three"),
        ]
    );
}

const TEST_CASE_LIBTEST_RUN: &str = "     Running unittests src/lib.rs (target/debug/deps/adder-1a2b3c)\n\n\
running 3 tests\n\
test tests::multiplies::_2_2_expects_4 ... ok\n\
test tests::multiplies::three_times_three_is_nine ... FAILED\n\
test tests::multiplies::two_times_three_is_six ... ok\n\n\
failures:\n\n\
---- tests::multiplies::three_times_three_is_nine stdout ----\n\
thread 'tests::multiplies::three_times_three_is_nine' panicked at src/lib.rs:9:1:\n\
assertion `left == right` failed\n  left: 9\n right: 6\n\
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n\n\n\
failures:\n    tests::multiplies::three_times_three_is_nine\n\n\
test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n\
error: test failed, to rerun pass `--lib`\n";

#[test]
fn each_test_case_row_is_its_own_libtest_entry_the_failing_row_with_its_panic() {
    assert_eq!(
        read_tests(TEST_CASE_LIBTEST_RUN),
        vec![
            entry("tests::multiplies::_2_2_expects_4", TestOutcome::Passed),
            failed(
                "tests::multiplies::three_times_three_is_nine",
                "src/lib.rs:9:1",
                "assertion `left == right` failed\n  left: 9\n right: 6"
            ),
            entry("tests::multiplies::two_times_three_is_six", TestOutcome::Passed),
        ]
    );
}

#[test]
fn passing_table_rows_from_libtest_are_all_passed() {
    let output = "     Running unittests src/lib.rs (target/debug/deps/adder-1a2b3c)\n\n\
        running 4 tests\ntest tests::adds::case_1 ... ok\ntest tests::adds::case_2_negative ... ok\n\
        test tests::multiplies::two_times_three_is_six ... ok\ntest tests::matrix::x_1_1::y_1_3 ... ok\n\n\
        test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
    assert_eq!(
        read_tests(output),
        vec![
            entry("tests::adds::case_1", TestOutcome::Passed),
            entry("tests::adds::case_2_negative", TestOutcome::Passed),
            entry("tests::multiplies::two_times_three_is_six", TestOutcome::Passed),
            entry("tests::matrix::x_1_1::y_1_3", TestOutcome::Passed),
        ]
    );
}

const TABLES_NEXTEST_RUN: &str = "    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s\n\
    Starting 6 tests across 1 binary\n\
        PASS [   0.004s] adder tests::adds::case_1\n\
        PASS [   0.004s] adder tests::adds::case_2_negative\n\
        FAIL [   0.005s] adder tests::adds::case_10\n\n\
--- STDOUT:              adder tests::adds::case_10 ---\n\n\
running 1 test\ntest tests::adds::case_10 ... FAILED\n\n\
--- STDERR:              adder tests::adds::case_10 ---\n\
thread 'tests::adds::case_10' panicked at src/lib.rs:21:9:\n\
assertion `left == right` failed\n  left: 19\n right: 20\n\
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n\n\
        PASS [   0.003s] adder tests::matrix::x_1_1::y_2_4\n\
        PASS [   0.003s] adder tests::multiplies::two_times_three_is_six\n\
        FAIL [   0.004s] adder tests::multiplies::three_times_three_is_nine\n\n\
--- STDOUT:              adder tests::multiplies::three_times_three_is_nine ---\n\n\
running 1 test\ntest tests::multiplies::three_times_three_is_nine ... FAILED\n\n\
--- STDERR:              adder tests::multiplies::three_times_three_is_nine ---\n\
thread 'tests::multiplies::three_times_three_is_nine' panicked at src/lib.rs:9:1:\n\
nine is not six\n\
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n\n\
------------\n\
     Summary [   0.012s] 6 tests run: 4 passed, 2 failed, 0 skipped\n\
        FAIL [   0.005s] adder tests::adds::case_10\n\
        FAIL [   0.004s] adder tests::multiplies::three_times_three_is_nine\n\
error: test run failed\n";

#[test]
fn each_table_row_is_its_own_nextest_entry_each_failing_row_with_its_own_panic() {
    assert_eq!(
        read_tests(TABLES_NEXTEST_RUN),
        vec![
            entry("tests::adds::case_1", TestOutcome::Passed),
            entry("tests::adds::case_2_negative", TestOutcome::Passed),
            failed("tests::adds::case_10", "src/lib.rs:21:9", "assertion `left == right` failed\n  left: 19\n right: 20"),
            entry("tests::matrix::x_1_1::y_2_4", TestOutcome::Passed),
            entry("tests::multiplies::two_times_three_is_six", TestOutcome::Passed),
            failed("tests::multiplies::three_times_three_is_nine", "src/lib.rs:9:1", "nine is not six"),
        ]
    );
}

#[test]
fn passing_table_rows_from_nextest_are_all_passed() {
    let output = "    Starting 3 tests across 1 binary\n\
        \x20       PASS [   0.004s] adder tests::adds::case_1\n\
        \x20       PASS [   0.004s] adder tests::matrix::x_2_2::y_1_3\n\
        \x20       PASS [   0.003s] adder tests::multiplies::_2_2_expects_4\n\
        ------------\n\
        \x20    Summary [   0.006s] 3 tests run: 3 passed, 0 skipped\n";
    assert_eq!(
        read_tests(output),
        vec![
            entry("tests::adds::case_1", TestOutcome::Passed),
            entry("tests::matrix::x_2_2::y_1_3", TestOutcome::Passed),
            entry("tests::multiplies::_2_2_expects_4", TestOutcome::Passed),
        ]
    );
}
