use checks::{cover_item_covers, is_never_covered};

use super::{ignore_matches, CoverEntry, CoverRules};

/// The entries a check covers, sorted by path: ccjin's own folders and every `jin.toml` always dropped (spec s4),
/// entries an `ignore` pattern matches dropped unless an `also` item covers them (`also` wins). An `also` item is a
/// path, read as `checks::cover_item_covers` reads a path: it covers itself and what is under it, `.` the whole
/// repository; a trailing `/` is ignored.
pub fn covered_entries<'a>(entries: &'a [CoverEntry], rules: &CoverRules) -> Vec<&'a CoverEntry> {
    let mut covered: Vec<&CoverEntry> = entries
        .iter()
        .filter(|entry| !is_never_covered(&entry.path))
        .filter(|entry| {
            rules.also.iter().any(|also| cover_item_covers(also.trim_end_matches('/'), &entry.path))
                || !rules.ignore.iter().any(|pattern| ignore_matches(pattern, &entry.path))
        })
        .collect();
    covered.sort_by(|a, b| a.path.cmp(&b.path));
    covered
}
