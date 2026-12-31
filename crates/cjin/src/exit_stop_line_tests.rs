// codechi:test zut
use crate::exit_stop_line::exit_stop_line;
use std::sync::atomic::AtomicBool;

#[test]
fn says_the_runs_the_stop_ended_and_whether_the_save_failed() {
    for (failed, ended, line) in [
        (false, 0, "it ended 0 runs and launched nothing more; what finished is saved."),
        (true, 1, "it ended 1 run and launched nothing more; what finished is not kept."),
        (false, 2, "it ended 2 runs and launched nothing more; what finished is saved."),
    ] {
        let said = AtomicBool::new(false);
        assert_eq!(exit_stop_line(&said, &AtomicBool::new(failed), ended), Some(format!("cjin was told to stop: {line}")));
        assert_eq!(exit_stop_line(&said, &AtomicBool::new(failed), ended), None, "{line}");
    }
}
