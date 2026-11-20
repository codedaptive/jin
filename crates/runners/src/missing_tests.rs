use std::collections::HashSet;

/// The tests that ran in the check's last list and did not run now (spec s9, "What went missing is shown"), in
/// `before`'s order, each named once. Both lists hold only tests that ran: callers leave skipped tests out, so a
/// test skipped now counts as missing, as a removed one does.
pub fn missing_tests(before: &[String], now: &[String]) -> Vec<String> {
    let ran_now: HashSet<&str> = now.iter().map(String::as_str).collect();
    let mut named = HashSet::new();
    before
        .iter()
        .filter(|name| !ran_now.contains(name.as_str()) && named.insert(name.as_str()))
        .cloned()
        .collect()
}
