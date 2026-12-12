use serde_json::{json, Value};

use super::{id_of_text, value_text_without_id, SealedReceipt};

pub(crate) fn legacy_with_files(mut sealed: SealedReceipt) -> SealedReceipt {
    let mut value: Value = serde_json::from_str(&sealed.text).unwrap();
    value["code"]["files"] = json!(sealed.receipt.code.files);
    sealed.receipt.id = id_of_text(&value_text_without_id(&value));
    value["id"] = json!(sealed.receipt.id);
    sealed.text = value.to_string();
    sealed
}
