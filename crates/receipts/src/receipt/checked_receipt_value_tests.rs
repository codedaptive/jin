use std::path::Path;

use serde_json::{json, Value};

use super::checked_receipt_value;
use super::fixture_receipt::{fixture_receipt, FIXTURE_ID};
use super::{seal_receipt, ReceiptFileError, RECEIPT_TEXT_PARSES};

const NAMED: &str = "validation/jin/unit/6eaa04fe3e6e095c.json";
const OTHER: &str = "validation/jin/unit/0000000000000000.json";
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

/// `text` with `insert` put right after the first `at`; the edit is asserted, so a row cannot test the text unedited.
fn inserted(text: &str, at: &str, insert: &str) -> String {
    let edited = text.replacen(at, &format!("{at}{insert}"), 1);
    assert_ne!(edited, text, "{at} is in the sealed text");
    edited
}

#[test]
fn a_text_that_repeats_a_key_in_any_object_is_a_bad_shape() {
    let sealed = seal_receipt(fixture_receipt()).text;
    let rows = [
        ("as sealed", sealed.clone(), Ok(FIXTURE_ID)),
        ("repeated top-level key", inserted(&sealed, "{", r#""selection": "all","#), Err("`selection`")),
        (
            "repeated replaces",
            inserted(&sealed, "{", r#""replaces": ["0123456789abcdef"], "replaces": [],"#),
            Err("`replaces`"),
        ),
        ("repeated key in a nested object", inserted(&sealed, r#""outcome": {"#, r#""verdict": "proven","#), Err("`verdict`")),
    ];
    for (case, text, expected) in rows {
        let before = RECEIPT_TEXT_PARSES.with(|parses| parses.get());
        let got = checked_receipt_value(Path::new(NAMED), text.as_bytes());
        assert_eq!(RECEIPT_TEXT_PARSES.with(|parses| parses.get()) - before, 1, "{case}: one parse");
        match (got, expected) {
            (Ok(value), Ok(id)) => assert_eq!(value["id"], json!(id), "{case}"),
            (Err(ReceiptFileError::BadShape { path, detail }), Err(key)) => {
                assert_eq!(path, Path::new(NAMED), "{case}");
                assert!(detail.contains(key), "{case}: {detail}");
            }
            (got, _) => panic!("{case}: {got:?}"),
        }
    }
}
