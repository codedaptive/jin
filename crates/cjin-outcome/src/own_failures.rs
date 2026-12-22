pub(crate) fn own_failures(own: &str, names: &[&str]) -> Vec<Option<(String, String)>> {
    let mut counts: std::collections::BTreeMap<&str, (usize, usize)> = std::collections::BTreeMap::new();
    let mut texts: std::collections::BTreeMap<&str, String> = std::collections::BTreeMap::new();
    let mut active = None;
    for line in own.lines() {
        if let Some((name, status)) = line.strip_prefix("test ").and_then(|s| s.split_once(" ... ")) {
            let (total, failed) = counts.entry(name).or_default();
            *total += 1;
            *failed += usize::from(status == "FAILED");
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
    names.iter().map(|&name| (counts.get(name) == Some(&(1, 1))).then(|| {
        ("fail".to_string(), texts.remove(name).unwrap_or_else(|| format!("test {name} ... FAILED")))
    })).collect()
}
