use super::Cargo;

impl Cargo<'_> {
    pub fn is_read_only(&self) -> bool {
        self.store.read_only
    }
}

#[cfg(test)]
#[path = "is_read_only_tests.rs"]
mod tests;
