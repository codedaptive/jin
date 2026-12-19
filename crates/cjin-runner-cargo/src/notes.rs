use super::Cargo;

impl<'a> Cargo<'a> {
    pub fn notes(&self) -> Vec<String> {
        let mut notes: Vec<_> = self.notes.lock().unwrap_or_else(|e| e.into_inner()).iter().cloned().collect();
        notes.extend(cjin_runner::take_held_open_line());
        notes
    }
}
