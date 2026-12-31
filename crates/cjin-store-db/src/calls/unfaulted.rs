use crate::Database;

impl Database {
    pub(crate) fn unfaulted(&self) -> Result<(), String> {
        if self.3.budget_only() { Ok(()) } else { self.marked() }
    }
}
