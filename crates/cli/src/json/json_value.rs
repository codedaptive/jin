//! JsonValue: one JSON value, built by the renderers and written by `json_text`.

/// One JSON value. Numbers are integers only: every number Tensile writes is a count, a second or an exit code.
#[derive(Debug, Clone, PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Int(i64),
    Str(String),
    Arr(Vec<JsonValue>),
    /// The members in the order given; written in that order, so the output's key order is the builder's.
    Obj(Vec<(String, JsonValue)>),
}
