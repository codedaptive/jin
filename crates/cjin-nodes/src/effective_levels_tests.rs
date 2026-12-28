// codechi:test zut
use crate::{effective_levels, Tree};
use cjin_cases::ZoneConfig;

#[test]
fn places_by_declaration() {
    let zones = [ZoneConfig { name: "a".into(), paths: vec!["a".into()], shared: false }];
    let files = ["a/x.rs".into(), "b/y.rs".into()];
    let levels = ["zut", "zit", "rit"].map(String::from);
    let zone = Some("zone:a");
    for (row, count, level, place, expected) in [
        ("first in zone", 3, Some("zut"), zone, vec![("zone:a", "zut")]),
        ("second in zone", 3, Some("zit"), zone, vec![("zone:a", "zit")]),
        ("top in zone", 3, Some("rit"), zone, vec![("repo", "rit")]),
        ("top outside", 3, Some("rit"), None, vec![("repo", "rit")]),
        ("zone outside", 3, Some("zut"), None, vec![("repo", "rit")]),
        ("outside without top", 2, Some("zut"), None, vec![]),
        ("undeclared in zone", 3, None, zone, vec![("zone:a", "zut"), ("repo", "rit")]),
        ("undeclared outside", 3, None, None, vec![("repo", "rit")]),
        ("unlisted in zone", 3, Some("other"), zone, vec![("zone:a", "zut"), ("repo", "rit")]),
    ] {
        let tree = Tree::build(&levels[..count], &zones, &files);
        let places = effective_levels(&tree, level, place);
        assert_eq!(places.iter().map(|(n, l)| (n.as_str(), l.as_str())).collect::<Vec<_>>(), expected, "{row}");
    }
}
