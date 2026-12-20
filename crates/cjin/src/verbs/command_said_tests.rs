use super::command_said::command_said;

#[test]
fn exit_ranking_command_said_formats_stop_and_repeat() {
    for (exit, message, stop, expected) in [
        (5, "x was stopped", Some("Jin was told to stop; it ended 1 run."), "cjin: x was stopped\nJin was told to stop; it ended 1 run. Repeat the same command."),
        (5, "x was stopped", None, "cjin: x was stopped\nRepeat the same command."),
        (4, "x was stopped", Some("Jin was told to stop; it ended 1 run."), "Jin was told to stop; it ended 1 run.\ncjin: x was stopped"),
        (4, "x was stopped", None, "cjin: x was stopped"),
    ] {
        assert_eq!(command_said(exit, message, stop), expected, "exit={exit}, stop={stop:?}");
    }
}
