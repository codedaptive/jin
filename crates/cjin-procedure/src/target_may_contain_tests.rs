// codechi:test zut
use super::may_contain;

#[test]
fn may_contain_keeps_a_file_only_a_stop_left_unanswered() {
    for (label, answer, stopped, inside, expected) in [
        ("no answer after a stop, outside the folder", None, true, false, true),
        ("no answer after a stop, inside the folder", None, true, true, true),
        ("no answer and no stop, outside the folder", None, false, false, false),
        ("no answer and no stop, inside the folder", None, false, true, true),
        ("built from it, outside the folder", Some(true), false, false, true),
        ("not built from it, inside the folder", Some(false), false, true, false),
        ("not built from it, answered after a stop", Some(false), true, true, false),
    ] {
        assert_eq!(may_contain(answer, stopped, inside), expected, "{label}");
    }
}
