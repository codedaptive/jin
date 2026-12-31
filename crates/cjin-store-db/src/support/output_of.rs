use crate::calls::readable_call::TypedRow;
use ccsrv_db::persistence_kit::StorageRow;
use std::collections::HashMap;

pub(crate) fn output_of<'a>(row: &StorageRow, outputs: &'a HashMap<i64, StorageRow>) -> Option<&'a StorageRow> {
    outputs.get(&row.int_in("serial", "serial").ok()?)
}

#[cfg(test)]
#[path = "output_of_tests.rs"]
mod tests;
