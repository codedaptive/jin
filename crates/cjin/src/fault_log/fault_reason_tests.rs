use super::fault_reason;

#[test]
fn fault_reason_rows() {
    for (message, expected) in [
        ("details\ntool fault: no-ting; slower path: sync\n", Some("no-ting")),
        ("tool fault: git; slower path: retry", Some("git")),
        ("tool fault: usage; slower path: help\nmore", None),
        ("tool fault: usage", None),
        ("a finding", None),
    ] {
        assert_eq!(fault_reason(message).as_deref(), expected, "{message}");
    }
}
