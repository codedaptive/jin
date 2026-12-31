use ccsrv_db::persistence_kit::{Column, StoragePredicate, TypedValue};

pub(crate) fn among_ints(table: &str, column: &str, ints: &[i64]) -> StoragePredicate {
    StoragePredicate::In(Column::new(table, column), ints.iter().map(|i| TypedValue::Int(*i)).collect())
}
