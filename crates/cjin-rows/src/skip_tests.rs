// codechi:test zut
use super::skip;

macro_rules! cases {
    ($($name:ident: ($outcome:expr, $texts:expr, $expected:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            assert_eq!(skip($outcome, || Ok::<_, std::convert::Infallible>($texts)), Ok($expected));
        })+
    };
}

const EMPTY: &[&str] = &[];

cases! {
    explicit: ("skipped", &[""], true),
    swift: ("error", &["case: the test was skipped when run"], true),
    why: ("error", &["the runner did not run exactly one test: 1 skipped in 0.1s"], true),
    untimed: ("error", &["the runner did not run exactly one test: 1 skipped"], true),
    untimed_mixed: ("error", &["the runner did not run exactly one test: 1 error, 1 skipped"], false),
    bare: ("error", &["1 skipped"], false),
    last: ("error", &["1 error in 0.1s\n== 2 skipped, 0 failed in 0.2s =="], true),
    mixed: ("error", &["1 skipped in 0.1s\n1 error, 1 skipped in 0.2s"], false),
    none: ("error", &["0 skipped in 0.1s"], false),
    cargo: ("error", &["the runner did not run exactly one test: test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s"], true),
    cargo_output: ("error", &["\nrunning 1 test\ntest m::t ... ignored\n\ntest result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n"], true),
    cargo_passed: ("error", &["the runner did not run exactly one test: test result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s"], false),
    cargo_failed: ("error", &["the runner did not run exactly one test: test result: FAILED. 0 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s"], false),
    cargo_failed_then_ignored: ("error", &["test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\ntest result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s"], false),
    cargo_passed_then_ignored: ("error", &["test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\ntest result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s"], false),
    cargo_none:("error", &["test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s"], false),
    failure: ("fail", &["1 skipped in 0.1s"], false),
    passed: ("error", &["1 skipped, 1 passed in 0.1s"], false),
    failed: ("error", &["1 skipped, 1 failed in 0.1s"], false),
    errors: ("error", &["1 skipped, 2 errors in 0.1s"], false),
    xfailed: ("error", &["1 skipped, 1 xfailed in 0.1s"], false),
    xpassed: ("error", &["1 skipped, 1 xpassed in 0.1s"], false),
    second: ("error", &["runner error", "1 skipped in 0.1s"], true),
    neither: ("error", &["runner error", "1 failed in 0.1s"], false),
    empty: ("error", EMPTY, false),
}

#[test]
fn fetches_only_for_an_error() {
    for (outcome, expected) in [
        ("skipped", Ok(true)),
        ("fail", Ok(false)),
        ("pass", Ok(false)),
        ("error", Err("unread")),
    ] {
        assert_eq!(skip(outcome, || Err::<[&str; 0], _>("unread")), expected, "{outcome}");
    }
}
