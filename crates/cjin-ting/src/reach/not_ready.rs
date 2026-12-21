use super::Reach;
use crate::{stale_names, NotReady};
use std::collections::BTreeSet;

fn is_left_out(path: &str, left_out: &BTreeSet<String>) -> bool {
    left_out.contains(path) || path.match_indices('/').any(|(i, _)| left_out.contains(&path[..i]))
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
        for note in self.notes.iter().filter(|note| note.kind == "stale") {
            let Some(names) = stale_names(&note.detail) else {
                return Some(NotReady::Stale(note.detail.clone()));
            };
            kept.extend(names);
        }
        kept.extend(self.stale.iter().cloned());
        let mut seen = BTreeSet::new();
        kept.retain(|path| !is_left_out(path, left_out) && seen.insert(path.clone()));
        (!kept.is_empty()).then(|| NotReady::Stale(kept.join(", ")))
    }
}

#[cfg(test)]
#[path = "not_ready_tests.rs"]
mod tests;
