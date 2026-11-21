use super::{json_count, JsonValue};

#[test]
fn counts_in_range_are_written_as_they_are() {
    assert_eq!(json_count(0), JsonValue::Int(0));
    assert_eq!(json_count(42), JsonValue::Int(42));
    assert_eq!(json_count(9_223_372_036_854_775_807), JsonValue::Int(9_223_372_036_854_775_807));
}

#[test]
fn a_count_past_i64_saturates_and_never_goes_negative() {
    assert_eq!(json_count(9_223_372_036_854_775_808), JsonValue::Int(9_223_372_036_854_775_807));
    assert_eq!(json_count(18_446_744_073_709_551_615), JsonValue::Int(9_223_372_036_854_775_807));
}
