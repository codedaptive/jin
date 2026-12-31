use super::duration;
use std::time::Duration;

#[test]
fn parses_durations() {
    for (text, expected) in [
        ("150s", Some(Duration::from_secs(150))),
        ("10m", Some(Duration::from_secs(600))),
        ("1h30m", Some(Duration::from_secs(5400))),
        ("45", Some(Duration::from_secs(45))),
        ("2h", Some(Duration::from_secs(7200))),
        ("0s", None),
        ("0", None),
        ("", None),
        ("5x", None),
        ("m", None),
        ("1.5m", None),
        ("10 m", None),
        ("99999999999999999999h", None),
        ("9999999999999999h", None),
    ] {
        assert_eq!(duration(text), expected, "duration {text:?}");
    }
}
