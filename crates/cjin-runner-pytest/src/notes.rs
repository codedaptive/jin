use crate::Pytest;

impl Pytest<'_> {
    pub fn notes(&self) -> Vec<String> {
        self.notes.lock().unwrap_or_else(|e| e.into_inner()).iter().cloned().collect()
    }
}
