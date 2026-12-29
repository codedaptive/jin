// codechi:test zut
use crate::stopped_line::stopped_line;
use std::sync::atomic::AtomicBool;

#[test]
fn stopped_line_says_what_finished_independently_of_runs_ended() {
    for (row, exit, ended, kept, line) in [
        ("nothing finished, one ended", 5, 1, None, "Jin was told to stop; it ended 1 run and launched nothing more. Repeat the same command."),
        ("saved, none ended", 5, 0, Some(true), "Jin was told to stop; it ended 0 runs and launched nothing more. What finished is saved. Repeat the same command."),
        ("not kept, none ended", 5, 0, Some(false), "Jin was told to stop; it ended 0 runs and launched nothing more. What finished is not kept. Repeat the same command."),
        ("saved, one ended", 1, 1, Some(true), "Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved."),
        ("not kept, one ended", 4, 1, Some(false), "Jin was told to stop; it ended 1 run and launched nothing more. What finished is not kept."),
        ("nothing finished, none ended", 1, 0, None, "Jin was told to stop; it ended 0 runs and launched nothing more."),
    ] {
        let said = AtomicBool::new(false);
        assert_eq!(stopped_line(&said, exit, ended, kept).as_deref(), Some(line), "{row}");
        assert_eq!(stopped_line(&said, exit, ended, kept), None, "{row}, second call");
    }
}
