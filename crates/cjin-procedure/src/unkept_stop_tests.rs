// codechi:test zut
use crate::unkept_stop::unkept_stop;

#[test]
fn unkept_stop_says_what_finished_is_not_kept() {
    for (line, expected) in [
        (cjin_runner::told_to_stop("test_three"),
         "test_three was stopped, with every process it started, when Jin was told to stop; it runs again on the next call. What finished is not kept."),
        ("test was stopped at the bound --within gave this invocation".into(),
         "test was stopped at the bound --within gave this invocation. What finished is not kept."),
        ("ccting reach was stopped at the bound --within gave this invocation, with every process it started.".into(),
         "ccting reach was stopped at the bound --within gave this invocation, with every process it started. What finished is not kept."),
    ] {
        let unkept = unkept_stop(&line);
        assert_eq!(unkept, expected, "{line}");
        assert!(!cjin_runner::ended_by_stop(&unkept), "{line}");
    }
}
