// codechi:test zut
use super::held_readers_of::held_readers_of;
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn held_readers_of_keeps_the_first_reachable_reader() {
    let edges = [BTreeSet::new(), BTreeSet::from([0]), BTreeSet::new()];
    let seen = [
        BTreeMap::from([("shared".into(), "dep".into()), ("local".into(), "dep".into())]),
        BTreeMap::from([("shared".into(), "app".into())]),
        BTreeMap::from([("unrelated".into(), "other".into())]),
    ];
    let readers = held_readers_of(1, &edges, &seen);
    for (file, expected) in [("shared", Some("app")), ("local", Some("dep")), ("unrelated", None)] {
        assert_eq!(readers.get(file).map(String::as_str), expected, "{file}");
    }
}
