// codechi:test zut
use crate::told_stop_line::told_stop_line;

#[test]
fn told_stop_line_counts_the_runs_it_ended() {
    for (ended, expected) in [
        (0, "Jin was told to stop; it ended 0 runs and launched nothing more."),
        (1, "Jin was told to stop; it ended 1 run and launched nothing more."),
        (2, "Jin was told to stop; it ended 2 runs and launched nothing more."),
    ] {
        assert_eq!(told_stop_line(ended), expected, "{ended}");
    }
}
