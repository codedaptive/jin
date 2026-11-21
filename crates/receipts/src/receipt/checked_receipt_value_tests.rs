use std::path::Path;

use serde_json::{json, Value};

use super::checked_receipt_value;
use super::fixture_receipt::{fixture_receipt, FIXTURE_ID};
use super::{seal_receipt, ReceiptFileError};

const NAMED: &str = "validation/tensile/unit/6eaa04fe3e6e095c.json";
const OTHER: &str = "validation/tensile/unit/0000000000000000.json";
// The fixture's text without `id` with the verdict `proven`, through shasum -a 256, first 16 hex.
const EDITED_ID: &str = "462ed51f3e0e9582";

/// The sealed fixture's bytes after `edit`.
fn edited(edit: impl FnOnce(&mut Value)) -> Vec<u8> {
    let mut value: Value = serde_json::from_str(&seal_receipt(fixture_receipt()).text).unwrap();
    edit(&mut value);
    value.to_string().into_bytes()
}

fn mismatch(path: &str, name: &str, text_id: &str) -> Result<&'static str, ReceiptFileError> {
    Err(ReceiptFileError::NameMismatch { path: path.into(), name: name.into(), text_id: text_id.into() })
}

#[test]
fn bytes_under_their_id_give_the_value_and_others_are_refused() {
    let sealed = seal_receipt(fixture_receipt()).text.into_bytes();
    let rows = [
        ("under its id", NAMED, sealed.clone(), Ok(FIXTURE_ID)),
        ("not JSON", NAMED, b"{\"half\": ".to_vec(), Err(ReceiptFileError::NotJson { path: NAMED.into() })),
        ("not UTF-8", NAMED, vec![0xff, 0xfe, b'{', b'}'], Err(ReceiptFileError::NotJson { path: NAMED.into() })),
        ("another name", OTHER, sealed, mismatch(OTHER, "0000000000000000", FIXTURE_ID)),
        (
            "edited under the old name",
            NAMED,
            edited(|value| value["outcome"]["verdict"] = json!("proven")),
            mismatch(NAMED, FIXTURE_ID, EDITED_ID),
        ),
        (
            "edited id field",
            NAMED,
            edited(|value| value["id"] = json!("0000000000000000")),
            mismatch(NAMED, FIXTURE_ID, FIXTURE_ID),
        ),
    ];
    for (case, path, bytes, expected) in rows {
        let got = checked_receipt_value(Path::new(path), &bytes);
        let id = got.as_ref().map(|value| value["id"].as_str().unwrap_or_default());
        assert_eq!(id, expected.as_ref().copied(), "{case}");
    }
}
