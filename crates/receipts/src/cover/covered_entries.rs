use super::{covered_entry_refs, CoverEntry, CoverRules};

/// The entries a check covers, sorted by path: ccjin's own folders and every `jin.toml` always dropped (spec s4),
/// entries an `ignore` pattern matches dropped unless an `also` item covers them (`also` wins). An `also` item is a
/// path, read as `checks::cover_item_covers` reads a path: it covers itself and what is under it, `.` the whole
/// repository; a trailing `/` is ignored.
pub fn covered_entries<'a>(entries: &'a [CoverEntry], rules: &CoverRules) -> Vec<&'a CoverEntry> {
    covered_entry_refs(&entries.iter().collect::<Vec<_>>(), rules)
}
