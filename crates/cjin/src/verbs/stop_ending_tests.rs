// codechi:test zut
use super::stop_ending::stop_ending;

#[test]
fn stop_ending_says_repeat_once() {
    for (line, expected) in [
        (
            "Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved.",
            Some("Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved. Repeat the same command."),
        ),
        (
            "Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved. Repeat the same command.",
            Some("Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved. Repeat the same command."),
        ),
        ("stopped", Some("stopped Repeat the same command.")),
    ] {
        assert_eq!(stop_ending(line.into()).as_deref(), expected, "{line}");
    }
}
