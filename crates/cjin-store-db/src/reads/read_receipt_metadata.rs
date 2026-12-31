use crate::calls::readable_call::TypedRow;
use crate::opening::schema_versions::CONFIG_DIGEST;
use crate::Database;
use ccsrv_db::persistence_kit::StorageRow;
use cjin_rows::{Row, ENV};

impl Database {
    pub(crate) fn read_receipt_metadata(stored: Vec<StorageRow>) -> Result<(Vec<Row>, Option<String>), String> {
        let mut env = Vec::with_capacity(stored.len());
        let mut config = None;
        let mut reasons = Vec::new();
        for row in stored {
            let name = row.text_in("name", "caller environment name");
            if matches!(name, Ok(CONFIG_DIGEST)) {
                match row.text_in("value", "settings digest value") {
                    Ok(value) => config = Some(value.to_owned()),
                    Err(reason) => reasons.push(reason),
                }
                continue;
            }
            match (name, row.text_in("value", "caller environment value")) {
                (Ok(name), Ok(value)) => env.push(Row::new(ENV, name, value)),
                (name, value) => {
                    reasons.extend(name.err());
                    reasons.extend(value.err());
                }
            }
        }
        if reasons.is_empty() { Ok((env, config)) } else { Err(reasons.join("; ")) }
    }
}

#[cfg(test)]
#[path = "read_receipt_metadata_tests.rs"]
mod tests;
