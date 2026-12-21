use super::Database;

impl Database {
    pub(super) fn ready(&self) -> Result<(), String> {
        self.settling()?;
        self.marked()
    }
}
