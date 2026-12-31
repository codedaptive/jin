// codechi:test zut
#[cfg(unix)]
#[test]
fn names_known_signals_and_numbers_the_rest() {
    for (number, expected) in [
        (libc::SIGKILL, "SIGKILL"),
        (libc::SIGTERM, "SIGTERM"),
        (libc::SIGABRT, "SIGABRT"),
        (64, "64"),
    ] {
        assert_eq!(crate::signal_name(number), expected, "{number}");
    }
}
