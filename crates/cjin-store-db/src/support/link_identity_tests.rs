// codechi:test zut
use super::link_identity;
use crate::calls::unmet::MISSING;
use crate::support::predicates::values;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue};
use cjin_store::UnreadKind;

fn link(scope: &str, damaged: &[&str]) -> StorageRow {
    let mut row = values(&[("scope", scope), ("owner", "t"), ("key", "k"), ("digest", "d")], &[]);
    for column in damaged {
        row.insert((*column).into(), TypedValue::Blob(vec![0xff]));
    }
    StorageRow::new(row)
}

#[test]
fn a_readable_link_keeps_its_identity_and_digest() {
    let (scope, owner, key, digest, unread) = link_identity(&link("test", &[])).unwrap();

    assert_eq!(
        (scope.as_deref(), owner.as_deref(), key.as_deref(), digest.as_deref()),
        (Some("test"), Some("t"), Some("k"), Some("d")),
    );
    assert!(unread.is_empty());
}

#[test]
fn a_damaged_link_is_missing_and_named_with_its_test_when_one_can_be_told() {
    let (test, t, k) = (Some("test"), Some("t"), Some("k"));
    for (damaged, expected, expected_digest, name, reason) in [
        (&["digest"][..], (test, t, k), None, "t", "its digest cannot be read"),
        (&["scope"][..], (None, t, k), Some("d"), "the store's input links", "its scope cannot be read"),
        (&["key"][..], (test, t, None), Some("d"), "t", "its key cannot be read"),
        (&["scope", "key"][..], (None, t, None), Some("d"), "the store's input links", "its scope cannot be read; its key cannot be read"),
    ] {
        let row = link("test", damaged);
        let (scope, owner, key, digest, unread) = link_identity(&row).unwrap();

        assert_eq!((scope.as_deref(), owner.as_deref(), key.as_deref()), expected, "{damaged:?}");
        assert_eq!(digest.as_deref(), expected_digest, "{damaged:?}");
        assert_eq!(unread.len(), 1, "{damaged:?}");
        assert_eq!((unread[0].unread.name.as_str(), unread[0].unread.reason.as_str()), (name, reason), "{damaged:?}");
        let prefix = if expected.0.is_none() { "stored" } else { "inputs" };
        let mut identity = vec![Some(TypedValue::Text(prefix.into())), Some(TypedValue::Text("input_links".into()))];
        identity.extend(["scope", "owner", "key"].map(|c| row.get(c).cloned()));
        assert_eq!(unread[0].key, identity, "{damaged:?}");
    }
}

#[test]
fn a_link_with_no_test_to_tell_is_named_as_the_stores() {
    for (scope, damaged, reason) in [
        ("test", &["owner"][..], "its owner cannot be read"),
        ("group", &["owner"][..], "its owner cannot be read"),
        ("test", &["scope", "owner"][..], "its scope cannot be read; its owner cannot be read"),
    ] {
        let row = link(scope, damaged);
        let (_, owner, _, digest, unread) = link_identity(&row).unwrap();

        assert_eq!((owner.as_deref(), digest.as_deref()), (None, Some("d")), "{scope}");
        assert_eq!(unread.len(), 1, "{scope}");
        assert_eq!(unread[0].unread.name, "the store's input links", "{scope}");
        assert_eq!(unread[0].unread.reason, reason, "{scope}");
        assert!(
            matches!(&unread[0].unread.kind, UnreadKind::StoredRecord { meaning } if *meaning == MISSING),
            "{scope}",
        );
        assert_eq!(unread[0].key[0], Some(TypedValue::Text("stored".into())), "{scope}");
    }
}
