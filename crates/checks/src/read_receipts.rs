use toml::de::DeTable;

use crate::value_error::ValueError;
use crate::{CheckFile, Receipts};

pub(crate) fn read_receipts(file: &CheckFile, root: &DeTable<'_>) -> Result<Receipts, ValueError> {
    let Some((key, value)) = root.get_key_value("receipts") else {
        return Ok(Receipts::Shared);
    };
    if file.path != "jin.toml" {
        return Err(ValueError {
            at: key.span().start,
            what: "`receipts` is set below the top jin.toml".to_string(),
            fix: "set receipts in the top jin.toml only, and remove it here".to_string(),
        });
    }
    match value.get_ref().as_str() {
        Some("local") => Ok(Receipts::Local),
        Some("shared") => Ok(Receipts::Shared),
        _ => Err(ValueError {
            at: value.span().start,
            what: "`receipts` is neither \"local\" nor \"shared\"".to_string(),
            fix: "write receipts = \"local\" or receipts = \"shared\"".to_string(),
        }),
    }
}

#[cfg(test)]
#[path = "read_receipts_tests.rs"]
mod read_receipts_tests;
