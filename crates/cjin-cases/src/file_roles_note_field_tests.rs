// codechi:test zut
use crate::{FileRole::{ProductWithTests, TestFile}, FileRoles};
use std::collections::BTreeMap;

#[test]
fn roles_round_trip_in_one_note_field() {
    for roles in [
        FileRoles::default(),
        FileRoles(BTreeMap::from([("tests/t.rs".into(), TestFile)])),
        FileRoles(BTreeMap::from([("src/lib.rs".into(), ProductWithTests)])),
        FileRoles(BTreeMap::from([("a".into(), TestFile), ("b".into(), ProductWithTests), ("c".into(), TestFile)])),
        FileRoles(BTreeMap::from([("a\tb\nc\\d\"é.rs".into(), TestFile)])),
    ] {
        let field = roles.note_field();
        assert!(!field.contains(['\t', '\n']), "{field:?}");
        assert_eq!(FileRoles::from_note_field(&field), Some(roles), "{field:?}");
    }
}
