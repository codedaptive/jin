use super::Database;

impl Database {
    pub(super) fn unfaulted(&self) -> Result<(), String> {
        if self.3.budget_only() { Ok(()) } else { self.marked() }
    }
}
