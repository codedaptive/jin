// codechi:test zut
use crate::{FileRole::{ProductWithTests, TestFile}, FileRoles};
use std::collections::BTreeMap;

#[test]
fn reads_named_roles_and_rejects_invalid_fields() {
    let roles = FileRoles(BTreeMap::from([("a/tests/t.rs".into(), TestFile), ("src/lib.rs".into(), ProductWithTests)]));
    for (field, expected) in [
        (r#"{"a/tests/t.rs":"TestFile","src/lib.rs":"ProductWithTests"}"#, Some(roles)),
        ("", None),
        ("garbage", None),
        (r#"{"a":"Unknown"}"#, None),
        ("[]", None),
    ] {
        assert_eq!(FileRoles::from_note_field(field), expected, "{field:?}");
    }
}
