//! JsonValue: one JSON value, built by the renderers and written by `json_text`.

/// One JSON value. A count, a second or an exit code is an `Int`; a measure's named number is a `Num`.
#[derive(Debug, Clone, PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Int(i64),
    /// A finite number (JSON has no NaN or infinity; a receipt's numbers are finite), written as Rust's `{}` shows
    /// an f64: `100.0` as `100`, `0.5` as `0.5`.
    Num(f64),
    Str(String),
    Arr(Vec<JsonValue>),
    /// The members in the order given; written in that order, so the output's key order is the builder's.
    Obj(Vec<(String, JsonValue)>),
}
