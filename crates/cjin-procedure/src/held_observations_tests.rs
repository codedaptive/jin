// codechi:test zut
use super::*;
use cjin_store::{Observation, Unusable};

#[test]
fn held_observations_by_store_state() {
    let key = ("one".to_string(), "a".to_string());
    let rows = vec![Observation { id: "1".into(), outcome: "pass".into(), cjin: None }];
    let read = HashMap::from([(key.clone(), rows.clone())]);
    let entry = (key, Observed::Read(rows));
    let cases = [
        ("read", Ok(HashMap::from([entry.clone()])), Ok(Held { read: read.clone(), ..Held::default() })),
        ("missing key", Ok(HashMap::from([
            entry,
            (("two".into(), "b".into()), Observed::Missing("damaged".into())),
            (("two".into(), "c".into()), Observed::Missing("broken".into())),
        ])), Ok(Held { read, missing: [("two".into(), "broken".into())].into() })),
        ("unreadable keys", Ok(HashMap::from([(("two".into(), "".into()), Observed::Missing("key".into()))])),
            Ok(Held { missing: [("two".into(), "key".into())].into(), ..Held::default() })),
        ("unusable", Err(Unusable::new("deadline").to_string()), Ok(Held::default())),
        ("untagged", Err("other".into()), Ok(Held::default())),
    ];
    for (label, input, expected) in cases {
        assert_eq!(held_observations(input), expected, "{label}");
    }
}
