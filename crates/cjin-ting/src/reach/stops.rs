use super::Reach;

impl Reach {
    pub fn stops(&self) -> Vec<String> {
        let has_stale_note = self.notes.iter().any(|note| note.stops() && note.kind == "stale");
        let notes = self.notes.iter().filter(|note| note.stops()).map(|note| format!("{}: {}", note.kind, note.detail));
        let stale = (!has_stale_note).then(|| self.stale.iter().map(|file| format!("stale: {file}"))).into_iter().flatten();
        notes.chain(stale).collect()
    }
}
