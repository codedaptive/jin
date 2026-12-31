// codechi:test zut
use cjin_store::now_ms;

#[test]
fn next_time() {
    for (name, last, expected) in [
        ("no last time", None, None),
        ("past", Some(1), None),
        ("future", Some(9_000_000_000_000), Some(9_000_000_000_001)),
        ("largest", Some(i64::MAX), Some(i64::MAX)),
    ] {
        let before = now_ms();
        let time = super::next_time(last);
        match expected {
            Some(stamp) => assert_eq!(time, stamp, "{name}"),
            None => assert!((before..=now_ms()).contains(&time), "{name}: {time}"),
        }
    }
}
