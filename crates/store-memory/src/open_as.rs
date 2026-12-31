use super::{check_first_commit, Memory, OpenError, Unusable};
use cjin_store::FirstCommit;
use std::path::PathBuf;

impl Memory {
    pub fn open_as(&self, name: &str, first_commit: &str) -> Result<Memory, OpenError> {
        let state = self.0.lock();
        if let Some(held) = self.2.held() {
            return Err(OpenError::Unreadable(held.to_string()));
        }
        let recorded = state.map_err(|e| {
            OpenError::Unreadable(self.2.mark(Unusable::new(format!("open_as: {e}"))).to_string())
        })?.first_commit.clone();
        let path = PathBuf::from(name);
        if check_first_commit(&path, name, first_commit, &recorded)?.is_none() {
            return Ok(self.clone());
        }
        self.adopt(name, first_commit)?;
        Ok(self.clone())
    }

    fn adopt(&self, name: &str, first_commit: &str) -> Result<(), OpenError> {
        let path = PathBuf::from(name);
        super::execute::execute(self, "open_as", false, || self.2.held(), |state| {
            let checked = check_first_commit(&path, name, first_commit, &state.first_commit);
            if let Ok(Some(id)) = &checked {
                state.first_commit = FirstCommit::Id(id.clone());
            }
            Ok(checked)
        }).map_err(OpenError::Unreadable)??;
        Ok(())
    }
}

#[cfg(test)]
#[path = "open_as_tests.rs"]
mod tests;
