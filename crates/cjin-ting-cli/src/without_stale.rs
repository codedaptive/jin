use serde_json::{json, Value};

pub(crate) fn without_stale(status: &Value) -> Value {
    let mut status = status.clone();
    if let Some(parts) = status.as_object_mut() {
        parts.insert("pendingChanges".into(), json!({"added": 0, "modified": 0, "removed": 0}));
    }
    if let Some(index) = status.get_mut("index").and_then(Value::as_object_mut) {
        index.insert("filesNeedingReindex".into(), json!(0));
    }
    status
}
