// codechi:test zut
use super::told_kept::told_kept;

#[test]
fn told_kept_uses_the_finished_state_not_the_run_count() {
    for (row, line, kept, expected) in [
        ("none ended, nothing finished", "Jin was told to stop; it ended 0 runs and launched nothing more.", None, "Jin was told to stop; it ended 0 runs and launched nothing more."),
        ("none ended, saved", "Jin was told to stop; it ended 0 runs and launched nothing more.", Some(true), "Jin was told to stop; it ended 0 runs and launched nothing more. What finished is saved."),
        ("none ended, not kept", "Jin was told to stop; it ended 0 runs and launched nothing more.", Some(false), "Jin was told to stop; it ended 0 runs and launched nothing more. What finished is not kept."),
        ("one ended, nothing finished", "Jin was told to stop; it ended 1 run and launched nothing more.", None, "Jin was told to stop; it ended 1 run and launched nothing more."),
        ("one ended, saved", "Jin was told to stop; it ended 1 run and launched nothing more.", Some(true), "Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved."),
        ("one ended, not kept", "Jin was told to stop; it ended 1 run and launched nothing more.", Some(false), "Jin was told to stop; it ended 1 run and launched nothing more. What finished is not kept."),
    ] {
        assert_eq!(told_kept(Some(line.into()), kept).as_deref(), Some(expected), "{row}");
    }
    assert_eq!(told_kept(None, Some(true)), None);
}
