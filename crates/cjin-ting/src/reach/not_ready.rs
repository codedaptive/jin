use super::Reach;
use crate::NotReady;
use std::collections::BTreeSet;

fn is_left_out(path: &str, left_out: &BTreeSet<String>) -> bool {
    left_out.contains(path) || path.match_indices('/').any(|(i, _)| left_out.contains(&path[..i]))
}

fn stale_names(detail: &str) -> Option<impl Iterator<Item = &str>> {
    let list = detail.strip_prefix("pending: ")
        .or_else(|| detail.split_once(" on disk from the index: ").map(|(_, list)| list))?;
    let names = list.split(", ");
    let truncated = names.clone().any(|name| {
        name.strip_prefix('+').and_then(|s| s.strip_suffix(" more"))
            .is_some_and(|count| !count.is_empty() && count.bytes().all(|b| b.is_ascii_digit()))
    });
    (!list.is_empty() && !truncated).then_some(names)
}

impl Reach {
    pub fn not_ready(&self, left_out: &BTreeSet<String>) -> Option<NotReady> {
        for note in &self.notes {
            match note.kind.as_str() {
                "incomplete-index" => return Some(NotReady::Incomplete(note.detail.clone())),
                "cut-short" => return Some(NotReady::CutShort(note.detail.clone())),
                "not-run" => return Some(NotReady::Failed(note.detail.clone())),
                _ => continue,
            }
        }
        let mut kept = Vec::new();
        if self.stale.is_empty() {
            for note in self.notes.iter().filter(|note| note.kind == "stale") {
                let Some(names) = stale_names(&note.detail) else {
                    return Some(NotReady::Stale(note.detail.clone()));
                };
                kept.extend(names.filter(|path| !is_left_out(path, left_out)));
            }
        } else {
            kept.extend(self.stale.iter().map(String::as_str).filter(|path| !is_left_out(path, left_out)));
        }
        (!kept.is_empty()).then(|| NotReady::Stale(kept.join(", ")))
    }
}

#[cfg(test)]
#[path = "not_ready_tests.rs"]
mod tests;
