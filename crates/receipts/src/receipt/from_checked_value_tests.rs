use std::path::Path;

use serde_json::{json, Value};

use super::fixture_receipt::{fixture_receipt, FIXTURE_ID};
use super::{from_checked_value, seal_receipt, Receipt, ReceiptFileError};

const NAMED: &str = "validation/jin/unit/56435e1292a2fa4e.json";

#[test]
fn a_value_gives_the_receipt_or_a_bad_shape_naming_the_path() {
    let sealed = seal_receipt(fixture_receipt());
    let mut expected = fixture_receipt();
    expected.id = FIXTURE_ID.into();
    let good: Value = serde_json::from_str(&sealed.text).unwrap();
    let rows: [(&str, Value, Option<Receipt>); 2] = [
        ("sealed fixture", good, Some(expected)),
        ("wrong shape", json!({"id": "x", "foo": 1}), None),
    ];
    for (case, value, expected) in rows {
        let got = from_checked_value::<Receipt>(Path::new(NAMED), value);
        match expected {
            Some(receipt) => assert_eq!(got, Ok(receipt), "{case}"),
            None => assert!(
                matches!(&got, Err(ReceiptFileError::BadShape { path, .. }) if path == Path::new(NAMED)),
                "{case}: {got:?}"
            ),
        }
    }
}
