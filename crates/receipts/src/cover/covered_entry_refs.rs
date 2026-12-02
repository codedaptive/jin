use checks::{cover_item_covers, is_never_covered};

use super::{ignore_matches, CoverEntry, CoverRules};

/// `covered_entries` over borrowed entries: the same entries, kept and ordered by the same rules, each still the
/// caller's own, so many checks can take theirs from one read without copying any bytes.
pub(crate) fn covered_entry_refs<'a>(entries: &[&'a CoverEntry], rules: &CoverRules) -> Vec<&'a CoverEntry> {
    let mut covered: Vec<&CoverEntry> = entries
        .iter()
        .copied()
        .filter(|entry| !is_never_covered(&entry.path))
        .filter(|entry| {
            rules.also.iter().any(|also| cover_item_covers(also.trim_end_matches('/'), &entry.path))
                || !rules.ignore.iter().any(|pattern| ignore_matches(pattern, &entry.path))
        })
        .collect();
    covered.sort_by(|a, b| a.path.cmp(&b.path));
    covered
}
