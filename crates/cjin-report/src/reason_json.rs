use serde_json::Value;

pub(crate) fn reason_json(reason: Option<&cjin_rows::Reason>) -> Value {
    reason.map_or(Value::Null, |reason| Value::String(reason.to_string()))
}
