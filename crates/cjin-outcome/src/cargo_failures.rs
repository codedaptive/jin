pub fn cargo_failures(output: &str, names: &[&str]) -> Vec<Option<(String, String)>> {
    let output = crate::own_transcript::own_transcript(output);
    let mut failed: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    let mut texts: std::collections::BTreeMap<&str, String> = std::collections::BTreeMap::new();
    let mut active = None;
    for line in output.lines() {
        if let Some(name) = line.strip_prefix("test ").and_then(|s| s.strip_suffix(" ... FAILED")) {
            *failed.entry(name).or_insert(0) += 1;
        } else if let Some(name) = line.strip_prefix("---- ").and_then(|l| l.strip_suffix(" stdout ----")) {
            active = Some(name);
            texts.entry(name).or_default();
        } else if line == "failures:" || line.starts_with("test result: ") {
            active = None;
        } else if let Some(name) = active {
            let text = texts.entry(name).or_default();
            text.push_str(line);
            text.push('\n');
        }
    }
    names.iter().map(|&name| (failed.get(name) == Some(&1)).then(|| {
        ("fail".to_string(), texts.remove(name).unwrap_or_else(|| format!("test {name} ... FAILED")))
    })).collect()
}
