// codechi:test zut
use super::skip;

macro_rules! cases {
    ($($name:ident: ($outcome:expr, $text:expr, $expected:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() { assert_eq!(skip($outcome, $text), $expected); })+
    };
}

cases! {
    explicit: ("skipped", "", true),
    swift: ("error", "case: the test was skipped when run", true),
    why: ("error", "the runner did not run exactly one test: 1 skipped in 0.1s", true),
    last: ("error", "1 error in 0.1s\n== 2 skipped, 0 failed in 0.2s ==", true),
    mixed: ("error", "1 skipped in 0.1s\n1 error, 1 skipped in 0.2s", false),
    none: ("error", "0 skipped in 0.1s", false),
    cargo: ("error", "test result: ok. 1 ignored", false),
    failure: ("fail", "1 skipped in 0.1s", false),
    passed: ("error", "1 skipped, 1 passed in 0.1s", false),
    failed: ("error", "1 skipped, 1 failed in 0.1s", false),
    errors: ("error", "1 skipped, 2 errors in 0.1s", false),
    xfailed: ("error", "1 skipped, 1 xfailed in 0.1s", false),
    xpassed: ("error", "1 skipped, 1 xpassed in 0.1s", false),
}
