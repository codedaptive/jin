use crate::stop_line::stop_line;
use std::sync::atomic::AtomicBool;

#[test]
fn announces_the_count_only_once() {
    for (ended, count) in [(0, "0 runs"), (1, "1 run"), (2, "2 runs")] {
        let said = AtomicBool::new(false);
        assert_eq!(stop_line(&said, ended), Some(format!(
            "cjin was told to stop: it ended {count} and launched nothing more; what finished is saved."
        )));
        assert_eq!(stop_line(&said, 0), None, "{count}");
    }
}
