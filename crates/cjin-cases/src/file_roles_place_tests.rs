// codechi:test zut
use crate::{FileRole::{ProductWithTests, TestFile}, FileRoles};
use std::collections::BTreeMap;

#[test]
fn test_file_wins_per_file_in_either_order() {
    for (placements, expected) in [
        ([("a", TestFile), ("a", ProductWithTests)], BTreeMap::from([("a".into(), TestFile)])),
        ([("a", ProductWithTests), ("a", TestFile)], BTreeMap::from([("a".into(), TestFile)])),
        ([("a", TestFile), ("a", TestFile)], BTreeMap::from([("a".into(), TestFile)])),
        ([("a", ProductWithTests), ("a", ProductWithTests)], BTreeMap::from([("a".into(), ProductWithTests)])),
        ([("a", TestFile), ("b", ProductWithTests)], BTreeMap::from([("a".into(), TestFile), ("b".into(), ProductWithTests)])),
    ] {
        let mut roles = FileRoles::default();
        for (file, role) in placements {
            roles.place(file, role);
        }
        assert_eq!(roles.0, expected, "{placements:?}");
    }
}
