pub(super) fn decode_rows(text: &str) -> Result<Vec<cjin_rows::Row>, String> {
    let rows: Vec<[String; 3]> = serde_json::from_str(text).map_err(|e| e.to_string())?;
    Ok(rows.into_iter().map(|[kind, name, hash]| cjin_rows::Row { kind, name, hash }).collect())
}
