use super::bounded_text::bounded_text;
use std::collections::{HashMap, HashSet};

enum Kind {
    Test(usize),
    Benchmark,
}

pub(super) fn listing_names(
    binary: &str,
    ordinary: &str,
    ignored: &str,
) -> Result<Vec<(String, bool)>, String> {
    let mut tests: Vec<(String, bool)> = Vec::new();
    let mut kinds = HashMap::new();
    for (label, listing, is_ignored) in [("--list", ordinary, false), ("--list --ignored", ignored, true)] {
        let mut seen = HashSet::new();
        for line in listing.lines() {
            let error = |reason: &str| {
                format!(
                    "{binary}: {label}: {reason}: \"{}\"\n{}",
                    bounded_text(line),
                    bounded_text(listing),
                )
            };
            let (name, kind) = parse_line(line, tests.len()).map_err(error)?;
            if !seen.insert(name) {
                return Err(error("a name listed twice"));
            }
            match (kinds.get(name), &kind) {
                (None, Kind::Test(_)) => tests.push((name.to_owned(), is_ignored)),
                (Some(Kind::Test(index)), Kind::Test(_)) => tests[*index].1 = true,
                (None | Some(Kind::Benchmark), Kind::Benchmark) => {}
                _ => return Err(error("a name listed as a test in one listing and a benchmark in the other")),
            }
            kinds.entry(name).or_insert(kind);
        }
    }
    Ok(tests)
}

fn parse_line(line: &str, next_test: usize) -> Result<(&str, Kind), &'static str> {
    match line.rsplit_once(": ") {
        Some(("", "test" | "benchmark")) => Err("an empty name"),
        Some((name, "test")) => Ok((name, Kind::Test(next_test))),
        Some((name, "benchmark")) => Ok((name, Kind::Benchmark)),
        _ => Err("a line that is neither a test nor a benchmark"),
    }
}
