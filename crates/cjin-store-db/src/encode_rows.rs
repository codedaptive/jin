pub(super) fn encode_rows(rows: &[cjin_rows::Row]) -> Result<String, String> {
    let fields: Vec<_> = rows.iter().map(|r| [&r.kind, &r.name, &r.hash]).collect();
    serde_json::to_string(&fields).map_err(|e| e.to_string())
}
