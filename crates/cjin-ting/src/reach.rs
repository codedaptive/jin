use crate::Note;
use std::collections::{BTreeMap, BTreeSet};

/// Tests downstream of a set of changes, with Ting's completeness notes kept as Ting gave them.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reach {
    /// Test paths and their declared levels, where present.
    pub tests: BTreeMap<String, Option<String>>,
    /// Tests with no certain path from any change.
    pub uncertain: BTreeSet<String>,
    /// Whether Ting reports a complete traversal.
    pub complete: bool,
    /// Ting's completeness notes, in its order.
    pub notes: Vec<Note>,
    /// Files the answer used that differ on disk from Ting's index.
    pub stale: Vec<String>,
}

impl Default for Reach {
    fn default() -> Self {
        Self { tests: BTreeMap::new(), uncertain: BTreeSet::new(), complete: true, notes: Vec::new(), stale: Vec::new() }
    }
}

impl Reach {
    /// Ting's reasons the answer cannot be used, as it gave them: every note that stops (`Note::stops`), and a line
    /// per stale file. Empty when the answer can be used.
    pub fn stops(&self) -> Vec<String> {
        let has_stale_note = self.notes.iter().any(|note| note.stops() && note.kind == "stale");
        let notes = self.notes.iter().filter(|note| note.stops()).map(|note| format!("{}: {}", note.kind, note.detail));
        let stale = (!has_stale_note).then(|| self.stale.iter().map(|file| format!("stale: {file}"))).into_iter().flatten();
        notes.chain(stale).collect()
    }

    /// Ting's other notes, as it gave them: they are printed and the run goes on.
    pub fn remarks(&self) -> Vec<String> {
        self.notes.iter().filter(|note| !note.stops()).map(|note| format!("{}: {}", note.kind, note.detail)).collect()
    }
}
