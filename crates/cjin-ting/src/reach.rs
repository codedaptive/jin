use crate::{NotReady, Note};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reach {
    pub tests: BTreeMap<String, Option<String>>,
    pub uncertain: BTreeSet<String>,
    pub complete: bool,
    pub notes: Vec<Note>,
    pub stale: Vec<String>,
}

impl Default for Reach {
    fn default() -> Self {
        Self { tests: BTreeMap::new(), uncertain: BTreeSet::new(), complete: true, notes: Vec::new(), stale: Vec::new() }
    }
}

fn is_left_out(path: &str, left_out: &BTreeSet<String>) -> bool {
    left_out.contains(path) || path.match_indices('/').any(|(i, _)| left_out.contains(&path[..i]))
}

fn stale_names(detail: &str) -> Option<impl Iterator<Item = &str>> {
    let (_, list) = detail.split_once(" on disk from the index: ")?;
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

    pub fn stops(&self) -> Vec<String> {
        let has_stale_note = self.notes.iter().any(|note| note.stops() && note.kind == "stale");
        let notes = self.notes.iter().filter(|note| note.stops()).map(|note| format!("{}: {}", note.kind, note.detail));
        let stale = (!has_stale_note).then(|| self.stale.iter().map(|file| format!("stale: {file}"))).into_iter().flatten();
        notes.chain(stale).collect()
    }

    pub fn remarks(&self) -> Vec<String> {
        self.notes.iter().filter(|note| !note.stops()).map(|note| format!("{}: {}", note.kind, note.detail)).collect()
    }
}
