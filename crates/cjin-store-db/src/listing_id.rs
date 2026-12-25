use ccsrv_db::DbError;

pub(super) fn listing_id(source: &str, key: &str) -> Result<String, DbError> {
    serde_json::to_string(&(source, key)).map_err(|e| DbError::Backend(e.to_string()))
}

#[cfg(test)]
#[path = "listing_id_tests.rs"]
mod tests;
