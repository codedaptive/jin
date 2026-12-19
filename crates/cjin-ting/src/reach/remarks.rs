use super::Reach;

impl Reach {
    pub fn remarks(&self) -> Vec<String> {
        self.notes.iter().filter(|note| !note.stops()).map(|note| format!("{}: {}", note.kind, note.detail)).collect()
    }
}
