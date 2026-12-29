// codechi:test zut
use super::env_rewrite_notice;
use crate::support::predicates::Values;
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StorageError, StoragePredicate, StorageResult};
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Blob, Int, Text}};
use cjin_store::UnreadKind::StoredRecord;

const LEFT: &str = "it is left as it is.";
const REPLACED: &str = "its value is replaced by its digest.";
const NORMALIZED: &str = "its absent value is normalized to unset.";
const COLLECTIVE: &str = "the store's environment values";
const EMPTY: NoRows = NoRows { refuses: false };
const REFUSING: NoRows = NoRows { refuses: true };

struct NoRows {
    refuses: bool,
}

impl RowStore for NoRows {
    fn query(
        &self, _: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        if self.refuses {
            return Err(StorageError::BackendError { underlying: "query refused".into() });
        }
        Ok(Vec::new())
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

fn row(columns: &[(&str, &str)], unreadable: &[&str]) -> StorageRow {
    let text = columns.iter().map(|(column, value)| (column.to_string(), Text(value.to_string())));
    let blobs = unreadable.iter().map(|column| (column.to_string(), Blob(b"abc".to_vec())));
    let position = ("position".to_string(), Int(7));
    StorageRow::new(text.chain(blobs).chain([position]).collect::<Values>())
}

#[test]
fn a_readable_variable_is_named_alone_and_only_when_its_value_is_reported() {
    for (table, column) in [
        ("groups", "member"),
        ("inventory_rows", "name"),
        ("registration_rows", "name"),
        ("paths", "name"),
        ("receipt_caller_env", "name"),
    ] {
        let owners = [("name", "owner"), ("source", "owner"), ("test", "owner"), ("receipt", "owner")];
        let row = row(&[&owners[..], &[(column, "VARIABLE")]].concat(), &[]);
        for (meaning, reason) in [(LEFT, "its value cannot be read"), (REPLACED, "its value is not text")] {
            let identity = vec![Some(Text("owner".into())), None];
            let notice = env_rewrite_notice(&REFUSING, table, &row, identity, meaning, Some(reason)).unwrap().unwrap();
            let key = [Some(Text("stored".into())), Some(Text(table.into())), Some(Text("owner".into())), None];
            assert_eq!(notice.key, key, "{table}");
            assert_eq!(notice.unread.kind, StoredRecord { meaning }, "{table}");
            assert_eq!(notice.unread.name, "VARIABLE", "{table}");
            assert_eq!(notice.unread.reason, reason, "{table}");
        }
        let silent = env_rewrite_notice(&REFUSING, table, &row, vec![], LEFT, None).unwrap();
        assert!(silent.is_none(), "{table}");
    }
}

#[test]
fn a_row_with_no_owner_column_carries_its_variable_in_a_one_line_reason() {
    for (table, variable, expected) in [
        ("input_rows", "VARIABLE", "VARIABLE: its value cannot be read"),
        ("row_hashes", "VAR\nIABLE", "VAR\\nIABLE: its value cannot be read"),
        ("input_rows", "Z; A", "Z\\u{3b} A: its value cannot be read"),
    ] {
        let row = row(&[("kind", "env"), ("name", variable), ("hash", "abc")], &[]);
        let reason = Some("its value cannot be read");
        let notice = env_rewrite_notice(&EMPTY, table, &row, vec![], LEFT, reason).unwrap().unwrap();
        assert_eq!(notice.unread.kind, StoredRecord { meaning: LEFT }, "{table}");
        assert_eq!(notice.unread.name, COLLECTIVE, "{table}");
        assert_eq!(notice.unread.reason, expected, "{table}");
    }
}

#[test]
fn an_absent_value_in_a_row_with_no_owner_column_names_the_variable_alone() {
    for (table, variable, expected) in [
        ("input_rows", "VARIABLE", "VARIABLE"),
        ("row_hashes", "VAR\nIABLE", "VAR\\nIABLE"),
        ("input_rows", "Z; A", "Z\\u{3b} A"),
    ] {
        let row = row(&[("kind", "env"), ("name", variable), ("hash", "-")], &[]);
        let notice = env_rewrite_notice(&EMPTY, table, &row, vec![], NORMALIZED, None).unwrap().unwrap();
        assert_eq!(notice.unread.kind, StoredRecord { meaning: NORMALIZED }, "{table}");
        assert_eq!(notice.unread.name, COLLECTIVE, "{table}");
        assert_eq!(notice.unread.reason, expected, "{table}");
    }
}

#[test]
fn a_normalized_value_names_the_escaped_variable_under_its_column_owner() {
    for (table, column, owner, variable, expected) in [
        ("groups", "name", "group-owner", "member", "group-owner"),
        ("inventory_rows", "source", "cargo:root", "name", "the cargo listing of root"),
        ("registration_rows", "test", "registered", "name", "registered"),
        ("paths", "test", "path-owner", "name", "path-owner"),
    ] {
        let row = row(&[(column, owner), (variable, "A; B\nC")], &[]);
        let notice = env_rewrite_notice(&REFUSING, table, &row, vec![], NORMALIZED, None).unwrap().unwrap();
        assert_eq!(notice.unread.kind, StoredRecord { meaning: NORMALIZED }, "{table}");
        assert_eq!(notice.unread.name, expected, "{table}");
        assert_eq!(notice.unread.reason, "A\\u{3b} B\\nC", "{table}");
    }
}

#[test]
fn an_unreadable_name_is_named_once_under_its_owner_with_every_reason() {
    for (label, table, row, owner) in [
        ("a group", "groups", row(&[("name", "group-owner")], &["member"]), "group-owner"),
        ("a listing", "inventory_rows", row(&[("source", "cargo:root")], &["name"]), "the cargo listing of root"),
        ("a registration", "registration_rows", row(&[("test", "a::test")], &["name"]), "a::test"),
        ("a path", "paths", row(&[("test", "a::test")], &["name"]), "a::test"),
        ("a receipt", "receipt_caller_env", row(&[("receipt", "r1")], &["name"]), "r1"),
        ("an unreadable group", "groups", row(&[], &["name", "member"]), COLLECTIVE),
    ] {
        for (meaning, value_reason, expected) in [
            (LEFT, None, "its name cannot be read"),
            (NORMALIZED, None, "its name cannot be read"),
            (LEFT, Some("its value cannot be read"), "its name cannot be read; its value cannot be read"),
        ] {
            let identity = vec![Some(Text("id".into()))];
            let notice = env_rewrite_notice(&REFUSING, table, &row, identity, meaning, value_reason).unwrap().unwrap();
            let key = [Some(Text("stored".into())), Some(Text(table.into())), Some(Text("id".into()))];
            assert_eq!(notice.key, key, "{label}");
            assert_eq!(notice.unread.kind, StoredRecord { meaning }, "{label}");
            assert_eq!(notice.unread.name, owner, "{label}");
            assert_eq!(notice.unread.reason, expected, "{label}");
        }
    }
}
