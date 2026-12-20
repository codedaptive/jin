pub(crate) fn cargo_status<'a>(first: &'a str, mut after: impl Iterator<Item = &'a str>) -> Option<(&'static str, bool)> {
    let mut entry = vec![first];
    let ended = loop {
        match after.next() {
            None => break false,
            Some(line) if ends_entry(line) => break true,
            Some(line) => entry.push(line),
        }
    };
    if entry[1..].iter().all(|line| line.is_empty()) {
        if let Some(status) = word(first) {
            return Some((status, false));
        }
    }
    let last = entry.iter().filter_map(|line| ["ok", "FAILED"].into_iter().find(|status| line.ends_with(status))).last();
    last.filter(|_| ended).and_then(word).map(|status| (status, true))
}

fn word(status: &str) -> Option<&'static str> {
    match status {
        "ok" => Some("pass"),
        "FAILED" => Some("fail"),
        "ignored" => Some("skipped"),
        _ if status.starts_with("ignored, ") => Some("skipped"),
        _ => None,
    }
}

fn ends_entry(line: &str) -> bool {
    (line.starts_with("test ") && line.contains(" ..."))
        || line.starts_with("test result: ")
        || line == "failures:"
        || (line.starts_with("---- ") && line.ends_with(" stdout ----"))
}

#[cfg(test)]
#[path = "cargo_status_tests.rs"]
mod tests;
