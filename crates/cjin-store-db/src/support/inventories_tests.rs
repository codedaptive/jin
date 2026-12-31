// codechi:test zut
use super::listings;
use crate::support::predicates::values;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Null, Text}};
use cjin_rows::Row;

fn listing(key: &str, tests: &str) -> StorageRow {
    StorageRow::new(values(&[("key", key), ("tests", tests)], &[]))
}

#[test]
fn listings_keep_readable_encodings_and_name_undecodable_tests_by_key() {
    for malformed in ["", "not json", "[[],[]]", "[[],[],null,3]"] {
        let inventory = vec![
            listing("bad", malformed),
            listing("", r#"[["test"],["skip"],{"test":"feature"}]"#),
            listing("failed", r#"[[],[],null,"build failed"]"#),
        ];
        let (found, unread) = listings("py:a", inventory, vec![]);
        assert_eq!(found.len(), 2, "{malformed}");
        assert_eq!(found[""].tests, ["test"]);
        assert_eq!(found[""].ignored, ["skip"]);
        assert_eq!(found[""].needs_features, Some([("test".into(), "feature".into())].into()));
        assert_eq!(found["failed"].failure.as_deref(), Some("build failed"));
        assert_eq!(unread.len(), 1, "{malformed}");
        assert_eq!(unread[0].unread.reason, "its tests cannot be decoded");
        assert_eq!(unread[0].key, ["stored", "inventory", "py:a", "bad"].map(|s| Some(Text(s.into()))));
    }
}

#[test]
fn listings_never_attach_keyless_damage_to_an_empty_text_key() {
    let keyless = || StorageRow::new(values(&[("tests", "[[],[],null]")], &[]));
    let (found, unread) = listings("src", vec![keyless(), listing("", "[[],[],null]")], vec![]);
    assert!(found.contains_key(""));
    assert_eq!(unread.len(), 1);
    assert_eq!(unread[0].key.last(), Some(&None));
    let (found, unread) = listings("src", vec![listing("", "[[],[],null]")], vec![keyless()]);
    assert!(found.is_empty());
    assert_eq!(unread.len(), 1);
    assert_eq!(unread[0].key.last(), Some(&None));
}

#[test]
fn listings_discard_partial_rows_even_with_readable_rows_on_both_sides() {
    for column in ["kind", "name", "hash"] {
        let inventory = vec![listing("a", "[[],[],null]"), listing("b", "[[],[],null]")];
        let member = |key, name| values(&[("key", key), ("kind", "wt"), ("name", name), ("hash", "")], &[]);
        let mut damaged = member("a", "middle");
        damaged.insert(column.into(), Null);
        let rows = [member("a", "first"), damaged, member("a", "last"), member("b", "file")];
        let (found, unread) = listings("src", inventory, rows.into_iter().map(StorageRow::new).collect());
        assert!(!found.contains_key("a"), "{column}");
        assert_eq!(found["b"].rows, [Row::new("wt", "file", "")]);
        assert_eq!(unread.len(), 1, "{column}");
        assert_eq!(unread[0].key, ["stored", "inventory", "src", "a"].map(|s| Some(Text(s.into()))));
    }
}
