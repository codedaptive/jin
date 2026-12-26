// codechi:test zut
use crate::repeat_said::repeat_said;

#[test]
fn repeat_said_ends_the_line_with_the_repeat_sentence() {
    for (line, expected) in [
        ("Jin was told to stop; it ended 0 runs and launched nothing more.",
            "Jin was told to stop; it ended 0 runs and launched nothing more. Repeat the same command."),
        ("Jin was told to stop; it ended 1 run and launched nothing more.",
            "Jin was told to stop; it ended 1 run and launched nothing more. Repeat the same command."),
        ("Jin was told to stop; it ended 2 runs and launched nothing more.",
            "Jin was told to stop; it ended 2 runs and launched nothing more. Repeat the same command."),
    ] {
        assert_eq!(repeat_said(line), expected);
    }
}
