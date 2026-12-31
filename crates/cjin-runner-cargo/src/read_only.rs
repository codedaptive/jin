use super::Cargo;

impl Cargo<'_> {
    pub fn read_only(mut self) -> Self {
        self.store.read_only = true;
        self
    }
}

#[cfg(test)]
#[path = "read_only_tests.rs"]
mod tests;
