use super::stop_exit::stop_exit;

#[test]
fn a_signal_preserves_only_prior_stops_and_faults() {
    for (code, stopped, expected) in [
        (0, false, 0), (1, false, 1), (4, false, 4), (5, false, 5),
        (0, true, 5), (1, true, 1), (4, true, 4), (5, true, 5),
    ] {
        assert_eq!(stop_exit(code, stopped), expected, "code={code} stopped={stopped}");
    }
}
