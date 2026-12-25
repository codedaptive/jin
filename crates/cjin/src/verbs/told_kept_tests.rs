// codechi:test zut
use super::told_kept::told_kept;

#[test]
fn a_told_line_says_whether_what_finished_is_kept_only_when_a_run_ended() {
    let told = "cjin was told to stop: it ended 1 run and launched nothing more.";
    let none = "cjin was told to stop: it ended 0 runs and launched nothing more.";
    for (row, line, ended, kept, expected) in [
        ("ended 0, kept", Some(none), 0, true, Some(none)),
        ("ended 0, not kept", Some(none), 0, false, Some(none)),
        ("ended 1, kept", Some(told), 1, true,
            Some("cjin was told to stop: it ended 1 run and launched nothing more. What finished is saved.")),
        ("ended 1, not kept", Some(told), 1, false,
            Some("cjin was told to stop: it ended 1 run and launched nothing more. What finished is not kept.")),
        ("no line", None, 1, true, None),
    ] {
        assert_eq!(told_kept(line.map(str::to_owned), ended, kept).as_deref(), expected, "{row}");
    }
}
