use super::stop_exit::stop_exit;

#[test]
fn a_signal_preserves_completion_and_failure() {
    for (code, stopped, expected) in [
        (0, false, 0), (1, false, 1), (3, false, 3), (4, false, 4), (5, false, 5),
        (0, true, 0), (1, true, 1), (3, true, 5), (4, true, 4), (5, true, 5),
    ] {
        assert_eq!(stop_exit(code, stopped), expected, "code={code} stopped={stopped}");
    }
}
