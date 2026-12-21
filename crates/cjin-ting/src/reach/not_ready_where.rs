use super::Reach;
use crate::NotReady;
use std::collections::BTreeSet;

fn is_left_out(path: &str, left_out: &BTreeSet<String>) -> bool {
    left_out.contains(path) || path.match_indices('/').any(|(i, _)| left_out.contains(&path[..i]))
}

fn stale_names(detail: &str) -> Option<impl Iterator<Item = &str>> {
    let (required, list) = match detail.strip_prefix("pending: ") {
        Some(list) => (1, list),
        None => {
            let (heading, list) = detail.split_once(" on disk from the index: ")?;
            (heading.split_whitespace().next()?.parse::<usize>().ok()?, list)
        }
    };
    let names = list.split(", ");
    let mut distinct = BTreeSet::new();
    for name in names.clone() {
        if name.is_empty() || name.strip_prefix('+').and_then(|s| s.strip_suffix(" more"))
            .is_some_and(|count| !count.is_empty() && count.bytes().all(|b| b.is_ascii_digit()))
        {
            return None;
        }
        distinct.insert(name);
    }
    (distinct.len() >= required).then_some(names)
}

impl Reach {
    pub fn not_ready_where(&self, left_out: &BTreeSet<String>, counts: impl Fn(&str) -> bool) -> Option<NotReady> {
        for note in &self.notes {
            match note.kind.as_str() {
                "incomplete-index" => return Some(NotReady::Incomplete(note.detail.clone())),
                "cut-short" => return Some(NotReady::CutShort(note.detail.clone())),
                "not-run" => return Some(NotReady::Failed(note.detail.clone())),
                _ => continue,
            }
        }
        let mut kept = Vec::new();
        for note in self.notes.iter().filter(|note| note.kind == "stale") {
            let Some(names) = stale_names(&note.detail) else {
                return Some(NotReady::Stale(note.detail.clone()));
            };
            kept.extend(names);
        }
        kept.extend(self.stale.iter().map(String::as_str));
        let mut seen = BTreeSet::new();
        kept.retain(|&path| !is_left_out(path, left_out) && counts(path) && seen.insert(path));
        (!kept.is_empty()).then(|| NotReady::Stale(kept.join(", ")))
    }
}

#[cfg(test)]
#[path = "not_ready_where_tests.rs"]
mod tests;
