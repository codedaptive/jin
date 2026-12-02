use serde_json::json;

use crate::key::ReceiptKey;

use super::StartMark;

#[test]
fn a_mark_is_written_with_the_field_names_as_keys_and_reads_back() {
    let mark = StartMark {
        check: "unit".into(),
        key: ReceiptKey { code: "c0de".into(), definition: "ab12".into() },
        pid: 42,
        started_ms: 7,
    };
    let value = serde_json::to_value(&mark).unwrap();
    assert_eq!(
        value,
        json!({"check": "unit", "key": {"code": "c0de", "definition": "ab12"}, "pid": 42, "started_ms": 7})
    );
    assert_eq!(serde_json::from_value::<StartMark>(value).unwrap(), mark);
}
