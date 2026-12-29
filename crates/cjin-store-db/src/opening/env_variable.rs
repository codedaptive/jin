use ccsrv_db::persistence_kit::{StorageRow, TypedValue::Text};

pub(super) fn env_variable<'a>(table: &str, row: &'a StorageRow) -> Option<&'a str> {
    let column = if table == "groups" { "member" } else { "name" };
    match row.get(column) {
        Some(Text(variable)) => Some(variable),
        _ => None,
    }
}

#[cfg(test)]
#[path = "env_variable_tests.rs"]
mod tests;
