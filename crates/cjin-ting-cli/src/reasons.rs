use serde_json::Value;

pub(crate) fn reasons(status: &Value) -> Option<String> {
    let reasons: Vec<_> = status["completeness"]["reasons"].as_array()?.iter().filter_map(|reason| {
        let kind = reason["kind"].as_str()?;
        Some(match reason["detail"].as_str() {
            None | Some("") => kind.to_string(),
            Some(detail) => format!("{kind}: {detail}"),
        })
    }).collect();
    (!reasons.is_empty()).then(|| reasons.join("; "))
}
