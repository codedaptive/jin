use super::Checks;

#[test]
fn no_checks_is_not_a_pass() {
    let c = Checks::new();
    assert!(!c.passed());
    assert_eq!(c.why(), "no checks");
    assert_eq!(c.shown(), "");
}

#[test]
fn checks_that_hold_pass_and_are_shown() {
    let mut c = Checks::new();
    c.check(true, "exit 1, saw exit 1");
    c.check(true, "one receipt");
    assert!(c.passed());
    assert_eq!(c.shown(), "exit 1, saw exit 1; one receipt");
    assert_eq!(c.why(), "");
}

#[test]
fn one_failure_fails_and_the_failures_are_the_why() {
    let mut c = Checks::new();
    c.check(true, "held");
    c.check(false, "exit 1, saw exit 0");
    c.check(false, "one receipt, saw 0");
    assert!(!c.passed());
    assert_eq!(c.why(), "exit 1, saw exit 0; one receipt, saw 0");
    assert_eq!(c.shown(), "held");
}
