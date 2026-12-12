use std::ffi::OsStr;

use receipts::{Outcome, Verdict};

use super::{cargo_verdict as cargo_verdict_in, read_tests};
use crate::text::RunLog;

/// `cargo_verdict` of `output` as a log, with the entries `read_tests` reads from it, as `cargo_read` gives them.
fn cargo_verdict(output: &str, exit_code: Option<i32>, broken_when: &[String]) -> Outcome {
    let log = RunLog::text(output);
    cargo_verdict_in(&log, &read_tests(&log), exit_code, broken_when, Some(OsStr::new("/jin/cargo")))
}

const PASSED: &str = "     Running unittests src/lib.rs (target/debug/deps/adder-1a2b3c)\n\n\
running 2 tests\ntest tests::a ... ok\ntest tests::b ... ok\n\n\
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";

const ONLY_IGNORED: &str = "running 2 tests\ntest tests::a ... ignored\ntest tests::b ... ignored\n\n\
test result: ok. 0 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";

const TEST_FAILED: &str = "running 1 test\ntest tests::a ... FAILED\n\n\
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n\
error: test failed, to rerun pass `--lib`\n";

const BUILD_FAILED: &str = "error[E0308]: mismatched types\n --> src/lib.rs:2:5\n\
error: could not compile `adder` (lib test) due to 1 previous error\n";

fn outcome(verdict: Verdict, reason: &str, exit_code: Option<i32>) -> Outcome {
    Outcome { verdict, reason: reason.to_string(), exit_code }
}

#[test]
fn settlement_reconciles_all_43_accept_tests_without_a_gap() {
    assert_eq!(
        cargo_verdict(include_str!("testdata/accept-unread.out"), Some(0), &[]),
        outcome(Verdict::Proven, "", Some(0))
    );
}

#[test]
fn settlement_leaves_a_gap_broken_only_where_a_summary_counts_a_failure() {
    let zero = "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
    let lost_pass = "test x ... ok\ntest y ... child textok\n\
        test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
    let lost_failure = "test x ... ok\ntest y ... child textFAILED\n\
        test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
    let stray_failed = format!("test x ... ok\ntest y ... FAILED\n{zero}");
    let glued_ok = format!("test a ... ok[CodeGraph builder]\n{zero}");
    let glued_failed = "test a ... FAILED<output>\n\
        test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
    let rows = [
        (
            "a copy's FAILED count does not fail the binary",
            "running 2 tests\ntest a ... ok\nrunning 1 test\ntest result: FAILED. 0 passed; 1 failed;\n\
             test b ... ok\ntest result: ok. 2 passed; 0 failed;",
            Some(0),
            outcome(Verdict::Proven, "", Some(0)),
        ),
        (
            "a copy's failure does not turn a parent gap into a broken run",
            "running 2 tests\ntest a ... ok\nrunning 1 test\ntest result: FAILED. 0 passed; 1 failed;\n\
             test result: ok. 2 passed; 0 failed;",
            Some(0),
            outcome(
                Verdict::Proven,
                "results that could not be read: the summary counts 2 passed and 0 failed, \
                 the test lines 1 passed and 0 failed",
                Some(0),
            ),
        ),
        (
            "a reconciled pass with a non-zero exit",
            lost_pass,
            Some(101),
            outcome(Verdict::Failed, "", Some(101)),
        ),
        (
            "a gap where a summary counts a failure",
            lost_failure,
            Some(101),
            outcome(
                Verdict::Broken,
                "results that could not be read: the summary counts 1 passed and 1 failed, \
the test lines 1 passed and 0 failed (y outcome not read)",
                Some(101),
            ),
        ),
        (
            "a stray FAILED under a summary counting 0 failed",
            stray_failed.as_str(),
            Some(0),
            outcome(
                Verdict::Proven,
                "results that could not be read: the summary counts 1 passed and 0 failed, \
the test lines 1 passed and 1 failed (y read as failed)",
                Some(0),
            ),
        ),
        ("output glued after ok", glued_ok.as_str(), Some(0), outcome(Verdict::Proven, "", Some(0))),
        ("output glued after FAILED", glued_failed, Some(101), outcome(Verdict::Failed, "", Some(101))),
    ];
    for (label, output, exit_code, expected) in rows {
        assert_eq!(cargo_verdict(output, exit_code, &[]), expected, "{label}");
    }
}

#[test]
fn a_run_that_ran_tests_and_passed_is_proven() {
    assert_eq!(cargo_verdict(PASSED, Some(0), &[]), outcome(Verdict::Proven, "", Some(0)));
}

#[test]
fn a_run_that_waited_for_the_cargo_lock_and_passed_is_proven() {
    for label in ["package cache", "build directory"] {
        let output = format!("    Blocking waiting for file lock on {label}\n{PASSED}");
        assert_eq!(cargo_verdict(&output, Some(0), &[]), outcome(Verdict::Proven, "", Some(0)), "{label}");
    }
}

#[test]
fn a_run_of_only_ignored_tests_is_no_tests() {
    assert_eq!(cargo_verdict(ONLY_IGNORED, Some(0), &[]), outcome(Verdict::NoTests, "", Some(0)));
}

#[test]
fn a_run_that_found_no_test_at_all_is_no_tests() {
    let output = "running 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n";
    assert_eq!(cargo_verdict(output, Some(0), &[]), outcome(Verdict::NoTests, "", Some(0)));
}

#[test]
fn a_compiler_wrapper_that_refused_is_broken_and_a_failing_test_stays_failed() {
    for (label, output, verdict, reason) in [
        (
            "failing test mentions sccache",
            "running 1 test\ntest tests::a ... FAILED\n\nfailures:\n\n---- tests::a stdout ----\n\
thread 'tests::a' panicked at src/lib.rs:3:5:\nsccache: Compiler not supported\n\
\nfailures:\n    tests::a\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out\n",
            Verdict::Failed,
            "",
        ),
        (
            "wrapper refused the compiler",
            "error: failed to run `rustc` to learn about target-specific information\n\n\
Caused by:\n  process didn't exit successfully: `sccache /tmp/probe/bin/notacompiler - --crate-name ___ \
--print=file-names --crate-type bin --crate-type rlib --crate-type dylib --crate-type cdylib --crate-type staticlib \
--crate-type proc-macro --print=sysroot --print=split-debuginfo --print=crate-name --print=cfg -Wwarnings` \
(exit status: 2)\n  --- stderr\n  sccache: error: failed to execute compile\n  sccache: caused by: \
Compiler not supported: \"error: Unrecognized option: 'E'\\n\\n\"\n",
            Verdict::Broken,
            "sccache: caused by: Compiler not supported: \"error: Unrecognized option: 'E'\\n\\n\"",
        ),
        (
            "wrapper refused incremental",
            "error: process didn't exit successfully: `sccache /tmp/probe/bin/notacompiler -vV` (exit status: 1)\n\
--- stdout\nsccache: incremental compilation is prohibited: Unset CARGO_INCREMENTAL to continue, or set \
SCCACHE_ALLOW_INCREMENTAL=1 to keep caching the non-incremental parts of the build, or \
SCCACHE_ALLOW_INCREMENTAL=cache to cache incremental crates too.\n\n",
            Verdict::Broken,
            "sccache: incremental compilation is prohibited: Unset CARGO_INCREMENTAL to continue, or set \
SCCACHE_ALLOW_INCREMENTAL=1 to keep caching the non-incremental parts of the build, or \
SCCACHE_ALLOW_INCREMENTAL=cache to cache incremental crates too.",
        ),
    ] {
        assert_eq!(cargo_verdict(output, Some(101), &[]), outcome(verdict, reason, Some(101)), "{label}");
    }
}

#[test]
fn a_failing_test_is_failed() {
    assert_eq!(cargo_verdict(TEST_FAILED, Some(101), &[]), outcome(Verdict::Failed, "", Some(101)));
}

#[test]
fn a_failed_entry_is_failed_even_on_exit_zero() {
    assert_eq!(cargo_verdict(TEST_FAILED, Some(0), &[]), outcome(Verdict::Failed, "", Some(0)));
}

#[test]
fn a_non_zero_exit_is_failed_even_when_every_test_passed() {
    assert_eq!(cargo_verdict(PASSED, Some(1), &[]), outcome(Verdict::Failed, "", Some(1)));
}

#[test]
fn a_non_zero_exit_with_no_test_and_no_nextest_guard_line_is_failed() {
    assert_eq!(cargo_verdict(ONLY_IGNORED, Some(4), &[]), outcome(Verdict::Failed, "", Some(4)));
}

const NEXTEST_SKIPPED_ONLY: &str = "    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s\n\
    Starting 0 tests across 2 binaries (3 tests skipped)\n\
------------\n\
     Summary [   0.001s] 0 tests run: 0 passed, 3 skipped\n\
\x1b[31;1merror\x1b[0m: no tests to run\n\
(hint: use `--no-tests` to customize)\n";

#[test]
fn a_nextest_run_of_only_skipped_tests_stopped_by_its_guard_is_no_tests() {
    assert_eq!(cargo_verdict(NEXTEST_SKIPPED_ONLY, Some(4), &[]), outcome(Verdict::NoTests, "", Some(4)));
}

#[test]
fn the_nextest_guard_line_does_not_hide_a_failed_test() {
    let output = format!("        FAIL [   0.005s] adder tests::subtracts\n{NEXTEST_SKIPPED_ONLY}");
    assert_eq!(cargo_verdict(&output, Some(4), &[]), outcome(Verdict::Failed, "", Some(4)));
}

#[test]
fn the_nextest_guard_line_does_not_hide_a_run_that_ran_tests() {
    let output = format!("        PASS [   0.004s] adder tests::adds\n{NEXTEST_SKIPPED_ONLY}");
    assert_eq!(cargo_verdict(&output, Some(4), &[]), outcome(Verdict::Failed, "", Some(4)));
}

#[test]
fn a_build_that_failed_with_a_non_zero_exit_is_failed_with_its_first_errors() {
    let reason = "the build failed: error[E0308]: mismatched types --> src/lib.rs:2:5";
    let with_failed_test = format!("{TEST_FAILED}{BUILD_FAILED}");
    for (label, output) in [
        ("build failed", BUILD_FAILED),
        ("a failed test and a build failed", with_failed_test.as_str()),
    ] {
        assert_eq!(cargo_verdict(output, Some(101), &[]), outcome(Verdict::Failed, reason, Some(101)), "{label}");
    }
}

#[test]
fn a_run_offline_on_a_cold_cache_is_broken_naming_the_cargo_home() {
    let output = "error: failed to get `itoa` as a dependency of package `probe v0.1.0 (/tmp/probe)`\n\n\
Caused by:\n  attempting to make an HTTP request, but --offline was specified\n";
    assert_eq!(
        cargo_verdict(output, Some(101), &[]),
        outcome(
            Verdict::Broken,
            "error: failed to get `itoa` as a dependency of package `probe v0.1.0 (/tmp/probe)`; \
fill the cargo cache: CARGO_HOME=/jin/cargo cargo fetch",
            Some(101)
        )
    );
}

#[test]
fn an_error_header_printed_by_a_passing_run_on_exit_zero_is_proven() {
    let output = "     Running unittests src/lib.rs (target/debug/deps/adder-1a2b3c)\n\n\
running 2 tests\n\
error[E0308]: mismatched types\n --> src/lib.rs:2:5\n\
test tests::a ... ok\ntest tests::b ... ok\n\n\
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
    assert_eq!(cargo_verdict(output, Some(0), &[]), outcome(Verdict::Proven, "", Some(0)));
}

#[test]
fn a_run_killed_by_a_signal_is_broken() {
    assert_eq!(cargo_verdict(PASSED, None, &[]), outcome(Verdict::Broken, "the run was killed by a signal", None));
}

#[test]
fn a_full_disk_line_is_broken_whatever_the_exit() {
    let output = format!("{PASSED}error: failed to write target: No space left on device (os error 28)\n");
    let reason = "error: failed to write target: No space left on device (os error 28)";
    assert_eq!(cargo_verdict(&output, Some(0), &[]), outcome(Verdict::Broken, reason, Some(0)));
    assert_eq!(cargo_verdict(&output, Some(101), &[]), outcome(Verdict::Broken, reason, Some(101)));
    assert_eq!(cargo_verdict(&output, None, &[]), outcome(Verdict::Broken, reason, None));
}

#[test]
fn the_checks_own_broken_when_phrase_is_broken() {
    let output = format!("{PASSED}fixture: database refused the connection\n");
    let broken_when = vec!["refused the connection".to_string()];
    assert_eq!(
        cargo_verdict(&output, Some(0), &broken_when),
        outcome(Verdict::Broken, "fixture: database refused the connection", Some(0))
    );
}

#[test]
fn a_full_disk_line_outranks_a_build_failure() {
    let reason = "error: failed to write /tmp/target/debug/deps/libadder.rlib: No space left on device (os error 28)";
    let output = format!("{reason}\n{BUILD_FAILED}");
    assert_eq!(
        cargo_verdict(&output, Some(101), &[]),
        outcome(Verdict::Broken, reason, Some(101))
    );
}
