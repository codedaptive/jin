use std::path::PathBuf;

use serde_json::json;

use crate::receipt::ReceiptFileError;

use super::RefusedCopy;

#[test]
fn a_refused_copy_names_its_folder_id_and_error_and_reads_back() {
    let copy = RefusedCopy {
        check_folder: "unit".into(),
        id: "0123456789abcdef".into(),
        error: ReceiptFileError::NotJson { path: PathBuf::from(".jin/receipts/unit/0123456789abcdef.json") },
    };
    let text = json!({
        "check_folder": "unit",
        "id": "0123456789abcdef",
        "error": {"NotJson": {"path": ".jin/receipts/unit/0123456789abcdef.json"}},
    });
    assert_eq!(serde_json::to_value(&copy).unwrap(), text);
    assert_eq!(serde_json::from_value::<RefusedCopy>(text).unwrap(), copy);
}
