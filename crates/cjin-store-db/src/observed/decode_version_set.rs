use super::set_build::set_build;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::Text};

pub(crate) fn decode_version_set(row: &StorageRow) -> (Result<&str, String>, Result<Option<String>, String>) {
    let runner = match row.get("runner") {
        Some(Text(runner)) => Ok(runner.as_str()),
        _ => Err("unreadable runner".into()),
    };
    let build = match row.get("tools") {
        Some(Text(tools)) => serde_json::from_str::<Vec<(String, String)>>(tools)
            .map(|tools| runner.as_ref().ok().and_then(|runner| set_build(runner, &tools)))
            .map_err(|_| "unreadable tools".into()),
        _ => Err("unreadable tools".into()),
    };
    (runner, build)
}

#[cfg(test)]
#[path = "decode_version_set_tests.rs"]
mod tests;
