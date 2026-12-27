// codechi:test zut
use super::skip;

const T: &str = "rs:pkg/test/target::m::t";

macro_rules! cases {
    ($($name:ident: ($outcome:expr, $test:expr, $texts:expr, $expected:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            assert_eq!(skip($outcome, $test, || Ok::<_, std::convert::Infallible>($texts)), Ok($expected));
        })+
    };
}

cases! {
    explicit: ("skipped", T, &[""], true),
    swift: ("error", T, &["case: the test was skipped when run, so it proves nothing"], true),
    earlier_pytest: ("error", T, &["the runner did not run exactly one test: 1 skipped in 0.1s"], true),
    bare_prefix: ("error", T, &["the test was skipped when run"], false),
}

#[test]
fn fetches_only_for_an_error() {
    for (outcome, expected) in [
        ("skipped", Ok(true)),
        ("fail", Ok(false)),
        ("pass", Ok(false)),
        ("error", Err("unread")),
    ] {
        assert_eq!(skip(outcome, T, || Err::<[&str; 0], _>("unread")), expected, "{outcome}");
    }
}
