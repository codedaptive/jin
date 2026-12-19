use super::told_to_stop::told_to_stop;
use std::sync::atomic::AtomicBool;

#[test]
fn only_the_first_stop_reports_the_ended_runs() {
    for (ended, expected) in [
        (0, "cjin was told to stop: it ended 0 runs and launched nothing more; what finished is saved."),
        (1, "cjin was told to stop: it ended 1 run and launched nothing more; what finished is saved."),
        (2, "cjin was told to stop: it ended 2 runs and launched nothing more; what finished is saved."),
    ] {
        let said = AtomicBool::new(false);
        assert_eq!(told_to_stop(&said, ended).as_deref(), Some(expected));
        assert_eq!(told_to_stop(&said, 0), None, "ended={ended}");
    }
}
