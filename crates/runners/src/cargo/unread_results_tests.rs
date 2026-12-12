use super::unread_results::unread_results;
use crate::text::RunLog;

const A_HEADER: &str = "     Running tests/a.rs (target/debug/deps/a-1a2b)\n";
const B_HEADER: &str = "     Running tests/b.rs (target/debug/deps/b-3c4d)\n";
const A_AGREES: &str = "running 2 tests\ntest x ... ok\ntest y ... ok\n\
    test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
const B_WAITS: &str = "running 2 tests\ntest x ... ok\ntest y ... child textok\n\
    test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
const INTERLEAVED: &str = "running 3 tests\n\
    test a ... child says hi\nok\n\
    test b ... child starts\nchild waits\nok\n\
    test c ... child endsok\n\
    test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
const TERSE: &str = "running 3 tests\n..i\n\
    test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
const NEXTEST: &str = "        PASS [   0.004s] adder tests::a\n        FAIL [   0.005s] adder tests::x\n\
    --- STDOUT:              adder tests::x ---\n\nrunning 1 test\ntest tests::x ... FAILED\n\n\
    failures:\n    tests::x\n\n\
    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s\n\n\
    \x20       PASS [   0.006s] adder tests::b\n";
const TRY_LOSES_ONE: &str = "    TRY 1 FAIL [   0.003s] adder tests::x\n\
    --- TRY 1 STDOUT:        adder tests::x ---\n\nrunning 1 test\ntest tests::x ... child textFAILED\n\n\
    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s\n";
const FAILED_LOST: &str = "test x ... ok\ntest y ... child textFAILED\n\
    test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
const GLUED_BEFORE: &str = "test p ... ok\n\
    run_empty_json: test integration::platform_verb_tests::platform_verb_a_status ... ok\nok\n\
    test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
const STRAY_FAILED: &str = "test x ... ok\ntest y ... child\nFAILED\n\
    test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
const GLUED_AFTER: &str = "test a ... ok[CodeGraph builder]\n\
    test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
const COLOURED: &str = "test x ... ok\ntest y ... child textok\n\
    test result: \x1b[32mok\x1b[0m. \x1b[1m2\x1b[0m passed; 0 failed; 0 ignored; 0 measured\n";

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
fn names_each_section_whose_summary_counts_other_than_the_results_read() {
    let a_agrees = format!("{A_HEADER}{A_AGREES}");
    let b_waits = format!("{A_HEADER}{A_AGREES}{B_HEADER}{B_WAITS}");
    let both_wait = format!("{A_HEADER}{B_WAITS}{B_HEADER}{B_WAITS}");
    let rows: [(&str, &str, Option<&str>); 18] = [
        (
            "a copy's whole line is the binary's",
            PARENT_RESULT_AFTER_CHILD_START,
            Some(concat!(
                "results that could not be read: vcs-5e95cb21a63f4013 tests/vcs/main.rs: ",
                "the summary counts 3 passed and 0 failed, the test lines 4 passed and 0 failed",
            )),
        ),
        ("agreeing single binary", &a_agrees, None),
        ("interleaved results reconcile without a header", INTERLEAVED, None),
        ("second binary reconciles", &b_waits, None),
        ("both binaries reconcile independently", &both_wait, None),
        (
            "a retry block's summary counts toward its binary",
            super::read_tests_tests::TRY_BESIDE_PLAIN,
            Some(concat!(
                "results that could not be read: k: the summary counts 1 passed and 1 failed, ",
                "the test lines 1 passed and 2 failed",
            )),
        ),
        ("process cap", super::read_tests_tests::PROCESS_CAP, None),
        (
            "interleaved summary fragments and repeated child names",
            "running 3 tests\ntest p::cap_child ... \ntest p::cap_child ... \ntest p::a ... ok\nok\n\nok\ntest result: \n\
             test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 354 filtered out; finished in 7.73s\n\n\
             ok. 1 passed; 0 failed; 0 ignored; 0 measured; 354 filtered out; finished in 2.41s\n\
             test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.00s",
            None,
        ),
        (
            "waiting without a summary",
            "test a ... ",
            Some("results that could not be read: no test result counts for this binary (a outcome not read)"),
        ),
        ("terse run names no test", TERSE, None),
        ("nextest block beside nextest status lines", NEXTEST, None),
        (
            "a nextest retry block is its binary's section",
            TRY_LOSES_ONE,
            Some(concat!(
                "results that could not be read: adder: the summary counts 0 passed and 1 failed, ",
                "the test lines 0 passed and 0 failed (tests::x outcome not read)",
            )),
        ),
        (
            "zero failed still names unread outcomes",
            super::read_tests_tests::ZERO_FAILED_GAP,
            Some(concat!(
                "results that could not be read: a-1a2b tests/a.rs: the summary counts 2 passed and 0 failed, ",
                "the test lines 1 passed and 0 failed (a, b outcome not read)",
            )),
        ),
        (
            "a lost failed result",
            FAILED_LOST,
            Some(concat!(
                "results that could not be read: the summary counts 1 passed and 1 failed, ",
                "the test lines 1 passed and 0 failed (y outcome not read)",
            )),
        ),
        (
            "other text before a result line, its own status alone after",
            GLUED_BEFORE,
            Some(concat!(
                "results that could not be read: the summary counts 2 passed and 0 failed, ",
                "the test lines 1 passed and 0 failed",
            )),
        ),
        ("coloured summary reconciles", COLOURED, None),
        (
            "a stray FAILED under a summary counting 0 failed is named",
            STRAY_FAILED,
            Some(concat!(
                "results that could not be read: the summary counts 1 passed and 0 failed, ",
                "the test lines 1 passed and 1 failed (y read as failed)",
            )),
        ),
        ("output glued after the status agrees", GLUED_AFTER, None),
    ];
    for (label, output, expected) in rows {
        assert_eq!(unread_results(&RunLog::text(output)).as_deref(), expected, "{label}");
    }
}
