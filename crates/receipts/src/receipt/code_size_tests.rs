use serde_json::json;

use super::CodeSize;

#[test]
fn its_json_is_files_and_bytes_and_reads_back() {
    let rows = [
        ("empty", CodeSize::default(), r#"{"bytes":0,"files":0}"#),
        ("two thousand files", CodeSize { files: 2000, bytes: 12_345_678 }, r#"{"bytes":12345678,"files":2000}"#),
    ];
    for (case, size, text) in rows {
        assert_eq!(serde_json::to_value(size).unwrap().to_string(), text, "{case}");
        assert_eq!(serde_json::from_str::<CodeSize>(text).unwrap(), size, "{case}");
    }
    assert_eq!(serde_json::from_value::<CodeSize>(json!({"files": 3, "bytes": 9})).unwrap(), CodeSize { files: 3, bytes: 9 });
}
