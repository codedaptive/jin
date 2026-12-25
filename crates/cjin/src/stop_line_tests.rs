// codechi:test zut
use crate::stop_line::stop_line;
use std::sync::atomic::AtomicBool;

#[test]
fn announces_the_count_only_once() {
    for (ended, line) in [
        (0, "cjin was told to stop: it ended 0 runs and launched nothing more."),
        (1, "cjin was told to stop: it ended 1 run and launched nothing more."),
        (2, "cjin was told to stop: it ended 2 runs and launched nothing more."),
    ] {
        let said = AtomicBool::new(false);
        assert_eq!(stop_line(&said, ended).as_deref(), Some(line), "{line}");
        assert_eq!(stop_line(&said, 0), None, "{line}");
    }
}
