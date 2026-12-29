use crate::calls::unmet::{unread_stored, Unmet, LEFT_AS_IT_IS};
use crate::support::owner_words::owner_words;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{self, Text}};

pub(super) fn env_rewrite_notice(
    table: &str, row: &StorageRow, identity: Vec<Option<TypedValue>>, value: Option<(&'static str, &str)>,
) -> Option<Unmet> {
    let variable = match table {
        "groups" => "member",
        _ => "name",
    };
    if let Some(Text(variable)) = row.get(variable) {
        return value.map(|(meaning, reason)| unread_stored(table, identity, variable, meaning, reason));
    }
    let (column, scope) = match table {
        "groups" => ("name", "group"),
        "inventory_rows" => ("source", "inventory"),
        "registration_rows" | "paths" => ("test", "test"),
        "receipt_caller_env" => ("receipt", "receipt"),
        _ => ("", ""),
    };
    let owner = match row.get(column) {
        Some(Text(owner)) => owner_words(scope, owner),
        _ => "the store's environment values".into(),
    };
    let meaning = value.map_or(LEFT_AS_IT_IS, |(meaning, _)| meaning);
    Some(unread_stored(table, identity, &owner, meaning, "its name cannot be read"))
}

#[cfg(test)]
#[path = "env_rewrite_notice_tests.rs"]
mod tests;
