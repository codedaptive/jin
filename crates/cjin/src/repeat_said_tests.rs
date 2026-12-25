// codechi:test zut
#[test]
fn repeat_said_ends_the_stop_line_with_the_repeat_sentence() {
    assert_eq!(
        super::repeat_said("cjin was told to stop: it ended 1 run and launched nothing more."),
        "cjin was told to stop: it ended 1 run and launched nothing more. Repeat the same command.",
    );
}
