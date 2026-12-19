use super::exit4_message::exit4_message;

#[test]
fn fault_line_comes_last() {
    for (first, stop, expected) in [
        (Some("detail"), Some("stopped"), "detail\nstopped\ntool fault: git; slower path: retry"),
        (None, Some("stopped"), "stopped\ntool fault: git; slower path: retry"),
        (Some("detail"), None, "detail\ntool fault: git; slower path: retry"),
    ] {
        assert_eq!(exit4_message(first.map(String::from), stop.map(String::from),
            "tool fault: git; slower path: retry".into()), expected, "{first:?} {stop:?}");
    }
}
