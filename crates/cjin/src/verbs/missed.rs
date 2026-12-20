pub(super) fn missed(
    json: bool,
    object: serde_json::Value,
    fault: String,
) -> Result<(String, Option<String>), String> {
    if json {
        Ok((format!("{object}\n"), Some(fault)))
    } else {
        Err(fault)
    }
}
