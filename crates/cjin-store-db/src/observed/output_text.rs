use ccsrv_db::persistence_kit::{StorageRow, TypedValue::Text};

pub(crate) fn output_text(output: Option<&StorageRow>) -> Result<&str, String> {
    match output.map(|row| row.get("text")) {
        Some(Some(Text(text))) => Ok(text),
        Some(_) => Err("its output cannot be decoded".into()),
        None => Err("its output cannot be read".into()),
    }
}

#[cfg(test)]
#[path = "output_text_tests.rs"]
mod tests;
