// codechi:test zut
use super::earlier_skip;

const T: &str = "rs:pkg/test/target::m::t";

macro_rules! cases {
    ($($name:ident: ($kind:expr, $outcome:expr, $test:expr, $texts:expr, $expected:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            assert_eq!(earlier_skip($kind, $outcome, $test, || Ok::<_, std::convert::Infallible>($texts)), Ok($expected));
        })+
    };
}

const EMPTY: &[&str] = &[];

cases! {
    explicit: (Some("cargo"), "skipped", T, &[""], true),
    failure: (Some("cargo"), "fail", T, &["1 skipped in 0.1s"], false),
    pass: (Some("cargo"), "pass", T, &[""], false),
    timed_pytest_summary_under_cargo: (Some("cargo"), "error", T, &["the runner did not run exactly one test: 1 skipped in 0.1s"], false),
    untimed: (Some("cargo"), "error", T, &["the runner did not run exactly one test: 1 skipped"], true),
    untimed_mixed: (Some("cargo"), "error", T, &["the runner did not run exactly one test: 1 error, 1 skipped"], false),
    none: (Some("pytest"), "error", T, &["the runner did not run exactly one test: 0 skipped in 0.1s"], false),
    cargo: (Some("cargo"), "error", T, &["the runner did not run exactly one test: test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s"], true),
    cargo_output: (Some("cargo"), "error", T, &["\nrunning 1 test\ntest m::t ... ignored\n\ntest result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n"], true),
    pytest_ignored_line: (Some("pytest"), "error", "py:a/test_x.py::m::t", &["test m::t ... ignored"], false),
    pytest_ignored_summary: (Some("pytest"), "error", "py:a/test_x.py::m::t", &["the runner did not run exactly one test: test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s"], false),
    cargo_passed: (Some("cargo"), "error", T, &["the runner did not run exactly one test: test result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s"], false),
    cargo_failed: (Some("cargo"), "error", T, &["the runner did not run exactly one test: test result: FAILED. 0 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s"], false),
    cargo_failed_then_ignored: (Some("cargo"), "error", T, &["test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\ntest result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s"], false),
    cargo_passed_then_ignored: (Some("cargo"), "error", T, &["test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\ntest result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s"], false),
    cargo_none: (Some("cargo"), "error", T, &["test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s"], false),
    passed: (Some("pytest"), "error", T, &["the runner did not run exactly one test: 1 skipped, 1 passed in 0.1s"], false),
    failed: (Some("pytest"), "error", T, &["the runner did not run exactly one test: 1 skipped, 1 failed in 0.1s"], false),
    errors: (Some("pytest"), "error", T, &["the runner did not run exactly one test: 1 skipped, 2 errors in 0.1s"], false),
    xfailed: (Some("pytest"), "error", T, &["the runner did not run exactly one test: 1 skipped, 1 xfailed in 0.1s"], false),
    xpassed: (Some("pytest"), "error", T, &["the runner did not run exactly one test: 1 skipped, 1 xpassed in 0.1s"], false),
    timed_pytest_summary_second_text_under_cargo: (Some("cargo"), "error", T, &["runner error", "the runner did not run exactly one test: 1 skipped in 0.1s"], false),
    neither: (Some("cargo"), "error", T, &["runner error", "the runner did not run exactly one test: 1 failed in 0.1s"], false),
    empty: (Some("cargo"), "error", T, EMPTY, false),
    test_line: (Some("cargo"), "error", T, &["test m::t ... ignored\n\ntest result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s"], true),
    two_ignored: (Some("cargo"), "error", T, &["test result: ok. 0 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 0.00s"], false),
    unprefixed_pytest: (Some("cargo"), "error", T, &["1 skipped in 0.1s"], false),
    unprefixed_pytest_decorated: (Some("cargo"), "error", T, &["== 2 skipped, 0 failed in 0.2s =="], false),
    other_test_ignored: (Some("cargo"), "error", "rs:pkg/test/target::other::u", &["test m::t ... ignored"], false),
    own_ignored_beside_another: (Some("cargo"), "error", T, &["test other::u ... ignored\ntest m::t ... FAILED"], false),
    own_ok: (Some("cargo"), "error", T, &["test m::t ... ok"], false),
    own_ignored_reason: (Some("cargo"), "error", T, &["test m::t ... ignored, needs a db"], true),
    prefix_name: (Some("cargo"), "error", T, &["test m::t2 ... ignored"], false),
    no_name_in_id: (Some("pytest"), "error", "py:a/test_x.py", &["test m::t ... ignored"], false),
    fourth_form: (Some("swift"), "error", T, &["the test was skipped when run, so it proves nothing"], true),
    bare_prefix: (Some("swift"), "error", T, &["the test was skipped when run"], false),
    near_miss_sentence: (Some("swift"), "error", T, &["the test was skipped when run, so it proves little"], false),
    swift_case_sentence: (Some("swift"), "error", T, &["case: the test was skipped when run, so it proves nothing"], true),
    swift_not_judged_again: (Some("swift"), "error", T, &["case: the test was skipped when run"], false),
    cargo_prefix_under_pytest: (Some("pytest"), "error", T, &["the runner did not run exactly one test: test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s"], false),
    cargo_kind_other_prefix: (Some("cargo"), "error", "cargo:pkg/test/target::m::t", &["test m::t ... ignored"], true),
    undeclared_cargo_summary: (None, "error", T, &["the runner did not run exactly one test: test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s"], false),
    undeclared_cargo_line: (None, "error", T, &["test m::t ... ignored"], false),
    undeclared_swift: (None, "error", T, &["the test was skipped when run, so it proves nothing"], false),
    swift_under_cargo: (Some("cargo"), "error", T, &["the test was skipped when run, so it proves nothing"], false),
    cargo_summary_without_one_test_prefix: (Some("cargo"), "error", T, &["test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s"], false),
    pytest_summary_under_swift: (Some("swift"), "error", T, &["the runner did not run exactly one test: 1 skipped in 0.1s"], false),
    pytest_summary_under_pytest: (Some("pytest"), "error", T, &["the runner did not run exactly one test: 1 skipped in 0.1s"], true),
    pytest_decorated_under_pytest: (Some("pytest"), "error", T, &["the runner did not run exactly one test: ==== 1 skipped in 0.1s ===="], true),
    pytest_summary_no_runner: (None, "error", T, &["the runner did not run exactly one test: 1 skipped in 0.1s"], false),
    neutral_no_runner: (None, "error", T, &["the runner did not run exactly one test: 1 skipped"], true),
    neutral_under_swift: (Some("swift"), "error", T, &["the runner did not run exactly one test: 1 skipped"], true),
    neutral_second_text_under_cargo: (Some("cargo"), "error", T, &["runner error", "the runner did not run exactly one test: 1 skipped"], true),
}

#[test]
fn cut_text_is_not_evidence() {
    let why = "the runner did not run exactly one test: 1 skipped";
    let head = format!("{why}\n{}", "x".repeat(crate::CUT_SIDE - why.len() - 1));
    let cut = format!("{head}{}{}", crate::cut_marker(5), "y".repeat(crate::CUT_SIDE));
    let uncut = format!("{head}{}", "y".repeat(crate::CUT_SIDE - 1));
    for (name, texts, expected) in [
        ("cut output", vec![cut.as_str()], false),
        ("uncut reason before cut output", vec![why, cut.as_str()], true),
        ("no cut marker", vec![uncut.as_str()], true),
    ] {
        assert_eq!(earlier_skip(Some("pytest"), "error", T, || Ok::<_, std::convert::Infallible>(texts)), Ok(expected), "{name}");
    }
}

#[test]
fn fetches_only_for_an_error() {
    for (outcome, expected) in [
        ("skipped", Ok(true)),
        ("fail", Ok(false)),
        ("pass", Ok(false)),
        ("error", Err("unread")),
    ] {
        assert_eq!(earlier_skip(Some("cargo"), outcome, T, || Err::<[&str; 0], _>("unread")), expected, "{outcome}");
    }
}
