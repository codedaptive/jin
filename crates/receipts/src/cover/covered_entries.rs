use checks::is_never_covered;

use super::{ignore_matches, CoverEntry, CoverRules};

/// The entries a check covers, sorted by path: Tensile's own folders always dropped, entries an `ignore`
/// pattern matches dropped unless the path is an `also` path or under one (`also` wins).
pub fn covered_entries<'a>(entries: &'a [CoverEntry], rules: &CoverRules) -> Vec<&'a CoverEntry> {
    let mut covered: Vec<&CoverEntry> = entries
        .iter()
        .filter(|entry| !is_never_covered(&entry.path))
        .filter(|entry| {
            rules.also.iter().any(|also| is_at_or_under(&entry.path, also))
                || !rules.ignore.iter().any(|pattern| ignore_matches(pattern, &entry.path))
        })
        .collect();
    covered.sort_by(|a, b| a.path.cmp(&b.path));
    covered
}

fn is_at_or_under(path: &str, base: &str) -> bool {
    let base = base.trim_end_matches('/');
    path.strip_prefix(base).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}
