// codechi:test zut
use crate::stopped_line::stopped_line;
use std::sync::atomic::AtomicBool;

#[test]
fn stopped_line_says_repeat_only_at_exit_five_and_only_once() {
    for (exit, line) in [
        (5, "Jin was told to stop; it ended 0 runs and launched nothing more. Repeat the same command."),
        (1, "Jin was told to stop; it ended 0 runs and launched nothing more."),
        (4, "Jin was told to stop; it ended 0 runs and launched nothing more."),
    ] {
        let said = AtomicBool::new(false);
        assert_eq!(stopped_line(&said, exit).as_deref(), Some(line), "exit {exit}");
        assert_eq!(stopped_line(&said, exit), None, "exit {exit}, second call");
    }
}
