// codechi:test zut
use super::earlier_skip;

const T: &str = "rs:pkg/test/target::m::t";

macro_rules! cases {
    ($($name:ident: ($outcome:expr, $test:expr, $texts:expr, $expected:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            assert_eq!(earlier_skip($outcome, $test, || Ok::<_, std::convert::Infallible>($texts)), Ok($expected));
        })+
    };
}

const EMPTY: &[&str] = &[];

cases! {
    explicit: ("skipped", T, &[""], true),
    failure: ("fail", T, &["1 skipped in 0.1s"], false),
    pass: ("pass", T, &[""], false),
    why: ("error", T, &["the runner did not run exactly one test: 1 skipped in 0.1s"], true),
    untimed: ("error", T, &["the runner did not run exactly one test: 1 skipped"], true),
    untimed_mixed: ("error", T, &["the runner did not run exactly one test: 1 error, 1 skipped"], false),
    none: ("error", T, &["the runner did not run exactly one test: 0 skipped in 0.1s"], false),
    cargo: ("error", T, &["the runner did not run exactly one test: test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s"], true),
    cargo_output: ("error", T, &["\nrunning 1 test\ntest m::t ... ignored\n\ntest result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n"], true),
    pytest_ignored_line: ("error", "py:a/test_x.py::m::t", &["test m::t ... ignored"], false),
    pytest_ignored_summary: ("error", "py:a/test_x.py::m::t", &["the runner did not run exactly one test: test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s"], false),
    cargo_passed: ("error", T, &["the runner did not run exactly one test: test result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s"], false),
    cargo_failed: ("error", T, &["the runner did not run exactly one test: test result: FAILED. 0 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s"], false),
    cargo_failed_then_ignored: ("error", T, &["test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\ntest result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s"], false),
    cargo_passed_then_ignored: ("error", T, &["test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\ntest result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s"], false),
    cargo_none: ("error", T, &["test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s"], false),
    passed: ("error", T, &["the runner did not run exactly one test: 1 skipped, 1 passed in 0.1s"], false),
    failed: ("error", T, &["the runner did not run exactly one test: 1 skipped, 1 failed in 0.1s"], false),
    errors: ("error", T, &["the runner did not run exactly one test: 1 skipped, 2 errors in 0.1s"], false),
    xfailed: ("error", T, &["the runner did not run exactly one test: 1 skipped, 1 xfailed in 0.1s"], false),
    xpassed: ("error", T, &["the runner did not run exactly one test: 1 skipped, 1 xpassed in 0.1s"], false),
    second: ("error", T, &["runner error", "the runner did not run exactly one test: 1 skipped in 0.1s"], true),
    neither: ("error", T, &["runner error", "the runner did not run exactly one test: 1 failed in 0.1s"], false),
    empty: ("error", T, EMPTY, false),
    test_line: ("error", T, &["test m::t ... ignored\n\ntest result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s"], true),
    two_ignored: ("error", T, &["test result: ok. 0 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 0.00s"], false),
    unprefixed_pytest: ("error", T, &["1 skipped in 0.1s"], false),
    unprefixed_pytest_decorated: ("error", T, &["== 2 skipped, 0 failed in 0.2s =="], false),
    other_test_ignored: ("error", "rs:pkg/test/target::other::u", &["test m::t ... ignored"], false),
    own_ignored_beside_another: ("error", T, &["test other::u ... ignored\ntest m::t ... FAILED"], false),
    own_ok: ("error", T, &["test m::t ... ok"], false),
    own_ignored_reason: ("error", T, &["test m::t ... ignored, needs a db"], true),
    prefix_name: ("error", T, &["test m::t2 ... ignored"], false),
    no_name_in_id: ("error", "py:a/test_x.py", &["test m::t ... ignored"], false),
    fourth_form: ("error", T, &["the test was skipped when run, so it proves nothing"], true),
    bare_prefix: ("error", T, &["the test was skipped when run"], false),
    near_miss_sentence: ("error", T, &["the test was skipped when run, so it proves little"], false),
    swift_case_sentence: ("error", T, &["case: the test was skipped when run, so it proves nothing"], true),
    swift_not_judged_again: ("error", T, &["case: the test was skipped when run"], false),
}

#[test]
fn fetches_only_for_an_error() {
    for (outcome, expected) in [
        ("skipped", Ok(true)),
        ("fail", Ok(false)),
        ("pass", Ok(false)),
        ("error", Err("unread")),
    ] {
        assert_eq!(earlier_skip(outcome, T, || Err::<[&str; 0], _>("unread")), expected, "{outcome}");
    }
}
