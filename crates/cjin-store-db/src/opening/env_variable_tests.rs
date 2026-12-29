// codechi:test zut
use super::env_variable;
use crate::support::predicates::Values;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Blob, Null, Text}};

#[test]
fn a_group_names_its_member_and_every_other_table_its_name() {
    let columns = [("name".to_string(), Text("NAME".into())), ("member".to_string(), Text("MEMBER".into()))];
    let row = StorageRow::new(Values::from(columns));
    for (table, variable) in [
        ("groups", "MEMBER"),
        ("inventory_rows", "NAME"),
        ("registration_rows", "NAME"),
        ("paths", "NAME"),
        ("input_rows", "NAME"),
        ("row_hashes", "NAME"),
        ("receipt_caller_env", "NAME"),
    ] {
        assert_eq!(env_variable(table, &row), Some(variable), "{table}");
    }
}

#[test]
fn a_name_that_is_not_text_names_no_variable() {
    for (label, cell) in [("a blob", Some(Blob(b"abc".to_vec()))), ("a null", Some(Null)), ("no name", None)] {
        let row = StorageRow::new(cell.into_iter().map(|cell| ("name".to_string(), cell)).collect::<Values>());
        assert_eq!(env_variable("paths", &row), None, "{label}");
    }
}
