// codechi:test zut
use super::lost_reason;
use cjin_store::Registrations;

fn check_lost_reason(test: &str, key: &str, expected: Option<&str>) {
    let mut regs = Registrations::default();
    regs.unreadable_inputs.insert("t".into(), ["lost".into(), "keyless".into(), "no_reason".into()].into());
    regs.missing.insert("t".into(), [
        ("lost".into(), "unreadable inputs".into()),
        ("cut".into(), "unreadable inputs".into()),
        ("keyless".into(), "unreadable key".into()),
    ].into());
    assert_eq!(lost_reason(&regs, test, key), expected);
}

macro_rules! lost_reason_rows {
    ($($name:ident: ($test:expr, $key:expr, $expected:expr)),+ $(,)?) => {
        $(#[test] fn $name() { check_lost_reason($test, $key, $expected); })+
    };
}

lost_reason_rows! {
    unreadable_inputs_are_named: ("t", "lost", Some("unreadable inputs")),
    key_not_in_unreadable_inputs: ("t", "cut", None),
    unreadable_key_is_not_a_registration_reason: ("t", "keyless", None),
    no_missing_reason: ("t", "no_reason", None),
    different_test: ("other", "lost", None),
}
