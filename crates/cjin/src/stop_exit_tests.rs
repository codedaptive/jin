use super::stop_exit::stop_exit;

#[test]
fn a_signal_preserves_only_prior_stops_and_faults() {
    for (code, stopped, error, expected) in [
        (0, false, "", 0),
        (1, false, "", 1),
        (3, false, "", 3),
        (4, false, "Jin was told to stop", 4),
        (5, false, "", 5),
        (0, true, "", 5),
        (1, true, "", 1),
        (1, true, "Jin was told to stop", 5),
        (3, true, "", 5),
        (4, true, "", 4),
        (4, true, "ccting checkpoint --json was ended because Jin was told to stop, with every process it started", 5),
        (5, true, "", 5),
    ] {
        assert_eq!(stop_exit(code, stopped, error), expected, "code={code} stopped={stopped} error={error}");
    }
}
