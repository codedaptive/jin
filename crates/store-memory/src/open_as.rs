use super::{check_first_commit, Memory, OpenError};
use std::path::PathBuf;

impl Memory {
    pub fn open_as(&self, name: &str, first_commit: &str) -> Result<Memory, OpenError> {
        self.access("open_as", false, |state| {
            let checked = check_first_commit(&PathBuf::from(name), name, first_commit, state.first_commit.as_deref());
            if let Ok(Some(id)) = &checked {
                state.first_commit = Some(id.clone());
            }
            Ok(checked)
        }).map_err(OpenError::Unreadable)??;
        Ok(self.clone())
    }
}
