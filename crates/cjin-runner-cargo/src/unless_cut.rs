use super::{Cargo, RunError};

impl Cargo<'_> {
    pub(super) fn unless_cut<T>(&self, owner: &str, result: Result<T, impl std::fmt::Display>) -> Result<Option<T>, RunError> {
        match result.map_err(|error| RunError::from(error.to_string())) {
            Ok(value) => Ok(Some(value)),
            Err(error @ RunError::Bounded { .. }) => Err(self.bound_faults.attach_run(owner, error)),
            Err(_) => Ok(None),
        }
    }
}

#[cfg(test)]
#[path = "unless_cut_tests.rs"]
mod tests;
