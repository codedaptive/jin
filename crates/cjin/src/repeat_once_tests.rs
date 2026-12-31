use crate::repeat_once::repeat_once;

#[test]
fn repeat_once_says_the_sentence_only_when_missing() {
    for (line, expected) in [
        ("stopped", Some("stopped Repeat the same command.")),
        ("x Repeat the same command.", None),
        ("Repeat the same command.", None),
        ("", Some(" Repeat the same command.")),
        ("x Repeat the same command. y", Some("x Repeat the same command. y Repeat the same command.")),
    ] {
        assert_eq!(repeat_once(line).as_deref(), expected, "line: {line:?}");
    }
}
