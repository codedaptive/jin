// codechi:test zut
use crate::told_not_kept_line;

#[test]
fn told_not_kept_line_counts_ended_runs_before_the_loss() {
    for (ended, expected) in [
        (0, "Jin was told to stop; it ended 0 runs and launched nothing more. What finished is not kept."),
        (1, "Jin was told to stop; it ended 1 run and launched nothing more. What finished is not kept."),
        (12, "Jin was told to stop; it ended 12 runs and launched nothing more. What finished is not kept."),
    ] {
        assert_eq!(told_not_kept_line(ended), expected, "{ended}");
    }
}
