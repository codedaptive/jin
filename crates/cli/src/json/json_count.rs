//! json_count: a count as a JSON integer.
use super::JsonValue;

/// `n` as `JsonValue::Int`. JSON integers here are i64; a count past i64::MAX (no real count of tests, seconds,
/// characters or tokens reaches it) is written as i64::MAX rather than wrapped negative, so it stays the largest
/// value and never reads as a negative count.
pub fn json_count(n: u64) -> JsonValue {
    JsonValue::Int(i64::try_from(n).unwrap_or(i64::MAX))
}
