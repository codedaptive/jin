use crate::stop_exit::stop_exit;

#[test]
fn stop_preserves_findings_and_faults() {
    for (code, expected) in [(0, 5), (1, 1), (3, 5), (4, 4), (5, 5)] {
        assert_eq!(stop_exit(code, true), expected, "stopped {code}");
        assert_eq!(stop_exit(code, false), code, "finished {code}");
    }
}
