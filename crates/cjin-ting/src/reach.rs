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
        if self.stale.is_empty() {
            return self.notes.iter().find(|note| note.kind == "stale")
                .map(|note| NotReady::Stale(note.detail.clone()));
        }
        let stale: Vec<_> = self.stale.iter().map(String::as_str).filter(|path| {
            !left_out.contains(*path) && !path.match_indices('/').any(|(i, _)| left_out.contains(&path[..i]))
        }).collect();
        (!stale.is_empty()).then(|| NotReady::Stale(stale.join(", ")))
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
