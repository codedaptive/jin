// codechi:test zut
use super::env_rewrite_notice;
use crate::support::predicates::Values;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Blob, Null, Text}};

const LEFT: &str = "it is left as it is.";
const REPLACED: &str = "its value is replaced by its digest.";

fn row(columns: &[(&str, &str)], unreadable: &[&str]) -> StorageRow {
    let text = columns.iter().map(|(column, value)| (column.to_string(), Text(value.to_string())));
    let blobs = unreadable.iter().map(|column| (column.to_string(), Blob(b"abc".to_vec())));
    StorageRow::new(text.chain(blobs).collect::<Values>())
}

fn line(name: &str, reason: &str, meaning: &str) -> String {
    format!("{name}: a stored record cannot be read ({reason}); {meaning}")
}

#[test]
fn a_readable_variable_is_named_alone_and_only_when_its_value_is_reported() {
    for (table, column) in [
        ("groups", "member"),
        ("inventory_rows", "name"),
        ("registration_rows", "name"),
        ("paths", "name"),
        ("input_rows", "name"),
        ("row_hashes", "name"),
        ("receipt_caller_env", "name"),
    ] {
        let owners = [("name", "owner"), ("source", "owner"), ("test", "owner"), ("receipt", "owner")];
        let row = row(&[&owners[..], &[(column, "VARIABLE")]].concat(), &[]);
        let identity = vec![Some(Text("owner".into())), None];
        let notice = env_rewrite_notice(table, &row, identity, Some((LEFT, "its value cannot be read"))).unwrap();
        let key = [Some(Text("stored".into())), Some(Text(table.into())), Some(Text("owner".into())), None];
        assert_eq!(notice.key, key, "{table}");
        assert_eq!(notice.unread.to_string(), line("VARIABLE", "its value cannot be read", LEFT), "{table}");
        assert!(env_rewrite_notice(table, &row, vec![], None).is_none(), "{table}");
    }
}

#[test]
fn an_unreadable_name_is_named_once_under_its_owner() {
    let collective = "the store's environment values";
    for (label, table, row, owner) in [
        ("a group", "groups", row(&[("name", "group-owner")], &["member"]), "group-owner"),
        ("a listing", "inventory_rows", row(&[("source", "cargo:root")], &["name"]), "the cargo listing of root"),
        ("a registration", "registration_rows", row(&[("test", "a::test")], &["name"]), "a::test"),
        ("a path", "paths", row(&[("test", "a::test")], &["name"]), "a::test"),
        ("a receipt", "receipt_caller_env", row(&[("receipt", "r1")], &["name"]), "r1"),
        ("an input row", "input_rows", row(&[], &["name"]), collective),
        ("a row hash", "row_hashes", row(&[], &["name"]), collective),
        ("an unreadable group", "groups", row(&[], &["name", "member"]), collective),
        ("a missing name", "paths", row(&[("test", "a::test")], &[]), "a::test"),
        ("a null name", "paths", StorageRow::new(Values::from([("name".to_string(), Null)])), collective),
    ] {
        for (value, meaning) in [
            (None, LEFT),
            (Some((LEFT, "its value cannot be read")), LEFT),
            (Some((REPLACED, "its value is not text")), REPLACED),
        ] {
            let notice = env_rewrite_notice(table, &row, vec![Some(Text("id".into()))], value).unwrap();
            let key = [Some(Text("stored".into())), Some(Text(table.into())), Some(Text("id".into()))];
            assert_eq!(notice.key, key, "{label}");
            assert_eq!(notice.unread.to_string(), line(owner, "its name cannot be read", meaning), "{label}");
        }
    }
}
