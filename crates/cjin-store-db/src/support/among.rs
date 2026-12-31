use ccsrv_db::persistence_kit::{Column, StoragePredicate, TypedValue};

pub(crate) fn among(table: &str, column: &str, texts: &[&str]) -> StoragePredicate {
    StoragePredicate::In(Column::new(table, column), texts.iter().map(|t| TypedValue::Text(t.to_string())).collect())
}
