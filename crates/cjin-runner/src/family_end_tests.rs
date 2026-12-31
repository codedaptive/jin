use super::still_same;
use std::collections::BTreeMap;

#[test]
fn still_same_requires_the_recorded_start() {
    let seen = BTreeMap::from([(20, 200)]);
    for (name, current, expected) in [
        ("matching", Some(200), vec![20]),
        ("reused", Some(201), vec![]),
        ("unreadable", None, vec![]),
    ] {
        let actual = still_same(&seen, &|pid| if pid == 20 { current } else { None }).collect::<Vec<_>>();
        assert_eq!(actual, expected, "{name}");
    }
}
