// codechi:test zut
use crate::told_line::told_line;

#[test]
fn told_line_counts_the_runs_ended_then_gives_the_reason() {
    for (reason, ended, expected) in [
        ("told", 1, "Jin was told to stop; 1 run ended. Run the same command again to do the work. told"),
        ("told", 3, "Jin was told to stop; 3 runs ended. Run the same command again to do the work. told"),
        ("git status was ended.", 0, "Jin was told to stop; 0 runs ended. Run the same command again to do the work. git status was ended."),
    ] {
        assert_eq!(told_line(reason, ended), expected);
    }
}
