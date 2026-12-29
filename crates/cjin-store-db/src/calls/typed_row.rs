use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{self, Bitmap, Bool, Int, Null, Text, Timestamp}};

pub(crate) trait TypedRow {
    fn int_in(&self, column: &str, name: &str) -> Result<i64, String>;
    fn number_in(&self, column: &str, name: &str) -> Result<i64, String>;
    fn text_in(&self, column: &str, name: &str) -> Result<&str, String>;
}

impl TypedRow for StorageRow {
    fn int_in(&self, column: &str, name: &str) -> Result<i64, String> {
        match self.get(column) {
            Some(Int(value)) => Ok(*value),
            other => Err(unread(other, name)),
        }
    }

    fn number_in(&self, column: &str, name: &str) -> Result<i64, String> {
        match self.get(column) {
            Some(Int(value) | Timestamp(value) | Bitmap(value)) => Ok(*value),
            Some(Bool(value)) => Ok(i64::from(*value)),
            other => Err(unread(other, name)),
        }
    }

    fn text_in(&self, column: &str, name: &str) -> Result<&str, String> {
        match self.get(column) {
            Some(Text(value)) => Ok(value),
            other => Err(unread(other, name)),
        }
    }
}

fn unread(value: Option<&TypedValue>, name: &str) -> String {
    match value {
        None | Some(Null) => format!("it has no {name}"),
        _ => format!("its {name} cannot be read"),
    }
}

#[cfg(test)]
#[path = "typed_row_tests.rs"]
mod tests;
