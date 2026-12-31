use super::Database;

impl Database {
    pub(super) fn marked(&self) -> Result<(), String> {
        match self.3.held() {
            Some(first) => Err(first.to_string()),
            None => Ok(()),
        }
    }
}
