use super::owner_words::owner_words;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_stored, Unmet};
use ccsrv_db::persistence_kit::StorageRow;

pub(crate) struct FileTimeRow<'a> {
    pub(crate) source: &'a str,
    pub(crate) file: &'a str,
    pub(crate) duration_ms: i64,
    pub(crate) serial: i64,
}

impl<'a> FileTimeRow<'a> {
    pub(crate) fn read(row: &'a StorageRow) -> Result<Self, String> {
        row.text_in("id", "id")?;
        Ok(Self {
            source: row.text_in("source", "source")?,
            file: row.text_in("file", "file")?,
            duration_ms: row.int_in("duration_ms", "duration")?,
            serial: row.int_in("serial", "serial")?,
        })
    }

    pub(crate) fn damage(row: &StorageRow, meaning: &'static str, reason: &str) -> Unmet {
        let owner = match (row.text_in("file", "file"), row.text_in("source", "source")) {
            (Ok(file), _) => format!("the time of {file}"),
            (_, Ok(source)) => owner_words("inventory", source),
            _ => "the store's file times".into(),
        };
        unread_stored("file_times", vec![row.get("id").cloned()], &owner, meaning, reason)
    }
}
