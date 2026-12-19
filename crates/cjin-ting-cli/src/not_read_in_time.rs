use serde_json::Value;

pub(crate) fn not_read_in_time<'a>(answer: &Value, read: &[&'a str]) -> Option<Vec<&'a str>> {
    let Some(list) = answer.get("notReadInTime") else {
        return Some(Vec::new());
    };
    let names = list.as_array()?;
    if !names.iter().all(Value::is_string) {
        return None;
    }
    Some(read.iter().copied().filter(|name| names.iter().any(|field| field == *name)).collect())
}
