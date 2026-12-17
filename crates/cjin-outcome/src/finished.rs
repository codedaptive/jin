//! What a libtest run of one test at a time that was stopped before it ended says for certain.

/// For each of `names`, the outcome libtest reported for it in `output` (`pass`, or `fail` with its text) when it
/// reported one exactly once, else None; and the place in `names` of the test it had started and not ended, when there
/// is one. A run given `--test-threads=1` writes `test <name> ... ` as each test starts and its outcome as it ends.
pub fn cargo_finished(output: &str, names: &[&str]) -> (Vec<Option<(String, String)>>, Option<usize>) {
    let failures = crate::cargo_failures(output, names);
    let mut seen: std::collections::BTreeMap<&str, Vec<&str>> = std::collections::BTreeMap::new();
    let mut running = None;
    for line in output.lines() {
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
