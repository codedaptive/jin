use super::declaration_only;
use cjin_rows::{Row, CLAIM, NODE, STAT, UNCHECKED, WT};
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn keeps_only_changed_declarations_for_the_owner_and_covered_zones() {
    let own = BTreeMap::from([("old", true), ("moved", false)]);
    let codes = BTreeMap::from([("a", "current"), ("b", "current")]);
    let changes = BTreeMap::from([
        (("a", "all"), vec![("other", "old"), ("third", "old")]),
        (("a", "some"), vec![("other", "old"), ("product", "old")]),
        (("a", "own"), vec![("test", "old")]),
        (("b", "own"), vec![("test", "moved")]),
    ]);
    let declarations = BTreeMap::from([("test", true), ("other", false), ("third", true)]);
    let read = Row::new(WT, "test", "old");
    let claim = Row::new(CLAIM, "test", "old");
    let all = Row::new(NODE, "a", "all");
    let some = Row::new(NODE, "a", "some");
    let owner = Row::new(NODE, "a", "own");
    let moved = Row::new(NODE, "b", "own");
    for (label, rows, expected, own_calls, zone_calls) in [
        ("shared own hash", vec![read.clone(), claim.clone()], vec![read.clone(), claim], 1, 0),
        ("own moved", vec![Row::new(WT, "test", "moved")], vec![], 1, 0),
        ("own current", vec![Row::new(CLAIM, "test", "now")], vec![], 0, 0),
        ("unchecked", vec![Row::new(WT, "test", UNCHECKED)], vec![], 0, 0),
        ("unreadable", vec![Row::new(CLAIM, "test", "unreadable:1")], vec![], 0, 0),
        ("other file", vec![Row::new(WT, "other", "old")], vec![], 0, 0),
        ("all edits", vec![all.clone(), all.clone()], vec![all], 0, 1),
        ("missing edit", vec![some.clone(), some], vec![], 0, 1),
        ("no receipt", vec![Row::new(NODE, "a", "missing")], vec![], 0, 1),
        ("zone owner moved", vec![moved.clone()], vec![], 1, 1),
        ("shared owner", vec![owner.clone(), read.clone()], vec![owner.clone(), read], 1, 1),
        ("distinct zones", vec![owner.clone(), moved], vec![owner], 2, 2),
        ("current zone", vec![Row::new(NODE, "a", "current")], vec![], 0, 0),
        ("unknown zone", vec![Row::new(NODE, "z", "old")], vec![], 0, 0),
        ("unchecked zone", vec![Row::new(NODE, "a", UNCHECKED)], vec![], 0, 0),
        ("stat", vec![Row::new(STAT, "test", "old")], vec![], 0, 0),
    ] {
        let mut checks = 0;
        let mut lookups = 0;
        let kept = declaration_only(
            &rows, ("test", "now"),
            &mut |hash| {
                checks += 1;
                Ok(own[hash])
            },
            &|zone| codes.get(zone).map(|code| code.to_string()),
            &mut |zone, hash| {
                lookups += 1;
                Ok(changes.get(&(zone, hash)).into_iter().flatten()
                    .map(|&(file, then)| (file.into(), then.into(), "now".into())).collect())
            },
            &mut |files| Ok(files.into_iter().filter_map(|(file, _, _)| {
                declarations.get(file.as_str()).map(|&relevel| (file, relevel))
            }).collect()),
        ).unwrap();
        assert_eq!(kept, BTreeSet::from_iter(expected), "{label}");
        assert_eq!((checks, lookups), (own_calls, zone_calls), "{label}");
    }
}
