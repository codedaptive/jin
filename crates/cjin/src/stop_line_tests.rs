// codechi:test zut
use crate::stop_line::stop_line;
use std::sync::atomic::AtomicBool;

#[test]
fn announces_the_count_only_once() {
    for (ended, kept, line) in [
        (0, true, "cjin was told to stop: it ended 0 runs and launched nothing more; what finished is saved."),
        (1, true, "cjin was told to stop: it ended 1 run and launched nothing more; what finished is saved."),
        (2, true, "cjin was told to stop: it ended 2 runs and launched nothing more; what finished is saved."),
        (1, false, "cjin was told to stop: it ended 1 run and launched nothing more; what finished is not kept."),
    ] {
        let said = AtomicBool::new(false);
        assert_eq!(stop_line(&said, ended, kept).as_deref(), Some(line), "{line}");
        assert_eq!(stop_line(&said, 0, true), None, "{line}");
    }
}
