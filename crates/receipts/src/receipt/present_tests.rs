use serde::Deserialize;

use super::present::present;

#[derive(Debug, Deserialize, PartialEq)]
struct Keyed {
    #[serde(default, deserialize_with = "present")]
    key: Option<Option<u64>>,
}

#[test]
fn present_reads_absent_null_and_a_value_apart() {
    let rows = [("absent", "{}", None), ("null", r#"{"key": null}"#, Some(None)), ("value", r#"{"key": 7}"#, Some(Some(7)))];
    for (case, text, expected) in rows {
        assert_eq!(serde_json::from_str::<Keyed>(text).unwrap(), Keyed { key: expected }, "{case}");
    }
}
