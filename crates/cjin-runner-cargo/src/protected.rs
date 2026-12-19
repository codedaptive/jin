use super::Cargo;

impl<'a> Cargo<'a> {
    pub fn protected(&self) -> Vec<String> {
        self.protected.lock().unwrap_or_else(|e| e.into_inner()).iter().cloned().collect()
    }
}
