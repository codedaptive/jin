use super::{is_covered_path, CoverEntry, CoverRules};

/// `covered_entries` over borrowed entries: the same entries, kept by `is_covered_path` and ordered by path, each
/// still the caller's own, so many checks can take theirs from one read without copying any bytes.
pub(crate) fn covered_entry_refs<'a>(entries: &[&'a CoverEntry], rules: &CoverRules) -> Vec<&'a CoverEntry> {
    let mut covered: Vec<&CoverEntry> =
        entries.iter().copied().filter(|entry| is_covered_path(&entry.path, rules)).collect();
    covered.sort_by(|a, b| a.path.cmp(&b.path));
    covered
}
