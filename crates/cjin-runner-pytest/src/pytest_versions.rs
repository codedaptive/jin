pub(super) fn pytest_versions(record: &str) -> Option<Vec<(String, String)>> {
    let versions: serde_json::Value = serde_json::from_str(record).ok()?;
    let python = versions.get("python")?.as_str()?;
    let pytest = versions.get("pytest")?.as_str()?;
    if python.is_empty() || pytest.is_empty() {
        return None;
    }
    Some(vec![("python".into(), python.into()), ("pytest".into(), pytest.into())])
}

#[cfg(test)]
#[path = "pytest_versions_tests.rs"]
mod pytest_versions_tests;
