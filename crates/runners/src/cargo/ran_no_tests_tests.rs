use super::{ran_no_tests as ran_no_tests_in, read_tests};
use crate::text::RunLog;

/// `ran_no_tests` of `output` as a log, with the entries `read_tests` reads from it, as `cargo_verdict` is given them.
fn ran_no_tests(output: &str) -> bool {
    let log = RunLog::text(output);
    ran_no_tests_in(&log, &read_tests(&log))
}

#[test]
fn a_libtest_summary_with_passed_tests_ran() {
    let output = "running 3 tests\n\
        test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s\n";
    assert!(!ran_no_tests(output));
}

#[test]
fn a_libtest_summary_with_only_failed_tests_ran() {
    let output = "test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s\n";
    assert!(!ran_no_tests(output));
}

#[test]
fn a_run_of_only_ignored_tests_ran_nothing() {
    let output = "     Running unittests src/lib.rs (target/debug/deps/adder-1a2b3c)\n\n\
        running 3 tests\n\
        test tests::a ... ignored\ntest tests::b ... ignored, slow\ntest tests::c ... ignored\n\n\
        test result: ok. 0 passed; 0 failed; 3 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
    assert!(ran_no_tests(output));
}

#[test]
fn a_count_of_files_or_binaries_is_not_a_count_of_tests() {
    let output = "     Running unittests src/lib.rs (target/debug/deps/adder-1a2b3c)\n\n\
        running 0 tests\n\n\
        test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n\
        \x20    Running tests/api.rs (target/debug/deps/api-4d5e6f)\n\n\
        running 0 tests\n\n\
        test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 4 filtered out; finished in 0.00s\n\n\
        \x20  Doc-tests adder\n";
    assert!(ran_no_tests(output));
}

#[test]
fn nextests_starting_line_is_not_proof_that_a_test_ran() {
    let output = "    Starting 3 tests across 2 binaries (3 tests skipped)\n\
        \x20       SKIP [         ] adder tests::a\n\
        \x20       SKIP [         ] adder tests::b\n\
        \x20       SKIP [         ] adder tests::c\n\
        ------------\n\
        \x20    Summary [   0.001s] 0 tests run: 0 passed, 3 skipped\n";
    assert!(ran_no_tests(output));
}

#[test]
fn one_empty_part_does_not_outweigh_another_part_that_ran() {
    let output = "     Running unittests src/lib.rs (target/debug/deps/adder-1a2b3c)\n\n\
        running 2 tests\ntest tests::a ... ok\ntest tests::b ... ok\n\n\
        test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n\
        \x20    Running unittests src/main.rs (target/debug/deps/adder-7a8b9c)\n\n\
        running 0 tests\n\n\
        test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
    assert!(!ran_no_tests(output));
}

#[test]
fn the_empty_part_coming_last_or_first_does_not_matter() {
    let ran = "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
    let empty = "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
    assert!(!ran_no_tests(&format!("{empty}{ran}")));
    assert!(!ran_no_tests(&format!("{ran}{empty}")));
}

#[test]
fn a_nextest_summary_that_ran_tests() {
    assert!(!ran_no_tests("     Summary [   0.010s] 3 tests run: 3 passed, 0 skipped\n"));
    assert!(!ran_no_tests("     Summary [   0.010s] 1 test run: 0 passed, 1 failed, 2 skipped\n"));
}

#[test]
fn a_per_test_line_that_passed_or_failed_is_proof_on_its_own() {
    assert!(!ran_no_tests("test tests::a ... ok\n"));
    assert!(!ran_no_tests("        FAIL [   0.005s] adder tests::subtracts\n"));
}

#[test]
fn a_summary_read_through_colour() {
    let output = "test result: \x1b[32mok\x1b[0m. \x1b[1m4\x1b[0m passed; 0 failed; 0 ignored; 0 measured\n";
    assert!(!ran_no_tests(output));
    assert!(!ran_no_tests("     \x1b[32;1mSummary\x1b[0m [   0.010s] \x1b[1m2\x1b[0m tests run: 2 passed\n"));
}

#[test]
fn a_count_outside_a_summary_line_is_not_proof() {
    assert!(ran_no_tests("note: 5 passed the lint, 2 failed it\nrunning 0 tests\n"));
}

#[test]
fn output_with_no_test_at_all_ran_nothing() {
    assert!(ran_no_tests(""));
    assert!(ran_no_tests("    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.02s\n"));
}
