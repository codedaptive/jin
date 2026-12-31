pub fn cargo_finished(output: &str, names: &[&str]) -> (Vec<Option<(String, String)>>, Option<usize>) {
    let own = crate::own_transcript::own_transcript(output);
    let failures = crate::own_failures::own_failures(&own, names);
    let mut seen: std::collections::BTreeMap<&str, Vec<&str>> = std::collections::BTreeMap::new();
    let mut running = None;
    for line in own.lines() {
        let Some((name, status)) = line.strip_prefix("test ").and_then(|s| s.rsplit_once(" ...")) else { continue };
        seen.entry(name).or_default().push(status.trim());
        running = status.trim().is_empty().then_some(name);
    }
    let outcomes = names.iter().zip(failures).map(|(name, failed)| {
        if failed.is_some() {
            return failed;
        }
        (seen.get(name).map(Vec::as_slice) == Some(&["ok"])).then(|| ("pass".to_string(), format!("test {name} ... ok")))
    }).collect();
    (outcomes, running.and_then(|name| names.iter().position(|n| *n == name)))
}
