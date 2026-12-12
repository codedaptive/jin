use super::read_tests;
use crate::text::RunLog;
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
        flaky: false,
    }
}

fn flaky(name: &str, place: Option<&str>, message: Option<&str>) -> TestEntry {
    TestEntry {
        name: name.to_string(),
        outcome: TestOutcome::Passed,
        place: place.map(str::to_string),
        message: message.map(str::to_string),
        flaky: true,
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
fn reads_a_result_printed_after_a_childs_output_on_its_own_line() {
    let names = [
        "cases::item01::item_01_a_run_leaves_a_receipt_and_its_log",
        "cases::item02::item_02_a_second_run_is_answered_from_the_receipt",
        "cases::item03::item_03_what_makes_a_check_run_again",
        "cases::item04::item_04_a_fresh_clone_gives_the_same_answers",
        "cases::item05::item_05_the_store_is_built_again_from_the_directory",
        "cases::item06::item_06_a_rebase_keeps_the_proof",
        "cases::item07::item_07_a_failing_check_lists_each_failure",
        "cases::item08::item_08_no_tests_broken_and_not_available",
        "cases::item09::item_09_an_idle_run_is_stopped_as_hung",
        "cases::item10::item_10_a_killed_run_leaves_nothing_and_two_callers_share_one_run",
        "cases::item11::item_11_failed_runs_only_the_failing_tests",
        "cases::item12::item_12_a_test_gone_since_the_last_run_is_named_in_a_clone",
        "cases::item13::item_13_reproduce_reports_a_number_past_the_tolerance",
        "cases::item14::item_14_the_saving_equals_a_hand_count",
        "cases::item15::item_15_install_and_uninstall_place_and_remove_exactly_their_files",
        "cases::item16::item_16_status_names_the_change_and_checks_finds_bad_files",
        "cases::item17::item_17_each_runner_passes_and_fails",
        "cases::item18::item_18_edits_during_a_run_mode_bits_submodules_and_sealed_runs",
        "cases::item19::item_19_merged_receipts_that_disagree_are_disputed_until_a_fresh_run",
        "cases::item20::item_20_a_stale_results_file_is_broken",
        "cases::item21::item_21_platforms_here_and_the_toolchain_pin",
        "cases::item22::item_22_a_shared_receipt_is_scrubbed",
        "cases::item23::item_23_a_signed_check_counts_only_a_trusted_signature",
        "cases::item24::item_24_a_fresh_check_is_unproven_without_max_age",
        "support::cmd_env_tests::a_child_sees_the_worlds_homes_offline_cargo_and_no_caller_variable",
        "support::git_tests::a_failing_git_panics - should panic",
        "support::git_tests::git_runs_in_the_folder_and_returns_stdout",
        "support::install_cargo_shim_tests::the_shim_logs_test_calls_only_and_runs_the_real_cargo",
        "support::new_repo_tests::a_given_manifest_is_kept",
        "support::new_repo_tests::the_repo_has_one_commit_a_lockfile_and_an_empty_receipts_folder",
        "support::run_case_tests::a_body_that_checks_nothing_fails",
        "support::run_case_tests::a_failing_check_gives_a_fail_line",
        "support::run_case_tests::a_panicking_body_is_a_harness_failure",
        "support::run_case_tests::a_passing_body_gives_a_pass_line",
        "support::spawn_tn_tests::spawning_tn_gives_a_child_that_exits",
        "support::tn_tests::tn_in_a_bare_folder_returns_with_a_code",
        "support::wait_for_mark_tests::false_after_the_limit_when_too_few",
        "support::wait_for_mark_tests::true_when_the_lines_are_there",
        "support::wait_ran_tests::a_child_past_the_limit_is_killed_with_no_code",
        "support::wait_ran_tests::a_finished_child_gives_its_code_and_output",
        "support::world_tests::a_setup_that_fails_after_the_root_is_made_removes_the_root",
        "support::world_tests::new_makes_the_folders_and_the_shim_and_drop_removes_them",
        "support::world_tests::two_worlds_get_two_folders",
    ];
    assert_eq!(
        read_tests(&RunLog::text(include_str!("testdata/accept-interleaved.out"))),
        names.iter().map(|name| entry(name, TestOutcome::Passed)).collect::<Vec<_>>()
    );
}

const PARENT_RESULT_AFTER_CHILD_START: &str = "     Running tests/vcs/main.rs (cargo-target/debug/build/ccvcslib/5e95cb21a63f4013/out/vcs-5e95cb21a63f4013)

running 355 tests
test git_vcs_refs::ref_value_answers_a_branch_a_symbolic_refs_target_and_none_for_absent_or_corrupt ... ok

running 1 test
test git_vcs_process_cap::cap_child ... test git_vcs_refs::refs_under_an_empty_prefix_lists_every_ref ... ok
test git_vcs_ref_writes::put_on_branch_changes_only_the_requested_head ... ok
ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 354 filtered out; finished in 0.40s

running 1 test
test git_vcs_process_cap::cap_child ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 354 filtered out; finished in 0.48s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
";

#[test]
fn reads_parent_and_child_in_first_seen_order() {
    use TestOutcome::Passed;
    assert_eq!(
        read_tests(&RunLog::text(PARENT_RESULT_AFTER_CHILD_START)),
        vec![
            entry("git_vcs_refs::ref_value_answers_a_branch_a_symbolic_refs_target_and_none_for_absent_or_corrupt", Passed),
            entry("git_vcs_process_cap::cap_child", Passed),
            entry("git_vcs_refs::refs_under_an_empty_prefix_lists_every_ref", Passed),
            entry("git_vcs_ref_writes::put_on_branch_changes_only_the_requested_head", Passed),
        ]
    );
}

#[test]
fn reads_each_libtest_line_with_the_failures_place_and_message() {
    assert_eq!(
        read_tests(&RunLog::text(LIBTEST_RUN)),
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
    assert_eq!(read_tests(&RunLog::text(output)), vec![entry("parse::works", TestOutcome::Passed)]);
}

#[test]
fn reads_libtest_lines_through_colour() {
    let output = "test tests::a ... \x1b[32mok\x1b[0m\ntest tests::b ... \x1b[31mFAILED\x1b[0m\n\
        test tests::c ... \x1b[33mignored\x1b[0m\n";
    assert_eq!(
        read_tests(&RunLog::text(output)),
        vec![
            entry("tests::a", TestOutcome::Passed),
            entry("tests::b", TestOutcome::Failed),
            entry("tests::c", TestOutcome::Skipped),
        ]
    );
}

#[test]
fn a_failure_with_no_panic_in_the_output_has_no_place_or_message() {
    assert_eq!(
        read_tests(&RunLog::text("test tests::quiet ... FAILED\n")),
        vec![entry("tests::quiet", TestOutcome::Failed)]
    );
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
        read_tests(&RunLog::text(NEXTEST_RUN)),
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
        read_tests(&RunLog::text(output)).into_iter().map(|entry| (entry.name, entry.outcome)).collect();
    let failing = ["a::fail", "a::abrt", "a::kill", "a::timeout", "a::leak_fail", "a::abort"];
    let expected: Vec<(String, TestOutcome)> =
        failing.iter().map(|name| (name.to_string(), TestOutcome::Failed)).collect();
    assert_eq!(names, expected);
}

const RETRY_RUN: &str = "    Starting 1 test across 1 binary\n\
    TRY 1 FAIL [   0.003s] k tests::flaky\n\
--- TRY 1 STDOUT:        k tests::flaky ---\n\n\
running 1 test\ntest tests::flaky ... FAILED\n\n\
failures:\n\nfailures:\n    tests::flaky\n\n\
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n\
--- TRY 1 STDERR:        k tests::flaky ---\n\
thread 'tests::flaky' panicked at src/lib.rs:7:9:\nboom\n\
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n\n\
   RETRY 2/3 [         ] k tests::flaky\n\
    TRY 2 PASS [   0.002s] k tests::flaky\n\
------------\n\
     Summary [   0.005s] 1 test run: 1 passed (1 flaky), 0 skipped\n\
   FLAKY 2/3 [   0.002s] k tests::flaky\n";

const RETRY_BESIDE_A_FAILURE: &str = "    TRY 1 FAIL [   0.003s] k tests::flaky\n\
--- TRY 1 STDERR:        k tests::flaky ---\n\
thread 'tests::flaky' panicked at src/lib.rs:7:9:\nboom\n\n\
   RETRY 2/3 [         ] k tests::flaky\n\
    TRY 2 PASS [   0.002s] k tests::flaky\n\
        FAIL [   0.004s] k tests::broken\n\
--- STDOUT:              k tests::broken ---\n\n\
running 1 test\ntest tests::broken ... FAILED\n\n\
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.00s\n\n\
--- STDERR:              k tests::broken ---\n\
thread 'tests::broken' panicked at src/lib.rs:20:5:\nwrong\n\n\
------------\n\
     Summary [   0.009s] 2 tests run: 1 passed (1 flaky), 1 failed, 0 skipped\n\
   FLAKY 2/3 [   0.002s] k tests::flaky\n\
        FAIL [   0.004s] k tests::broken\n\
error: test run failed\n";

#[test]
fn a_test_that_passes_on_nextests_retry_is_flaky() {
    use TestOutcome::{Failed, Passed};
    let zero = "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
    let one = "test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
    let block_after_the_pass = format!(
        "    TRY 1 FAIL [   0.003s] k tests::flaky\n    TRY 2 PASS [   0.002s] k tests::flaky\n\
         --- TRY 1 STDOUT:        k tests::flaky ---\nrunning 1 test\ntest tests::flaky ... FAILED\n{one}"
    );
    let try_summary_beside_a_plain_block = format!(
        "    TRY 1 FAIL [   0.003s] k tests::flaky\n--- TRY 1 STDOUT:        k tests::flaky ---\n\
         test tests::flaky ... FAILED\n{one}    TRY 2 PASS [   0.002s] k tests::flaky\n\
         \x20       PASS [   0.001s] k tests::steady\n--- STDOUT:              k tests::steady ---\n\
         test tests::steady ... ok\ntest tests::steady ... FAILED\n{zero}"
    );
    let rows: Vec<(&str, &str, Vec<TestEntry>)> = vec![
        (
            "a failed try then a passing try, in place",
            "    TRY 1 FAIL [   0.003s] k tests::flaky\n       RETRY 2/3 [         ] k tests::flaky\n\
             \x20       PASS [   0.001s] k tests::steady\n    TRY 2 PASS [   0.002s] k tests::flaky\n\
             \x20      FLAKY 2/3 [   0.002s] k tests::flaky\n",
            vec![flaky("tests::flaky", None, None), entry("tests::steady", Passed)],
        ),
        (
            "only within its binary",
            "    TRY 1 FAIL [   0.003s] adder tests::flaky\n\
             \x20       FAIL [   0.003s] adder::api tests::flaky\n\
             \x20   TRY 2 PASS [   0.002s] adder tests::flaky\n",
            vec![flaky("tests::flaky", None, None), entry("tests::flaky", Failed)],
        ),
        (
            "a retry capture gives the failed try's panic",
            RETRY_RUN,
            vec![flaky("tests::flaky", Some("src/lib.rs:7:9"), Some("boom"))],
        ),
        (
            "another test failing leaves it flaky",
            RETRY_BESIDE_A_FAILURE,
            vec![
                flaky("tests::flaky", Some("src/lib.rs:7:9"), Some("boom")),
                failed("tests::broken", "src/lib.rs:20:5", "wrong"),
            ],
        ),
        ("a FLAKY line alone", "   FLAKY 2/3 [   0.002s] k tests::flaky\n", vec![flaky("tests::flaky", None, None)]),
        (
            "a failure after the flaky pass",
            "    TRY 1 FAIL [   0.003s] k tests::odd\n    TRY 2 PASS [   0.002s] k tests::odd\n\
             \x20       FAIL [   0.004s] k tests::odd\n",
            vec![entry("tests::odd", Failed)],
        ),
        ("a failed try's block printed after the pass", &block_after_the_pass, vec![flaky("tests::flaky", None, None)]),
        (
            "a retry block's summary is not its section's",
            &try_summary_beside_a_plain_block,
            vec![flaky("tests::flaky", None, None), entry("tests::steady", Passed)],
        ),
    ];
    for (label, output, expected) in rows {
        assert_eq!(read_tests(&RunLog::text(output)), expected, "{label}");
    }
}

#[test]
fn a_later_failing_try_leaves_the_test_failed() {
    let output = "    TRY 1 PASS [   0.003s] k tests::odd\n    TRY 2 FAIL [   0.003s] k tests::odd\n";
    assert_eq!(read_tests(&RunLog::text(output)), vec![entry("tests::odd", TestOutcome::Failed)]);
}

#[test]
fn reads_nextest_lines_through_colour_and_a_counter() {
    let output = concat!(
        "        \x1b[32;1mPASS\x1b[0m [   0.004s] ( 1/2) \x1b[35madder\x1b[0m ",
        "\x1b[36mtests::\x1b[1madds\x1b[0m\n",
    );
    assert_eq!(read_tests(&RunLog::text(output)), vec![entry("tests::adds", TestOutcome::Passed)]);
}

#[test]
fn a_status_word_without_its_time_is_not_an_entry() {
    assert_eq!(read_tests(&RunLog::text("PASS the salt\nFAIL safe mode engaged\n")), vec![]);
}

#[test]
fn nothing_from_output_with_no_test_lines() {
    assert_eq!(read_tests(&RunLog::text("")), vec![]);
    let none_ran = "running 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored\n";
    assert_eq!(read_tests(&RunLog::text(none_ran)), vec![]);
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
        read_tests(&RunLog::text(output)),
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
        read_tests(&RunLog::text(output)),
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
        read_tests(&RunLog::text(output)),
        vec![failed("tests::parse", "src/lib.rs:7:5", "lib parse broke"), entry("tests::parse", TestOutcome::Passed)]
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
        read_tests(&RunLog::text(output)),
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
        read_tests(&RunLog::text(output)),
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
        read_tests(&RunLog::text(RSTEST_LIBTEST_RUN)),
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
            failed(
                "tests::adds::case_10",
                "src/lib.rs:21:9",
                "assertion `left == right` failed\n  left: 19\n right: 20",
            ),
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
        read_tests(&RunLog::text(output)),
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
        read_tests(&RunLog::text(output)),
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
        read_tests(&RunLog::text(TEST_CASE_LIBTEST_RUN)),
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
        read_tests(&RunLog::text(output)),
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
        read_tests(&RunLog::text(TABLES_NEXTEST_RUN)),
        vec![
            entry("tests::adds::case_1", TestOutcome::Passed),
            entry("tests::adds::case_2_negative", TestOutcome::Passed),
            failed(
                "tests::adds::case_10",
                "src/lib.rs:21:9",
                "assertion `left == right` failed\n  left: 19\n right: 20",
            ),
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
        read_tests(&RunLog::text(output)),
        vec![
            entry("tests::adds::case_1", TestOutcome::Passed),
            entry("tests::matrix::x_2_2::y_1_3", TestOutcome::Passed),
            entry("tests::multiplies::_2_2_expects_4", TestOutcome::Passed),
        ]
    );
}

#[test]
fn a_failed_read_under_summaries_counting_0_failed_gives_no_entry() {
    use TestOutcome::{Failed, Passed};
    let zero = "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
    let one = "test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
    let stray_line = format!("test x ... ok\ntest y ... FAILED\n{zero}");
    let stray_bare = format!("test w ... ok\ntest x ... child\nFAILED\n{zero}");
    let after_ok = format!("test x ... ok\ntest x ... FAILED\n{zero}");
    let counted = format!("test z ... FAILED\n{one}");
    let rows = [
        ("a stray FAILED line", stray_line.as_str(), vec![entry("x", Passed)]),
        ("a stray bare FAILED completing a pending test", stray_bare.as_str(), vec![entry("w", Passed)]),
        ("a stray FAILED after the test's ok", after_ok.as_str(), vec![entry("x", Passed)]),
        ("a FAILED the summary counts", counted.as_str(), vec![entry("z", Failed)]),
    ];
    for (label, output, expected) in rows {
        assert_eq!(read_tests(&RunLog::text(output)), expected, "{label}");
    }
}

pub(super) const PROCESS_CAP: &str = "     Running unittests src/lib.rs (cargo-target/debug/build/ccvcslib/98b3ecf38abb81c2/out/ccvcslib-98b3ecf38abb81c2)

running 449 tests
running 1 test
test take_git_slot_integration::a_stopped_call_frees_its_slot ... test wait_bounded_integration::a_child_that_exits_gives_its_status ... ok
test git_run_integration::inherited_git_controls_are_sanitized_in_a_child_process ... ok
test wait_bounded_integration::a_failed_wait_answers_failed_with_no_exit_code ... ok
test git_run_integration::inherited_git_variables_are_removed_in_a_child_process ... ok

running 1 test
test take_git_slot_integration::an_unarmed_call_frees_its_slot_while_a_hook_child_holds_the_pipe ...\x20
running 1 test
test take_git_slot_integration::an_armed_call_keeps_its_slot_until_its_readers_end ...\x20
running 1 test
test take_git_slot_integration::child_deadline_waiting_for_slot ... test wait_bounded_integration::a_stopped_call_ends_the_wait_with_no_status ... ok
test wait_bounded_integration::child_spins_for_the_time_it_is_told ... ok
test git_run_integration::git_run_output_keeps_stdout_on_a_failed_exit ... ok
test file_at_revision_reply_tests::file_at_revision_reply_keeps_output_of_exactly_64_mib ... ok
ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 448 filtered out; finished in 0.10s

test take_git_slot_integration::an_unarmed_call_frees_its_slot_while_a_hook_child_holds_the_pipe ... ok
test git_stop_integration::cancellation_stops_a_running_hook_and_its_child ... ok
test wait_bounded_integration::a_child_that_makes_no_progress_is_killed_after_the_stall_bound ... ok
ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 448 filtered out; finished in 0.21s

test git_stop_integration::deadline_stops_a_call_whose_hook_left_a_child_on_the_pipe ... ok
test wait_until_stopped_integration::a_failed_wait_answers_failed_with_no_exit_code_unarmed ... ok
test with_lock_suffix_tests::unit_a_with_lock_suffix_adds_lock_to_the_file_name ... ok
test take_git_slot_integration::an_armed_call_keeps_its_slot_until_its_readers_end ... ok
test wait_bounded_integration::an_armed_give_up_stops_the_group ... ok
test git_stop_integration::deadline_stops_a_running_hook_and_its_child ... ok
ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 448 filtered out; finished in 0.34s

test take_git_slot_integration::a_stopped_call_frees_its_slot ... ok
ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 448 filtered out; finished in 0.33s

test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 13.52s
";

pub(super) const ZERO_FAILED_GAP: &str = "     Running tests/a.rs (target/debug/deps/a-1a2b)\n\
    running 3 tests\ntest a ... \ntest b ... \ntest c ... ok\nok\n\
    test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";

#[test]
fn keeps_every_waiting_name_in_first_seen_order() {
    use TestOutcome::{Failed, Passed};
    let process_cap = [
        "take_git_slot_integration::a_stopped_call_frees_its_slot",
        "wait_bounded_integration::a_child_that_exits_gives_its_status",
        "git_run_integration::inherited_git_controls_are_sanitized_in_a_child_process",
        "wait_bounded_integration::a_failed_wait_answers_failed_with_no_exit_code",
        "git_run_integration::inherited_git_variables_are_removed_in_a_child_process",
        "take_git_slot_integration::an_unarmed_call_frees_its_slot_while_a_hook_child_holds_the_pipe",
        "take_git_slot_integration::an_armed_call_keeps_its_slot_until_its_readers_end",
        "take_git_slot_integration::child_deadline_waiting_for_slot",
        "wait_bounded_integration::a_stopped_call_ends_the_wait_with_no_status",
        "wait_bounded_integration::child_spins_for_the_time_it_is_told",
        "git_run_integration::git_run_output_keeps_stdout_on_a_failed_exit",
        "file_at_revision_reply_tests::file_at_revision_reply_keeps_output_of_exactly_64_mib",
        "git_stop_integration::cancellation_stops_a_running_hook_and_its_child",
        "wait_bounded_integration::a_child_that_makes_no_progress_is_killed_after_the_stall_bound",
        "git_stop_integration::deadline_stops_a_call_whose_hook_left_a_child_on_the_pipe",
        "wait_until_stopped_integration::a_failed_wait_answers_failed_with_no_exit_code_unarmed",
        "with_lock_suffix_tests::unit_a_with_lock_suffix_adds_lock_to_the_file_name",
        "wait_bounded_integration::an_armed_give_up_stops_the_group",
        "git_stop_integration::deadline_stops_a_running_hook_and_its_child",
    ];
    let unread = |name| TestEntry {
        message: Some("outcome not read: no test result counts for this binary".to_owned()),
        ..entry(name, Failed)
    };
    let rows = [
        ("process cap", PROCESS_CAP, process_cap.iter().map(|name| entry(name, Passed)).collect()),
        (
            "zero failed keeps unread names without messages",
            ZERO_FAILED_GAP,
            vec![entry("a", Passed), entry("b", Passed), entry("c", Passed)],
        ),
        (
            "a later stretch counts zero failures",
            "--- STDOUT: k a ---\ntest a ... \n--- STDOUT: k b ---\ntest result: ok. 1 passed; 0 failed;",
            vec![entry("a", Passed)],
        ),
        (
            "a later stretch counts a failure",
            "--- STDOUT: k a ---\ntest a ... \n--- STDOUT: k b ---\ntest result: FAILED. 0 passed; 1 failed;",
            vec![TestEntry {
                message: Some("outcome not read: the test result counts do not match the tests read".to_owned()),
                ..entry("a", Failed)
            }],
        ),
        (
            "one ambiguous ok",
            "test a ... \ntest b ... \nok\ntest result: ok. 2 passed; 0 failed;",
            vec![entry("a", Passed), entry("b", Passed)],
        ),
        (
            "listed failure",
            "test a ... \ntest b ... \nFAILED\nok\n\nfailures:\n    b\n\ntest result: FAILED. 1 passed; 1 failed;",
            vec![entry("a", Passed), entry("b", Failed)],
        ),
        (
            "one waiting",
            "test a ... child\nFAILED\ntest result: FAILED. 0 passed; 1 failed;",
            vec![entry("a", Failed)],
        ),
        ("no counts", "test a ... \ntest b ... \nok", vec![unread("a"), unread("b")]),
        (
            "nextest status survives settlement",
            "        PASS [   0.004s] k tests::x\n--- STDOUT:              k tests::x ---\nrunning 1 test\n\
             test tests::x ... \ntest tests::y ... \n        PASS [   0.004s] k tests::z",
            vec![entry("tests::x", Passed), unread("tests::y"), entry("tests::z", Passed)],
        ),
    ];
    for (label, log, expected) in rows {
        assert_eq!(read_tests(&RunLog::text(log)), expected, "{label}");
    }
}
