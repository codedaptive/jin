use super::outcome_change;

macro_rules! changes {
    ($($name:ident: ($was:literal, $now:literal, $expected:expr)),+ $(,)?) => {
        $(#[test] fn $name() {
            assert_eq!(outcome_change("a/t::x", $was, $now, "disk full").as_deref(), $expected);
        })+
    };
}

changes! {
    failure_to_pass: ("fail", "pass", Some("a/t::x: was failure, now pass (full run: disk full).")),
    pass_to_failure: ("pass", "fail", Some("a/t::x: was pass, now failure (full run: disk full).")),
    unknown_to_pass: ("not known", "pass", Some("a/t::x: was not known, now pass (full run: disk full).")),
    unchanged: ("error", "error", None),
    dispute_to_pass: ("disputed", "pass", Some("a/t::x: was dispute, now pass (full run: disk full).")),
}
