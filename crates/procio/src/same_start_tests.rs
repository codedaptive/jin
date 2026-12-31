// codechi:test zut
use super::same_start;
use std::collections::HashMap;

#[test]
fn only_the_first_readable_start_matches() {
    let mut starts = HashMap::new();
    for (name, current, expected) in [
        ("first sight", Some(100), vec![7]),
        ("pid reused", Some(101), vec![]),
        ("start unreadable", None, vec![]),
        ("original start retained", Some(100), vec![7]),
    ] {
        let read = |pid| if pid == 7 { current } else { None };
        assert_eq!(same_start(&[7, 8], &mut starts, &read), expected, "{name}");
        assert_eq!(starts, HashMap::from([(7, 100)]), "{name}");
    }
}
