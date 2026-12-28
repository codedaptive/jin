use super::before_ending;

#[test]
fn inserts_once_before_the_first_ending_element() {
    for (case, input, expected) in [
        ("no ending", vec!["note"], vec!["note", "log"]),
        ("told", vec!["note", "Jin was told to stop; done"], vec!["note", "log", "Jin was told to stop; done"]),
        ("multiline", vec!["note\ncjin: usage"], vec!["log", "note\ncjin: usage"]),
        ("bound", vec!["the bound passed..."], vec!["log", "the bound passed..."]),
        ("first", vec!["the bound passed", "cjin: end"], vec!["log", "the bound passed", "cjin: end"]),
        ("present", vec!["log", "note", "cjin: end"], vec!["log", "note", "cjin: end"]),
    ] {
        let mut lines = input.into_iter().map(str::to_owned).collect();
        before_ending(&mut lines, "log".to_owned());
        assert_eq!(lines, expected, "{case}");
    }
}
