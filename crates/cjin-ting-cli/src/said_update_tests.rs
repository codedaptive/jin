// codechi:test zut
use crate::said_update::said_update;

#[test]
fn updates_the_last_judged_answer() {
    for (name, before, now, expected) in [
        ("no answer keeps the last", Some("a"), None, Some("a")),
        ("parts replace the last", Some("a"), Some(vec!["pendingChanges.added 1", "index.reindexRecommended true"]),
            Some("pendingChanges.added 1, index.reindexRecommended true")),
        ("empty parts clear the last", Some("a"), Some(vec![]), None),
    ] {
        let mut said = before.map(String::from);
        said_update(&mut said, now.map(|parts| parts.into_iter().map(String::from).collect()));
        assert_eq!(said, expected.map(String::from), "{name}");
    }
}
